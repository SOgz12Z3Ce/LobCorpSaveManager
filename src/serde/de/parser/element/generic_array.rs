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
                element::{
                    ref_type_object, runtime_object,
                    util::{
                        explained_count, explained_element_kind, explained_runtime_class,
                        explained_type_kind, explained_u8, id_parser,
                    },
                },
            },
        },
        raw::{
            count::Count,
            element::{Element, kind::ElementKind},
            ty::{
                TypeKind,
                class::{Class, PrimitiveClass},
                value::Value,
            },
        },
    },
};

pub(crate) fn parser(input: &mut Stream) -> winnow::Result<Element> {
    let mut input = parser::prologue(input, "generic_array");

    let id = id_parser.parse_next(&mut input)?;
    overview_parser.parse_next(&mut input)?;
    let rank = rank_parser.parse_next(&mut input)?;
    if usize::from(rank) != 1 {
        return Err(ContextError::from_external_error(
            &input,
            Error::NotImplemented {
                message: String::from("GenericArray has more than 1 dimensions."),
            },
        ));
    }
    // let sizes: Vec<Count> = repeat(usize::from(rank), size_parser).parse_next(&mut input)?;
    let length = size_parser.parse_next(&mut input)?;
    let member_type_kind = member_type_kind_parser.parse_next(&mut input)?;
    let member_class = member_class_parser_of(member_type_kind).parse_next(&mut input)?;
    let values: Vec<Value> =
        repeat(usize::from(length), value_parser_of(member_class)).parse_next(&mut input)?;

    Ok(Element::GenericArray {
        id,
        length,
        class: member_class,
        values,
    })
}

explained_u8!(overview_parser("overview": "Overview byte. If the array has array members, then it's '0x01'. Otherwise, if the array is a 1-dimension array, then it's '0x00'. Otherwise, it's '0x02'. This is not so useful so it is unused."));
explained_count!(rank_parser("rank": "Generic array rank. Also known as count of dimensions."));
explained_count!(size_parser("size": "Generic array dimension size."));
explained_type_kind!(member_type_kind_parser("member_type_kind": "Generic array member type kind."));
explained_runtime_class!(member_runtime_class_parser("member_class": "Generic array member class. This is a runtime class. LEB128 encoded C# type full name."));
explained_element_kind!(member_element_kind_parser("kind": "Runtime type kind of generic array member."));

fn member_class_parser_of<'b>(kind: TypeKind) -> impl Parser<Stream<'b>, Class, ContextError> {
    match kind {
        TypeKind::RuntimeType => member_runtime_class_parser,
        TypeKind::PrimitiveType
        | TypeKind::String
        | TypeKind::ObjectType
        | TypeKind::GenericType
        | TypeKind::ArrayOfObject
        | TypeKind::ArrayOfString
        | TypeKind::ArrayOfPrimitiveType => {
            unimplemented!("this field type kind was considered to be non-existent in saves")
        }
    }
}

fn value_parser_of<'b>(class: Class) -> impl Parser<Stream<'b>, Value, ContextError> {
    match class {
        Class::Primitive(primitive_class) => match primitive_class {
            PrimitiveClass::Bool
            | PrimitiveClass::Byte
            | PrimitiveClass::Char
            | PrimitiveClass::Decimal
            | PrimitiveClass::Double
            | PrimitiveClass::Short
            | PrimitiveClass::Int
            | PrimitiveClass::Long
            | PrimitiveClass::SByte
            | PrimitiveClass::Float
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
        Class::Runtime(_) => runtime_field_parser,
    }
}

fn runtime_field_parser(input: &mut Stream) -> winnow::Result<Value> {
    let mut input = parser::prologue(input, "field_value");

    let kind = member_element_kind_parser.parse_next(&mut input)?;
    match kind {
        ElementKind::RefTypeObject => ref_type_object::parser,
        ElementKind::RuntimeObject => runtime_object::parser,
        ElementKind::Header
        | ElementKind::UntypedRuntimeObject
        | ElementKind::UntypedExternalObject
        | ElementKind::ExternalObject
        | ElementKind::String
        | ElementKind::GenericArray
        | ElementKind::BoxedPrimitiveTypeValue
        | ElementKind::ObjectReference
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
    .parse_next(&mut input)
    .map(Into::into)
}
