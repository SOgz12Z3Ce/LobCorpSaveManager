use winnow::Parser;

use crate::serde::{
    de::{
        Stream,
        parser::{self, element::element_id, util::explained_leb128},
    },
    raw::{element::Element, leb128_string::Leb128String},
};

pub(crate) fn string(input: &mut Stream) -> winnow::Result<Element> {
    explained_leb128!(content_parser("content": "String content."));

    let mut input = parser::prologue(input, "string");

    let id = element_id.parse_next(&mut input)?;
    let content = content_parser.parse_next(&mut input)?;

    Ok(Element::String { id, content })
}
