use std::{convert::Infallible, io, str::FromStr};

use thiserror::Error;

pub type BuzzResult<T, E = BuzzError> = core::result::Result<T, E>;

#[derive(Error, Debug)]
#[non_exhaustive]
pub enum BuzzError {
    #[error("HTTP error: {0}")]
    Http(#[from] reqwest::Error),
    #[error("Io error: {0}")]
    Io(#[from] io::Error),
    #[error("Maximum name length is 500 but this was {length}")]
    NameTooLong { length: usize },
    #[error("Maximum note length is 500 but this was {length}")]
    NoteTooLong { length: usize },
    #[error("Directory already exist for given name")]
    DirectoryAlreadyExists,
    #[error("A File with this name already exists")]
    FileAlreadyExists,
    #[error("A file or directory with the same name already exists")]
    ResourceAlreadyExists,
    #[error("The to be uploaded file is empty")]
    EmptyContent,
    #[error("HTTP method is not allowed")]
    MethodNotAllowed,
    #[error("Unauthorized action")]
    Unauthorized,
    #[error("Item with given id was not found")]
    NotFound,
    #[error("Unkown error: {0}")]
    Other(String),
}

impl FromStr for BuzzError {
    type Err = Infallible;

    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        let lowercase = s.to_lowercase();

        let err = match lowercase.as_str() {
            "directory or file already exist for given name" => Self::DirectoryAlreadyExists,
            "file already exists with the same name" => Self::FileAlreadyExists,
            "resource already exist with same name" => Self::ResourceAlreadyExists,
            "length required" => Self::EmptyContent,
            "method not allowed" => Self::MethodNotAllowed,
            "unauthorized" => Self::Unauthorized,
            "not found" | "requested resource not found or is root directory" => Self::NotFound,
            _ => Self::Other(lowercase),
        };

        Ok(err)
    }
}

impl BuzzError {
    pub fn other(msg: impl Into<String>) -> Self {
        Self::Other(msg.into())
    }
}
