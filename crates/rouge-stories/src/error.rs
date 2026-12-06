use rouge::AppError;
#[cfg(not(target_arch = "wasm32"))]
use rouge::core::testing::TestError;
use std::fmt::{Debug, Display, Formatter, Result as FmtResult};
use thiserror::Error;

#[derive(Error)]
pub enum StoriesError {
    #[error("no story named {name:?}; the stories are: {}", known.join(", "))]
    UnknownStory { name: String, known: Vec<String> },
    #[error("two stories are named {0:?}")]
    DuplicateStory(String),
    #[error("no theme named {name:?}; the themes are: {}", known.join(", "))]
    UnknownTheme { name: String, known: Vec<String> },
    #[error("no story has a control named {name:?}; the controls are: {}", known.join(", "))]
    UnknownControl { name: String, known: Vec<String> },
    #[error("{}", .0.join("\n"))]
    BadControlValue(Vec<String>),
    #[error("{0}")]
    Usage(String),
    #[error("failed checks: {}\n{}", .0.len(), .0.join("\n"))]
    Failed(Vec<String>),
    #[error(transparent)]
    App(#[from] AppError),
    #[cfg(not(target_arch = "wasm32"))]
    #[error(transparent)]
    Ui(#[from] TestError),
}

impl Debug for StoriesError {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        Display::fmt(self, f)
    }
}
