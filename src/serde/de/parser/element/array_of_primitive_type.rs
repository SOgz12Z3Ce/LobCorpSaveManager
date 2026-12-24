use winnow::{Parser, combinator::repeat};

use crate::serde::{
    de::{
        Stream,
        parser::{
            self,
            element::{element_id, value_parser_of},
            util::{explained_count, explained_primitive_class},
        },
    },
    raw::{
        count::Count,
        element::Element,
        ty::{class::Class, value::Value},
    },
};

pub(crate) fn array_of_primitive_type(input: &mut Stream) -> winnow::Result<Element> {
    explained_primitive_class!(class("class": "The primitive type of array member."));
    explained_count!(count("count": "Array member count."));

    let mut input = parser::prologue(input, "array_of_primitive_type");

    let id = element_id.parse_next(&mut input)?;
    let count = usize::from(count.parse_next(&mut input)?);
    let class = class.parse_next(&mut input)?;

    // Values
    let values = {
        let mut input = parser::prologue(&mut input, "values");

        let values: Vec<Value> = repeat(count, value_parser_of(&class)).parse_next(&mut input)?;
        values
    };

    Ok(Element::ArrayOfPrimitiveType { id, class, values })
}
