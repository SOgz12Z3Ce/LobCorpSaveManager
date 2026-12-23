use winnow::{Parser, binary::le_i32, token::literal};

use crate::serde::{
    de::{
        Stream,
        parser::{self, element::element_parser, util::explained},
    },
    raw::element::Element,
};

pub(crate) fn magic_parser(input: &mut Stream) -> winnow::Result<()> {
    let mut input = parser::prologue(input, "magic");

    explained!(input, literal(0x00) => "Magic number. Byte '0x00' at offset '0h'.")?;
    explained!(input, le_i32.verify(|i| *i == 1) => "Magic number. Little endian 32-bit signed '1' at offset '1h'.")?;
    explained!(input, le_i32.verify(|i| *i == -1) => "Flag for having a header. Little endian 32-bit signed '2' for having a header, '-1' for not. Saves never have any header.")?;
    explained!(input, le_i32.verify(|i| *i == 0) => "Magic number. Little endian 32-bit signed '0' at offset 'Dh'.")?;

    Ok(())
}

pub(crate) fn elements_parser(input: &mut Stream) -> winnow::Result<Vec<Element>> {
    let mut input = parser::prologue(input, "elements");

    let mut elements = Vec::new();
    loop {
        let element = element_parser.parse_next(&mut input)?;
        if matches!(element, Element::End) {
            elements.push(element);
            return Ok(elements);
        }
        elements.push(element);
    }
}
