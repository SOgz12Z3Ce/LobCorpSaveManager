use winnow::Parser;

use crate::serde::{
    de::{
        Stream,
        parser::{self, element::value_parser_of, util::explained_primitive_class},
    },
    raw::{element::Element, ty::class::Class},
};

pub(crate) fn boxed_primitive_type_value(input: &mut Stream) -> winnow::Result<Element> {
    explained_primitive_class!(class_parser("class": "The boxed primitive class."));

    let mut input = parser::prologue(input, "boxed_primitive_type_value");

    let class = class_parser.parse_next(&mut input)?;

    // Value
    let value = {
        let mut input = parser::prologue(&mut input, "value");

        let value = value_parser_of(&class).parse_next(&mut input)?;
        value
    };

    Ok(Element::BoxedPrimitiveTypeValue(Box::new(value)))
}
