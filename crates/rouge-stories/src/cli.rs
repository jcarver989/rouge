use crate::environment::Frame;
use crate::error::StoriesError;
use crate::stories::{Stories, slug};
use std::path::PathBuf;

const USAGE: &str = "\
usage: [--story <name>] [--frame <fit|phone|tablet|desktop|WxH>] [--touch] [--dark | --light]
       [--list | --shots <dir> | --check]

With no action the workbench window opens, or with --story that one story fills the window.
  --list         print the id and the name of each story
  --shots <dir>  write a PNG of each story into <dir>, light and dark
  --check        build each story and run its checks";

#[derive(Debug, Default, PartialEq)]
enum Action {
    #[default]
    Open,
    List,
    Shots(PathBuf),
    Check,
}

#[derive(Debug, Default)]
pub(crate) struct Command {
    action: Action,
    story: Option<String>,
    frame: Option<Frame>,
    touch: bool,
    dark: Option<bool>,
}

pub(crate) fn parse(args: impl Iterator<Item = String>) -> Result<Command, StoriesError> {
    let mut command = Command::default();
    let mut args = args;
    while let Some(arg) = args.next() {
        let mut value = || {
            let missing = || usage(&format!("{arg} needs a value"));
            args.next().ok_or_else(missing)
        };
        match arg.as_str() {
            "--list" => command.action = Action::List,
            "--check" => command.action = Action::Check,
            "--shots" => command.action = Action::Shots(value()?.into()),
            "--story" => command.story = Some(value()?),
            "--frame" => {
                let frame = value()?.parse().map_err(|error: String| usage(&error))?;
                command.frame = Some(frame);
            }
            "--touch" => command.touch = true,
            "--dark" => command.dark = Some(true),
            "--light" => command.dark = Some(false),
            "--help" | "-h" => return Err(StoriesError::Usage(USAGE.into())),
            other => return Err(usage(&format!("unknown argument {other}"))),
        }
    }
    Ok(command)
}

impl Command {
    pub(crate) fn run(self, stories: Stories) -> Result<(), StoriesError> {
        let mut stories = stories;
        if let Some(frame) = self.frame {
            stories = stories.frame(frame);
        }
        if self.touch {
            stories = stories.touch(true);
        }
        if let Some(dark) = self.dark {
            stories = stories.dark(dark);
        }
        let story = self.story.as_deref();
        if self.action == Action::Open {
            return stories.open(story);
        }
        if let Some(name) = story {
            stories = stories.only(name)?;
        }
        match self.action {
            Action::Open => {}
            Action::List => {
                for name in stories.names() {
                    println!("{}\t{name}", slug(name));
                }
            }
            Action::Shots(dir) => {
                for shot in stories.shots(dir)? {
                    println!("{shot}");
                }
            }
            Action::Check => {
                stories.check()?;
                println!("ok: {} stories", stories.names().count());
            }
        }
        Ok(())
    }
}

fn usage(problem: &str) -> StoriesError {
    StoriesError::Usage(format!("{problem}\n{USAGE}"))
}
