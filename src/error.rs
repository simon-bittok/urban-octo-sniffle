#[derive(Debug, thiserror::Error, Clone)]
pub enum Error {
    #[error("File picker closed before file picked")]
    DialogueClosed,
    #[error("{0}")]
    Iced(String),
    #[error("{0}")]
    IOError(std::io::ErrorKind),
    #[error("{0}")]
    Generic(String),
}

pub type Result<T, E = Error> = std::result::Result<T, E>;

impl From<iced::Error> for Error {
    fn from(err: iced::Error) -> Self {
        Self::Iced(err.to_string())
    }
}

impl From<std::io::Error> for Error {
    fn from(err: std::io::Error) -> Self {
        Self::IOError(err.kind())
    }
}
