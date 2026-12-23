use winnow::Parser;

use crate::serde::{
    de::{
        Stream,
        parser::{element::value_parser_of, util::explained_primitive_class},
    },
    raw::{element::Element, ty::class::Class},
};

pub(crate) fn boxed_primitive_type_value(input: &mut Stream) -> winnow::Result<Element> {
    explained_primitive_class!(class_parser("class": "The boxed primitive class."));

    let class = class_parser.parse_next(input)?;
    let value = value_parser_of(class).parse_next(input)?;

    Ok(Element::BoxedPrimitiveTypeValue(Box::new(value)))
}
