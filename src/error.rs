use thiserror::Error;

pub type Result<T, E = Error> = core::result::Result<T, E>;

#[derive(Error, Debug)]
pub enum Error {
    #[error("HTTP error: {0}")]
    Http(#[from] reqwest::Error),
    #[error("Maximum name length is 500 but this was {length}")]
    NameTooLong { length: usize },
    #[error("Maximum note length is 500 but this was {length}")]
    NoteTooLong { length: usize },
}
