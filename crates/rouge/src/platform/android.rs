pub use android_activity::AndroidApp;

pub(crate) mod bindings;
mod host;

use bindings::{
    Activity, ClipData, ClipboardManager, EdgeInsets, InsetsType, Intent, Process, Uri,
    ViewConfiguration,
};
use host::Exit;

use super::Platform;
use crate::app::{App, AppError};
use android_activity::ndk::configuration::UiModeNight;
use jni::errors::Error as JniError;
use jni::refs::{Global, Reference};
use jni::sys::jobject;
use jni::{Env, JavaVM};
#[cfg(feature = "updater")]
use jni::{JValueOwned, jni_sig, strings::JNIStr};
use rouge_core::{Appearance, Clipboard, PasteRequest};
use rouge_render::Edges;
#[cfg(feature = "open-url")]
use std::io::Error as IoError;
#[cfg(feature = "persist")]
use std::path::PathBuf;
use std::process::exit;
use std::sync::OnceLock;
use std::time::Duration;
use thiserror::Error;

type JniResult<T> = Result<T, JniError>;

static APP: OnceLock<AndroidApp> = OnceLock::new();

#[derive(Debug, Error)]
pub enum Error {
    #[error("no Android activity: pass the AndroidApp from android_main to App::android")]
    NoActivity,
    #[error("Android shows one window per activity, but the app opens {0}")]
    MultipleWindows(usize),
}

impl App {
    pub fn android(mut self, android: AndroidApp) -> Self {
        self.platform = Some(android);
        self
    }
}

pub(crate) struct Android;

impl Platform for Android {
    type Options = Option<AndroidApp>;

    const MENU_BAR: bool = false;

    fn long_press_timeout() -> Option<Duration> {
        let millis = java(|env, _| ViewConfiguration::get_long_press_timeout(env)).ok()?;
        Some(Duration::from_millis(millis.try_into().ok()?))
    }

    fn run(app: App, options: Self::Options) -> Result<(), AppError> {
        if app.windows.len() > 1 {
            return Err(Error::MultipleWindows(app.windows.len()).into());
        }
        let android = options.ok_or(Error::NoActivity)?;
        let _ = APP.set(android.clone());
        match host::run(app, android)? {
            Exit::Destroyed => terminate(),
            Exit::Quit => finish(),
        }
    }

    #[cfg(feature = "persist")]
    fn default_config_dir(name: &str) -> Option<PathBuf> {
        let dir = APP.get()?.internal_data_path()?;
        Some(dir.join(name.to_lowercase()))
    }

    #[cfg(feature = "open-url")]
    fn open_url(url: &str) -> Result<(), IoError> {
        java(|env, activity| {
            let (url, action) = (
                env.new_string(url)?,
                env.new_string("android.intent.action.VIEW")?,
            );
            let uri = Uri::parse(env, &url)?;
            let intent = Intent::new(env, &action, &uri)?;
            activity.start_activity(env, &intent)
        })
        .map_err(IoError::other)
    }
}

fn appearance() -> Appearance {
    let night = APP.get().map(|app| app.config().ui_mode_night());
    if night == Some(UiModeNight::Yes) {
        Appearance::Dark
    } else {
        Appearance::Light
    }
}

fn refresh_rate() -> Option<f32> {
    java(|env, activity| {
        let display = activity.get_window_manager(env)?.get_default_display(env)?;
        display.get_refresh_rate(env)
    })
    .ok()
}

fn leave() {
    let _ = java(|env, activity| activity.move_task_to_back(env, true));
}

fn finish() -> ! {
    let _ = java(|env, activity| activity.finish_and_remove_task(env));
    terminate()
}

fn terminate() -> ! {
    let _ = java(|env, _| {
        let id = Process::my_pid(env)?;
        Process::kill_process(env, id)
    });
    exit(0)
}

struct AndroidClipboard;

impl Clipboard for AndroidClipboard {
    fn write(&mut self, text: &str) {
        let _ = java(|env, activity| {
            let manager = clipboard_manager(env, activity)?;
            let (label, text) = (env.new_string("")?, env.new_string(text)?);
            let clip = ClipData::new_plain_text(env, &label, &text)?;
            manager.set_primary_clip(env, &clip)
        });
    }

    fn read(&mut self, request: PasteRequest) {
        let text = java(|env, activity| {
            let manager = clipboard_manager(env, activity)?;
            let clip = manager.get_primary_clip(env)?;
            if clip.is_null() {
                return Ok(None);
            }
            let text = clip.get_item_at(env, 0)?.coerce_to_text(env, activity)?;
            text.to_string(env)?.try_to_string(env).map(Some)
        });
        if let Ok(Some(text)) = text {
            request.text(text);
        }
    }
}

fn clipboard_manager<'a>(
    env: &mut Env<'a>,
    activity: &Activity<'_>,
) -> JniResult<ClipboardManager<'a>> {
    let service = env.new_string("clipboard")?;
    let manager = activity.get_system_service(env, &service)?;
    env.cast_local::<ClipboardManager>(manager)
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Insets {
    safe: Edges,
    keyboard: f32,
}

fn insets() -> Option<Insets> {
    java(|env, activity| {
        let decor = activity.get_window(env)?.get_decor_view(env)?;
        let root = decor.get_root_window_insets(env)?;
        if root.is_null() {
            return Ok(None);
        }
        let bars = InsetsType::system_bars(env)? | InsetsType::display_cutout(env)?;
        let ime = InsetsType::ime(env)?;
        let (safe, keyboard) = (root.get_insets(env, bars)?, root.get_insets(env, ime)?);
        Ok(Some(Insets {
            safe: edges(env, &safe)?,
            keyboard: keyboard.bottom(env)? as f32,
        }))
    })
    .ok()
    .flatten()
}

fn edges(env: &mut Env<'_>, insets: &EdgeInsets<'_>) -> JniResult<Edges> {
    Ok(Edges {
        top: insets.top(env)? as f32,
        right: insets.right(env)? as f32,
        bottom: insets.bottom(env)? as f32,
        left: insets.left(env)? as f32,
    })
}

#[allow(unsafe_code)]
pub(super) fn java<T>(
    call: impl FnOnce(&mut Env<'_>, &Activity<'_>) -> JniResult<T>,
) -> JniResult<T> {
    let app = APP.get().ok_or(JniError::UninitializedJavaVM)?;
    let raw: jobject = app.activity_as_ptr().cast();
    JavaVM::singleton()?.attach_current_thread(|env| {
        let activity = unsafe { env.as_cast_raw::<Global<Activity<'_>>>(&raw)? };
        call(env, &activity)
    })
}

#[cfg(feature = "updater")]
pub(crate) fn call_activity(method: &'static JNIStr) -> JniResult<i32> {
    java(|env, activity| {
        let result = env
            .call_method(activity, method, jni_sig!("()I"), &[])
            .and_then(JValueOwned::i);
        if env.exception_check() {
            env.exception_clear();
        }
        result
    })
}
