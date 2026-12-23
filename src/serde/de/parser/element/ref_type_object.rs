use winnow::{
    Parser,
    error::{ContextError, FromExternalError},
};

use crate::serde::{
    de::{
        Stream,
        parser::{
            self,
            element::{
                boxed_primitive_type_value, string,
                util::{explained_element_kind, explained_int_value, id_parser},
            },
        },
    },
    raw::{
        element::{Element, Field, kind::ElementKind},
        ty::{
            class::{Class, PrimitiveClass},
            value::Value,
        },
    },
};

pub(crate) fn parser(input: &mut Stream) -> winnow::Result<Element> {
    let mut input = parser::prologue(input, "runtime_object");

    let id = id_parser.parse_next(&mut input)?;
    let reference_id = id_parser.parse_next(&mut input)?;
    let field_info = input
        .state
        .find(reference_id)
        .map_err(|error| ContextError::from_external_error(&input, error))?;
    let fields = {
        let mut buffer = Vec::new();
        for field_meta in field_info.0.clone() {
            let class = field_meta.class;
            let value = value_parser_of(class).parse_next(&mut input)?;
            buffer.push(Field::new(field_meta, value));
        }
        buffer
    };

    Ok(Element::RefTypeObject {
        id,
        reference_id,
        fields,
    })
}

explained_int_value!(int_field_parser("field_value": "Runtime object int field value."));
explained_element_kind!(field_element_kind_parser("kind": "Runtime type kind of runtime object field."));

fn value_parser_of<'b>(class: Class) -> impl Parser<Stream<'b>, Value, ContextError> {
    match class {
        Class::Primitive(primitive_class) => match primitive_class {
            PrimitiveClass::Int => int_field_parser,
            PrimitiveClass::String => runtime_field_parser,
            PrimitiveClass::Bool
            | PrimitiveClass::Byte
            | PrimitiveClass::Char
            | PrimitiveClass::Decimal
            | PrimitiveClass::Double
            | PrimitiveClass::Short
            | PrimitiveClass::Long
            | PrimitiveClass::SByte
            | PrimitiveClass::Float
            | PrimitiveClass::TimeSpan
            | PrimitiveClass::DateTime
            | PrimitiveClass::UShort
            | PrimitiveClass::UInt
            | PrimitiveClass::ULong
            | PrimitiveClass::Null => {
                unimplemented!("this primitive class was considered to be non-existent in saves")
            }
        },
        Class::Runtime(_) => runtime_field_parser,
    }
}

fn runtime_field_parser(input: &mut Stream) -> winnow::Result<Value> {
    let mut input = parser::prologue(input, "field_value");

    let kind = field_element_kind_parser.parse_next(&mut input)?;
    match kind {
        ElementKind::String => string::parser.parse_next(&mut input).map(Into::into),
        ElementKind::BoxedPrimitiveTypeValue => boxed_primitive_type_value::parser
            .parse_next(&mut input)
            .map(Into::into),
        ElementKind::ObjectReference => id_parser.parse_next(&mut input).map(Into::into),
        ElementKind::Header
        | ElementKind::RefTypeObject
        | ElementKind::UntypedRuntimeObject
        | ElementKind::UntypedExternalObject
        | ElementKind::RuntimeObject
        | ElementKind::ExternalObject
        | ElementKind::GenericArray
        | ElementKind::NullValue
        | ElementKind::End
        | ElementKind::Assembly
        | ElementKind::ArrayFiller8b
        | ElementKind::ArrayFiller32b
        | ElementKind::ArrayOfPrimitiveType
        | ElementKind::ArrayOfObject
        | ElementKind::ArrayOfString
        | ElementKind::Method
        | ElementKind::Unknown4
        | ElementKind::Unknown5
        | ElementKind::MethodCall
        | ElementKind::MethodResponse => {
            unimplemented!("this runtime field kind was considered to be non-existent in saves")
        }
    }
}
