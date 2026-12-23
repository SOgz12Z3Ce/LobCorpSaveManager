#[cfg(feature = "log")]
pub(crate) mod log;
mod parser;

use std::collections::HashMap;

use winnow::{Parser, Stateful, token::rest};

#[cfg(feature = "log")]
use crate::serde::de::log::LogEngine;
use crate::{
    error::Error,
    serde::{
        de::parser::file,
        raw::{File, element::field::FieldInfo, id::Id},
    },
};

#[derive(Debug, Default)]
struct State {
    #[cfg(feature = "log")]
    log_engine: LogEngine,
    metadata: HashMap<Id, FieldInfo>,
}

type Stream<'a> = Stateful<&'a [u8], State>;

impl State {
    fn register(&mut self, id: Id, field_info: FieldInfo) -> Result<(), Error> {
        if self.metadata.insert(id, field_info).is_some() {
            return Err(Error::DuplicatedID(id.into()));
        }
        Ok(())
    }

    fn find(&self, id: Id) -> Result<&FieldInfo, Error> {
        self.metadata
            .get(&id)
            .ok_or_else(|| Error::IDNotFound(id.into()))
    }
}

pub(crate) fn parse(content: &[u8]) -> Result<File, Error> {
    let input = Stream {
        input: content,
        state: State::default(),
    };
    Ok(file.parse(input)?)
}
