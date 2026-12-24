use winnow::Parser;

use crate::serde::{
    de::{
        Stream,
        parser::{self, element::element_id, util::explained_leb128},
    },
    raw::{element::Element, leb128_string::Leb128String},
};

pub(crate) fn assembly(input: &mut Stream) -> winnow::Result<Element> {
    explained_leb128!(name("name": "Assembly name."));

    let mut input = parser::prologue(input, "assembly");

    let id = element_id.parse_next(&mut input)?;
    let name = name.parse_next(&mut input)?;

    Ok(Element::Assembly { id, name })
}
