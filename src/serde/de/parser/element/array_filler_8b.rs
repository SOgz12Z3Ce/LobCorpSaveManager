use winnow::{Parser, binary::u8};

use crate::serde::{
    de::{
        Stream,
        parser::{self, util::explained},
    },
    raw::{element::Element, u8_size::U8Size},
};

pub(crate) fn array_filler_8b(input: &mut Stream) -> winnow::Result<Element> {
    let mut input = parser::prologue(input, "array_filler_8b");

    let length = explained!(input, length => "Array filler 8b length.")?;

    Ok(Element::ArrayFiller8b { length })
}

fn length(input: &mut Stream) -> winnow::Result<U8Size> {
    Ok(u8.parse_next(input)?.into())
}
