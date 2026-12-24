use winnow::{
    Parser,
    combinator::repeat,
    error::{ContextError, FromExternalError},
};

use crate::{
    error::Error,
    serde::{
        de::{
            Stream,
            parser::{
                self,
                element::{class_parser_of, element_id, value_parser_of},
                util::{explained_count, explained_type_kind, explained_u8},
            },
        },
        raw::{
            count::Count,
            element::Element,
            ty::{TypeKind, value::Value},
        },
    },
};

pub(crate) fn generic_array(input: &mut Stream) -> winnow::Result<Element> {
    explained_u8!(overview("overview": "Overview byte. If the array has array members, then it's '0x01'. Otherwise, if the array is a 1-dimension array, then it's '0x00'. Otherwise, it's '0x02'. This is not so useful so it is unused."));
    explained_count!(rank("rank": "Generic array rank. Also known as dimension count."));
    explained_count!(size("size": "Generic array dimension size."));
    explained_type_kind!(member_type_kind("type_kind": "Generic array member type kind."));

    let mut input = parser::prologue(input, "generic_array");

    let id = element_id.parse_next(&mut input)?;
    overview.parse_next(&mut input)?;
    let rank = rank.parse_next(&mut input)?;
    if usize::from(rank) != 1 {
        return Err(ContextError::from_external_error(
            &input,
            Error::NotImplemented {
                message: String::from("GenericArray has more than 1 dimensions."),
            },
        ));
    }
    // let sizes: Vec<Count> = repeat(usize::from(rank), size_parser).parse_next(&mut input)?;
    let length = size.parse_next(&mut input)?;

    // Members
    let (class, values) = {
        let mut input = parser::prologue(&mut input, "members");

        let kind = member_type_kind.parse_next(&mut input)?;
        let class = class_parser_of(kind).parse_next(&mut input)?;

        // Values
        let values = {
            let mut input = parser::prologue(&mut input, "values");

            let values: Vec<Value> =
                repeat(usize::from(length), value_parser_of(&class)).parse_next(&mut input)?;
            values
        };
        (class, values)
    };

    Ok(Element::GenericArray {
        id,
        length,
        class,
        values,
    })
}
