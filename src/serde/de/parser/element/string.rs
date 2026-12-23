use winnow::Parser;

use crate::serde::{
    de::{
        Stream,
        parser::element::util::{explained_leb128, id_parser},
    },
    raw::{element::Element, leb128_string::Leb128String},
};

pub(crate) fn parser(input: &mut Stream) -> winnow::Result<Element> {
    let id = id_parser.parse_next(input)?;
    let content = content_parser.parse_next(input)?;

    Ok(Element::String { id, content })
}

explained_leb128!(content_parser("content": "String content."));
