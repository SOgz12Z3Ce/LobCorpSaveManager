use winnow::Parser;

use crate::serde::{
    de::{
        Stream,
        parser::{element::element_id, util::explained_leb128},
    },
    raw::{element::Element, leb128_string::Leb128String},
};

pub(crate) fn parser(input: &mut Stream) -> winnow::Result<Element> {
    let id = element_id.parse_next(input)?;
    let content = content_parser.parse_next(input)?;

    Ok(Element::String { id, content })
}

explained_leb128!(content_parser("content": "String content."));
