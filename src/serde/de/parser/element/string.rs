use winnow::Parser;

use crate::serde::{
    de::{
        Stream,
        parser::element::util::{id_parser, leb128_string_wrapper},
    },
    raw::{element::Element, leb128_string::Leb128String},
};

pub(crate) fn parser(input: &mut Stream) -> winnow::Result<Element> {
    let id = id_parser.parse_next(input)?;
    let content = content_parser.parse_next(input)?;

    Ok(Element::String { id, content })
}

leb128_string_wrapper!(content_parser("content": "String content."));
