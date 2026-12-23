use thiserror::Error;
use winnow::error::{ContextError, ParseError};

#[derive(Debug, Error)]
pub(crate) enum Error {
    #[error("feature not implemented: {message}")]
    NotImplemented { message: String },

    #[error("parse failed at '{offset}': '{message}'")]
    Parse {
        message: ContextError,
        offset: usize,
    },

    #[error("I/O failed: '{0}'")]
    IO(#[from] std::io::Error),

    #[error("element kind '{0}' is invalid")]
    InvalidElementKind(u8),

    #[error("id '{0}' is invalid")]
    InvalidID(u32),

    #[error("primitive class '{0}' is invalid")]
    InvalidPrimitiveClass(u8),

    #[error("runtime class '{0}' is invalid")]
    InvalidRuntimeClass(String),

    #[error("count '{0}' is invalid")]
    InvalidCount(i32),

    #[error("field kind '{0}' is invalid")]
    InvalidFieldKind(u8),

    #[error("duplicated id '{0}' when registering field infomation")]
    DuplicatedID(u32),

    #[error("field information for id '{0}' not found")]
    IDNotFound(u32),

    #[error("cannot get full name of null")]
    NoFullNameForNull,
}

impl<I> From<ParseError<I, ContextError>> for Error {
    fn from(value: ParseError<I, ContextError>) -> Self {
        Self::Parse {
            message: value.inner().clone(),
            offset: value.offset(),
        }
    }
}
