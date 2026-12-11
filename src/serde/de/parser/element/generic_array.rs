use winnow::Parser;

use crate::serde::{
    de::{
        Stream,
        parser::{
            self,
            element::util::{count_wrapper, id_parser, u8_wrapper},
        },
    },
    raw::{count::Count, element::Element},
};

pub(crate) fn parser(input: &mut Stream) -> winnow::Result<Element> {
    let mut input = parser::prologue(input, "generic_array");

    let id = id_parser.parse_next(&mut input)?;
    overview_parser.parse_next(&mut input)?;
    let rank = rank_parser.parse_next(&mut input)?;

    todo!()
}

u8_wrapper!(overview_parser("overview": "Overview byte. If the array has array members, then it's '0x01'. Otherwise, if the array is a 1-dimension array, then it's '0x00'. Otherwise, it's '0x02'. This is not so useful so it is unused."));
count_wrapper!(rank_parser("rank": "Generic array rank. Also known as count of dimensions."));
