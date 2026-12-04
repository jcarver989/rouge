use rouge::AppError;
#[cfg(not(target_arch = "wasm32"))]
use rouge::core::testing::TestError;
use std::fmt::{Debug, Display, Formatter, Result as FmtResult};
#[cfg(not(target_arch = "wasm32"))]
use std::io::Error as IoError;
use thiserror::Error;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Failure {
    pub story: String,
    pub problem: String,
}

impl Display for Failure {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        write!(f, "{}: {}", self.story, self.problem)
    }
}

#[derive(Error)]
pub enum StoriesError {
    #[error("no story named {name:?}; the stories are: {}", known.join(", "))]
    UnknownStory { name: String, known: Vec<String> },
    #[error("two stories are named {0:?}")]
    DuplicateStory(String),
    #[error("{0}")]
    Usage(String),
    #[error("{} failed:\n{}", count(.0), lines(.0))]
    Failed(Vec<Failure>),
    #[error(transparent)]
    App(#[from] AppError),
    #[cfg(not(target_arch = "wasm32"))]
    #[error(transparent)]
    Ui(#[from] TestError),
    #[cfg(not(target_arch = "wasm32"))]
    #[error("cannot use {path}: {source}")]
    File { path: String, source: IoError },
}

impl Debug for StoriesError {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        Display::fmt(self, f)
    }
}

fn count(failures: &[Failure]) -> String {
    match failures.len() {
        1 => "1 check".into(),
        many => format!("{many} checks"),
    }
}

fn lines(failures: &[Failure]) -> String {
    let lines: Vec<String> = failures.iter().map(ToString::to_string).collect();
    lines.join("\n")
}
