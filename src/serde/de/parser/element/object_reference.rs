use winnow::Parser;

use crate::serde::{
    de::{
        Stream,
        parser::{self, element::element_id},
    },
    raw::element::Element,
};

pub(crate) fn object_reference(input: &mut Stream) -> winnow::Result<Element> {
    let mut input = parser::prologue(input, "object_reference");

    let id = element_id.parse_next(&mut input)?;

    Ok(Element::ObjectReference(id))
}
