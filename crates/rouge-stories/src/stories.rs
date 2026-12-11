use crate::controls::Controls;
use crate::error::StoriesError;
use crate::frame::Frame;
use crate::workbench::Workbench;
use rouge::core::{AnyView, Font, Palette, Size, UiPalette, View};
use rouge::persist::{Storage, app_storage};
use rouge::widgets::tokens::BASE_SIZE;
use rouge::{App, WindowOptions};
use std::collections::HashSet;
#[cfg(not(target_arch = "wasm32"))]
use std::env::args;
use std::panic::Location;
use std::rc::Rc;

const WORKBENCH: Size = Size::new(1280.0, 832.0);
const HEADLESS: Size = Size::new(800.0, 600.0);

pub(crate) type Wrap = Rc<dyn Fn(AnyView) -> AnyView>;

#[derive(Clone)]
pub(crate) struct Story {
    pub(crate) name: String,
    pub(crate) slug: String,
    pub(crate) build: Rc<dyn Fn(Controls) -> AnyView>,
    pub(crate) play: Option<String>,
    #[cfg_attr(
        target_arch = "wasm32",
        expect(dead_code, reason = "only native runs report it")
    )]
    pub(crate) source: &'static Location<'static>,
    pub(crate) desktop_only: bool,
    pub(crate) states: Vec<String>,
}

impl Story {
    pub(crate) fn path(&self) -> (&str, &str) {
        self.name.rsplit_once('/').unwrap_or(("", &self.name))
    }
}

#[derive(Clone)]
pub(crate) struct NamedTheme {
    pub(crate) name: String,
    pub(crate) light: Palette,
    pub(crate) dark: Palette,
}

#[derive(Clone)]
pub struct Stories {
    pub(crate) title: String,
    pub(crate) list: Vec<Story>,
    pub(crate) fonts: Vec<Font>,
    pub(crate) themes: Vec<NamedTheme>,
    pub(crate) wrap: Option<Wrap>,
    pub(crate) storage: Option<Rc<dyn Storage>>,
    pub(crate) frame: Frame,
    pub(crate) touch: bool,
    pub(crate) dark: Option<bool>,
    pub(crate) theme: Option<String>,
    pub(crate) interface_size: Option<f32>,
    pub(crate) scale: f32,
    pub(crate) values: Vec<(String, String)>,
    pub(crate) show_states: bool,
}

impl Default for Stories {
    fn default() -> Self {
        Stories {
            title: "Stories".into(),
            list: Vec::new(),
            fonts: Vec::new(),
            themes: Vec::new(),
            wrap: None,
            storage: None,
            frame: Frame::default(),
            touch: false,
            dark: None,
            theme: None,
            interface_size: None,
            scale: 1.0,
            values: Vec::new(),
            show_states: false,
        }
    }
}

