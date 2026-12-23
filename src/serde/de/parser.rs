mod element;
mod util;

use std::{mem::DropGuard, ops::DerefMut};

use winnow::{Parser, binary::le_i32, token::literal};

#[cfg(feature = "log")]
use crate::serde::de::log::Log;
use crate::serde::{
    de::{
        Stream,
        parser::{self, element::element, util::explained},
    },
    raw::{File, element::Element},
};

fn prologue<'a, 'b>(
    input: &'a mut Stream<'b>,
    _stage: &'static str,
) -> impl DerefMut<Target = &'a mut Stream<'b>> {
    #[cfg(feature = "log")]
    input.state.log_engine.begin(_stage);
    DropGuard::new(input, move |_input| {
        #[cfg(feature = "log")]
        _input.state.log_engine.end();
    })
}

#[cfg(not(feature = "log"))]
fn explain<'b, F, O>(
    input: &mut Stream<'b>,
    process: F,
    _explaination: &'static str,
) -> winnow::Result<O>
where
    F: FnOnce(&mut Stream<'b>) -> winnow::Result<O>,
{
    process(input)
}

#[cfg(feature = "log")]
fn explain<'b, F, O>(
    input: &mut Stream<'b>,
    process: F,
    explaination: &'static str,
) -> winnow::Result<O>
where
    F: FnOnce(&mut Stream<'b>) -> winnow::Result<O>,
    O: Log,
{
    let value = process(input)?;
    input.state.log_engine.log(&value, explaination);
    Ok(value)
}

pub(crate) fn file(input: &mut Stream) -> winnow::Result<File> {
    let mut input = prologue(input, "main");

    magic.parse_next(&mut input)?;
    let elements = elements.parse_next(&mut input)?;

    Ok(File::new(elements))
}

fn magic(input: &mut Stream) -> winnow::Result<()> {
    let mut input = parser::prologue(input, "magic");

    explained!(input, literal(0x00) => "Magic number. Byte '0x00' at offset '0h'.")?;
    explained!(input, le_i32.verify(|i| *i == 1) => "Magic number. Little endian 32-bit signed '1' at offset '1h'.")?;
    explained!(input, le_i32.verify(|i| *i == -1) => "Flag for having a header. Little endian 32-bit signed '2' for having a header, '-1' for not. Saves never have any header.")?;
    explained!(input, le_i32.verify(|i| *i == 0) => "Magic number. Little endian 32-bit signed '0' at offset 'Dh'.")?;

    Ok(())
}

fn elements(input: &mut Stream) -> winnow::Result<Vec<Element>> {
    let mut input = parser::prologue(input, "elements");

    let mut elements = Vec::new();
    loop {
        let element = element.parse_next(&mut input)?;
        if matches!(element, Element::End) {
            elements.push(element);
            return Ok(elements);
        }
        elements.push(element);
    }
}
