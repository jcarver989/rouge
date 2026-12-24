use crate::app::{App, Identity, RootFn, WindowOptions};
use crate::platform::{default_menus, window_root};
use crate::profile::ProfileSettings;
use crate::proof::with_proof_mark;
use rouge_core::{Font, Locale, Menu, window_handle};
use rouge_reactive::provide_context;
#[cfg(feature = "tokio-rt")]
use rouge_reactive::set_tokio;
use rouge_render::Warmup;
#[cfg(feature = "tokio-rt")]
use tokio::runtime::Handle;

pub(crate) struct Shell {
    pub(crate) identity: Option<Identity>,
    pub(crate) menus: Vec<Menu>,
    bar: bool,
    pub(crate) fonts: Vec<Font>,
    pub(crate) system_fonts: bool,
    pub(crate) warmup: Warmup,
    pub(crate) profile: ProfileSettings,
    #[cfg(feature = "tokio-rt")]
    tokio: Option<Handle>,
}

impl Shell {
    pub(crate) fn new(app: App, profile: ProfileSettings) -> (Shell, Vec<(WindowOptions, RootFn)>) {
        let shell = Shell {
            identity: app.identity,
            bar: !app.menus.is_empty(),
            menus: default_menus(app.menus),
            fonts: app.fonts,
            system_fonts: app.system_fonts,
            warmup: app.warmup,
            profile,
            #[cfg(feature = "tokio-rt")]
            tokio: app.tokio,
        };
        (shell, app.windows)
    }

    pub(crate) fn root(
        &self,
        title: String,
        locale: Locale,
        chrome: bool,
        root: RootFn,
        engine: impl FnOnce() + 'static,
    ) -> RootFn {
        let menus = if self.bar {
            self.menus.clone()
        } else {
            Vec::new()
        };
        let (identity, proof) = (self.identity.clone(), self.profile.proof);
        #[cfg(feature = "tokio-rt")]
        let tokio = self.tokio.clone();
        Box::new(move || {
            #[cfg(feature = "tokio-rt")]
            if let Some(handle) = tokio {
                set_tokio(handle);
            }
            window_handle().set_locale(locale);
            if let Some(identity) = identity {
                provide_context(identity);
            }
            let root = window_root(title, menus, chrome, root, engine);
            if proof { with_proof_mark(root) } else { root }
        })
    }
}
