use winnow::{Parser, error::ContextError};

use crate::serde::{
    de::{
        Stream,
        parser::element::util::{
            explained_bool_value, explained_float_value, explained_int_value,
            explained_primitive_class,
        },
    },
    raw::{
        element::Element,
        ty::{
            class::{Class, PrimitiveClass},
            value::Value,
        },
    },
};

pub(crate) fn parser(input: &mut Stream) -> winnow::Result<Element> {
    let class = class_parser.parse_next(input)?;
    let value = value_parser_of(class).parse_next(input)?;

    Ok(Element::BoxedPrimitiveTypeValue(Box::new(value)))
}

explained_primitive_class!(class_parser("class": "The boxed primitive class."));
explained_int_value!(int_value_parser("value": "The boxed int value."));
explained_bool_value!(bool_value_parser("value": "The boxed bool value."));
explained_float_value!(float_value_parser("value": "The boxed float value."));

fn value_parser_of<'b>(class: Class) -> impl Parser<Stream<'b>, Value, ContextError> {
    match class {
        Class::Primitive(primitive_class) => match primitive_class {
            PrimitiveClass::Bool => bool_value_parser,
            PrimitiveClass::Int => int_value_parser,
            PrimitiveClass::Float => float_value_parser,
            PrimitiveClass::Byte
            | PrimitiveClass::Char
            | PrimitiveClass::Decimal
            | PrimitiveClass::Double
            | PrimitiveClass::Short
            | PrimitiveClass::Long
            | PrimitiveClass::SByte
            | PrimitiveClass::TimeSpan
            | PrimitiveClass::DateTime
            | PrimitiveClass::UShort
            | PrimitiveClass::UInt
            | PrimitiveClass::ULong
            | PrimitiveClass::Null
            | PrimitiveClass::String => {
                unimplemented!("this primitive class was considered to be non-existent in saves")
            }
        },
        Class::Runtime(_) => unreachable!(),
    }
}
