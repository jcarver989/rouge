#[cfg(not(target_arch = "wasm32"))]
use rouge_reactive::{TaskError, spawn_blocking};
#[cfg(not(target_arch = "wasm32"))]
use std::fs::{metadata, read};
#[cfg(not(target_arch = "wasm32"))]
use std::io::Error as IoError;
#[cfg(not(target_arch = "wasm32"))]
use std::path::{Path, PathBuf};
use std::sync::Arc;
use thiserror::Error;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct IncomingFile {
    pub name: String,
    pub content_type: Option<String>,
    contents: Contents,
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum Contents {
    #[cfg(not(target_arch = "wasm32"))]
    Path(PathBuf),
    Bytes(Arc<[u8]>),
    Unread(u64),
}

#[derive(Debug, Error)]
pub enum FileReadError {
    #[error("the file has {size} bytes, more than the {limit} that fit")]
    TooLarge { size: u64, limit: u64 },
    #[cfg(not(target_arch = "wasm32"))]
    #[error("failed to read `{path}`")]
    Read {
        path: PathBuf,
        #[source]
        source: IoError,
    },
    #[cfg(not(target_arch = "wasm32"))]
    #[error("reading the file did not complete")]
    Task(#[from] TaskError),
}

impl IncomingFile {
    pub fn from_bytes(
        name: impl Into<String>,
        content_type: Option<String>,
        bytes: impl Into<Arc<[u8]>>,
    ) -> Self {
        Self {
            name: name.into(),
            content_type,
            contents: Contents::Bytes(bytes.into()),
        }
    }

    pub fn unread(name: impl Into<String>, content_type: Option<String>, size: u64) -> Self {
        Self {
            name: name.into(),
            content_type,
            contents: Contents::Unread(size),
        }
    }

    #[cfg(not(target_arch = "wasm32"))]
    pub fn from_path(path: impl Into<PathBuf>) -> Self {
        let path = path.into();
        let name = path.file_name().unwrap_or(path.as_os_str());
        Self {
            name: name.to_string_lossy().into_owned(),
            content_type: None,
            contents: Contents::Path(path),
        }
    }

    #[cfg(not(target_arch = "wasm32"))]
    pub fn path(&self) -> Option<&Path> {
        match &self.contents {
            Contents::Path(path) => Some(path),
            Contents::Bytes(_) | Contents::Unread(_) => None,
        }
    }

    pub async fn read(&self, limit: u64) -> Result<Arc<[u8]>, FileReadError> {
        let fits = move |size: u64| {
            if size > limit {
                Err(FileReadError::TooLarge { size, limit })
            } else {
                Ok(())
            }
        };
        match &self.contents {
            Contents::Bytes(bytes) => fits(bytes.len() as u64).map(|()| bytes.clone()),
            Contents::Unread(size) => Err(FileReadError::TooLarge { size: *size, limit }),
            #[cfg(not(target_arch = "wasm32"))]
            Contents::Path(path) => {
                let path = path.clone();
                spawn_blocking(move || {
                    let failed = |source| FileReadError::Read {
                        path: path.clone(),
                        source,
                    };
                    fits(metadata(&path).map_err(failed)?.len())?;
                    Ok(Arc::from(read(&path).map_err(failed)?))
                })
                .await?
            }
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
impl From<PathBuf> for IncomingFile {
    fn from(path: PathBuf) -> Self {
        Self::from_path(path)
    }
}

#[cfg(not(target_arch = "wasm32"))]
impl From<&str> for IncomingFile {
    fn from(path: &str) -> Self {
        Self::from_path(path)
    }
}