impl Stories {
    pub fn new() -> Stories {
        Stories::default()
    }

    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = title.into();
        self
    }

    #[track_caller]
    pub fn story<T: View>(
        mut self,
        name: impl Into<String>,
        build: impl Fn(Controls) -> T + 'static,
    ) -> Self {
        let name = name.into();
        self.list.push(Story {
            slug: slug(&name),
            name,
            build: Rc::new(move |controls| build(controls).into_any()),
            play: None,
            source: Location::caller(),
            desktop_only: false,
            states: Vec::new(),
        });
        self
    }

    pub fn play(mut self, script: impl Into<String>) -> Self {
        if let Some(story) = self.list.last_mut() {
            story.play = Some(script.into());
        }
        self
    }

    pub fn states<T: AsRef<str>>(mut self, controls: impl IntoIterator<Item = T>) -> Self {
        if let Some(story) = self.list.last_mut() {
            story.states = controls
                .into_iter()
                .map(|name| slug(name.as_ref()))
                .collect();
        }
        self
    }

    pub fn desktop_only(mut self) -> Self {
        if let Some(story) = self.list.last_mut() {
            story.desktop_only = true;
        }
        self
    }

    pub fn group_order<T: AsRef<str>>(mut self, groups: impl IntoIterator<Item = T>) -> Self {
        let groups: Vec<String> = groups
            .into_iter()
            .map(|group| slug(group.as_ref()))
            .collect();
        let rank = |story: &Story| {
            let first = slug(story.name.split('/').next().unwrap_or_default());
            groups
                .iter()
                .position(|group| *group == first)
                .unwrap_or(groups.len())
        };
        self.list.sort_by_key(rank);
        self
    }

    pub fn fonts<T: Into<Font>>(mut self, fonts: impl IntoIterator<Item = T>) -> Self {
        self.fonts.extend(fonts.into_iter().map(Into::into));
        self
    }

    pub fn theme(mut self, name: impl Into<String>, light: UiPalette, dark: UiPalette) -> Self {
        self.themes.push(NamedTheme {
            name: name.into(),
            light: light.map(Into::into),
            dark: dark.map(Into::into),
        });
        self
    }

    pub fn in_theme(mut self, name: impl Into<String>) -> Self {
        self.theme = Some(name.into());
        self
    }

    pub fn interface_size(mut self, size: f32) -> Self {
        self.interface_size = Some(size);
        self
    }

    pub fn scale(mut self, scale: f32) -> Self {
        self.scale = scale;
        self
    }

    pub fn wrap<T: View>(mut self, wrap: impl Fn(AnyView) -> T + 'static) -> Self {
        self.wrap = Some(Rc::new(move |story| wrap(story).into_any()));
        self
    }

    pub fn storage(mut self, storage: Rc<dyn Storage>) -> Self {
        self.storage = Some(storage);
        self
    }

    pub fn frame(mut self, frame: Frame) -> Self {
        self.frame = frame;
        self
    }

    pub fn touch(mut self, touch: bool) -> Self {
        self.touch = touch;
        self
    }

    pub fn dark(mut self, dark: bool) -> Self {
        self.dark = Some(dark);
        self
    }

    pub fn show_states(mut self, states: bool) -> Self {
        self.show_states = states;
        self
    }

    pub fn set(mut self, control: &str, value: impl Into<String>) -> Self {
        let control = slug(control);
        self.values.retain(|(name, _)| *name != control);
        self.values.push((control, value.into()));
        self
    }

    pub fn names(&self) -> impl Iterator<Item = &str> {
        self.list.iter().map(|story| story.name.as_str())
    }

    pub fn only(mut self, name: &str) -> Result<Self, StoriesError> {
        self.validate()?;
        let wanted = slug(name);
        let found = self.list.iter().find(|story| story.slug == wanted);
        let story = found.cloned().ok_or_else(|| StoriesError::UnknownStory {
            name: name.to_owned(),
            known: self.names().map(str::to_owned).collect(),
        })?;
        self.list = vec![story];
        Ok(self)
    }

    pub fn workbench(self) -> Workbench {
        Workbench::new(self, true)
    }

    pub fn solo(self, name: &str) -> Result<Workbench, StoriesError> {
        Ok(Workbench::new(self.only(name)?, false))
    }

    pub fn run(self) -> Result<(), StoriesError> {
        #[cfg(not(target_arch = "wasm32"))]
        {
            self.run_with(args().skip(1))
        }
        #[cfg(target_arch = "wasm32")]
        {
            self.open(false)
        }
    }

    pub(crate) fn open(mut self, solo: bool) -> Result<(), StoriesError> {
        self.validate()?;
        if self.storage.is_none() {
            self.storage = Some(app_storage(&format!("rouge-stories-{}", slug(&self.title))));
        }
        let size = if solo { self.window() } else { WORKBENCH };
        let options = WindowOptions::default()
            .title(self.title.clone())
            .size(size.width, size.height);
        let app = App::new().fonts(self.fonts.clone());
        Ok(app
            .window(options, move || Workbench::new(self, !solo))
            .run()?)
    }

    pub(crate) fn window(&self) -> Size {
        self.frame.size().unwrap_or(HEADLESS)
    }

    pub(crate) fn palettes(&self) -> Vec<NamedTheme> {
        if self.themes.is_empty() {
            return vec![NamedTheme {
                name: "Default".into(),
                light: UiPalette::for_dark(false).map(Into::into),
                dark: UiPalette::for_dark(true).map(Into::into),
            }];
        }
        self.themes.clone()
    }

    pub(crate) fn chosen_theme(&self) -> String {
        let themes = self.palettes();
        self.theme.clone().unwrap_or_else(|| themes[0].name.clone())
    }

    pub(crate) fn chosen_size(&self) -> f32 {
        self.interface_size.unwrap_or(BASE_SIZE)
    }

    pub(crate) fn validate(&self) -> Result<(), StoriesError> {
        let mut seen = HashSet::new();
        let repeated = self.list.iter().find(|story| !seen.insert(&story.slug));
        if let Some(story) = repeated {
            return Err(StoriesError::DuplicateStory(story.name.clone()));
        }
        let themes = self.palettes();
        match &self.theme {
            Some(theme) if !themes.iter().any(|known| slug(&known.name) == slug(theme)) => {
                Err(StoriesError::UnknownTheme {
                    name: theme.clone(),
                    known: themes.into_iter().map(|theme| theme.name).collect(),
                })
            }
            _ => Ok(()),
        }
    }
}

pub(crate) fn slug(name: &str) -> String {
    let words = name
        .split(|letter: char| !letter.is_alphanumeric())
        .filter(|word| !word.is_empty())
        .map(str::to_lowercase);
    words.collect::<Vec<String>>().join("-")
}
