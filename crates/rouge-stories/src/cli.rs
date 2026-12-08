use crate::error::StoriesError;
use crate::frame::Frame;
use crate::stories::{Stories, slug};

const USAGE: &str = "\
usage: [--story <name>] [--list [--json] | --shots <dir> | --check] [settings]

With no action the workbench window opens, or with --story that one story fills the window.
  --story <name>          only this story, by its name or its id
  --list                  print the id, the name and the source of each story
  --json                  with --list, print JSON that also has the controls of each story
  --shots <dir>           write a PNG of each story and of its states into <dir>, light and dark
  --check                 build each story and run its checks

Settings, for the window and for each action:
  --states                show each story's states side by side, not its playground
  --frame <frame>         fit, phone, tablet, desktop or <width>x<height>
  --touch                 present the stories as on a touch screen
  --dark, --light         use one appearance
  --theme <name>          use one of the themes
  --interface-size <px>   the size of the interface text, 16 by default
  --scale <factor>        the pixels of a shot for each point, 1 by default
  --set <control>=<value> start a control with a value, once for each control";

#[derive(Clone, Copy, PartialEq)]
enum Action {
    Open,
    List,
    Shots,
    Check,
}

impl Stories {
    pub fn run_with<T: Into<String>>(
        self,
        args: impl IntoIterator<Item = T>,
    ) -> Result<(), StoriesError> {
        let usage = |problem: String| StoriesError::Usage(format!("{problem}\n{USAGE}"));
        let mut args = args.into_iter().map(Into::into);
        let (mut stories, mut action, mut json) = (self, Action::Open, false);
        let (mut story, mut dir) = (None, None);
        while let Some(arg) = args.next() {
            let mut value = || {
                args.next()
                    .ok_or_else(|| usage(format!("{arg} needs a value")))
            };
            stories = match arg.as_str() {
                "--list" => set(&mut action, Action::List, stories)?,
                "--check" => set(&mut action, Action::Check, stories)?,
                "--shots" => {
                    dir = Some(value()?);
                    set(&mut action, Action::Shots, stories)?
                }
                "--json" => {
                    json = true;
                    stories
                }
                "--story" => {
                    story = Some(value()?);
                    stories
                }
                "--frame" => {
                    let wanted = value()?;
                    let frame = frame(&wanted)
                        .ok_or_else(|| usage(format!("--frame {wanted} is not a frame")))?;
                    stories.frame(frame)
                }
                "--touch" => stories.touch(true),
                "--states" => stories.show_states(true),
                "--dark" => stories.dark(true),
                "--light" => stories.dark(false),
                "--theme" => stories.in_theme(value()?),
                "--interface-size" => {
                    let wanted = value()?;
                    let size = wanted
                        .parse::<f32>()
                        .map_err(|_| usage(format!("--interface-size {wanted} is not a number")))?;
                    stories.interface_size(size)
                }
                "--scale" => {
                    let wanted = value()?;
                    let scale = wanted
                        .parse::<f32>()
                        .ok()
                        .filter(|scale| *scale > 0.0)
                        .ok_or_else(|| usage(format!("--scale {wanted} is not a scale")))?;
                    stories.scale(scale)
                }
                "--set" => {
                    let wanted = value()?;
                    let (name, given) = wanted
                        .split_once('=')
                        .ok_or_else(|| usage(format!("--set {wanted} needs <control>=<value>")))?;
                    stories.set(name, given)
                }
                "--help" | "-h" => return Err(StoriesError::Usage(USAGE.into())),
                _ => return Err(usage(format!("unknown argument {arg}"))),
            };
        }
        if json && action != Action::List {
            return Err(usage("--json needs --list".into()));
        }
        let stories = match &story {
            Some(name) => stories.only(name)?,
            None => stories,
        };
        match action {
            Action::Shots => {
                for shot in stories.shots(dir.unwrap_or_default())? {
                    println!("{shot}");
                }
            }
            Action::Check => {
                stories.check()?;
                println!("ok: {} stories", stories.names().count());
            }
            Action::List if json => {
                let listed = stories.listing()?;
                let text = serde_json::to_string_pretty(&listed)
                    .map_err(|error| StoriesError::Usage(error.to_string()))?;
                println!("{text}");
            }
            Action::List => {
                stories.validate()?;
                for story in &stories.list {
                    let source = story.source;
                    let (id, name) = (&story.slug, &story.name);
                    println!("{id}\t{name}\t{}:{}", source.file(), source.line());
                }
            }
            Action::Open => {
                if !stories.values.is_empty() {
                    stories.listing()?;
                }
                return stories.open(story.is_some());
            }
        }
        Ok(())
    }
}

fn set(action: &mut Action, wanted: Action, stories: Stories) -> Result<Stories, StoriesError> {
    if *action != Action::Open && *action != wanted {
        return Err(StoriesError::Usage(format!(
            "choose one of --list, --shots and --check\n{USAGE}"
        )));
    }
    *action = wanted;
    Ok(stories)
}

fn frame(name: &str) -> Option<Frame> {
    let preset = Frame::PRESETS
        .into_iter()
        .find(|frame| slug(&format!("{frame:?}")) == slug(name));
    preset.or_else(|| {
        let (width, height) = name.split_once('x')?;
        Some(Frame::Sized(width.parse().ok()?, height.parse().ok()?))
    })
}
