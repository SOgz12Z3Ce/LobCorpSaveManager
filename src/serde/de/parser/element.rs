mod array_of_primitive_type;
mod assembly;
mod boxed_primitive_type_value;
mod generic_array;
mod object_reference;
mod ref_type_object;
mod runtime_object;
mod string;

use winnow::{
    Parser,
    error::{ContextError, FromExternalError},
};

use crate::serde::{
    de::{
        Stream,
        parser::{
            element::{
                array_of_primitive_type::array_of_primitive_type, assembly::assembly,
                boxed_primitive_type_value::boxed_primitive_type_value,
                generic_array::generic_array, object_reference::object_reference,
                ref_type_object::ref_type_object, runtime_object::runtime_object, string::string,
            },
            util::{
                explained_bool_value, explained_element_kind, explained_float_value, explained_id,
                explained_int_value, explained_long_value, explained_primitive_class,
                explained_runtime_class,
            },
        },
    },
    raw::{
        element::{Element, kind::ElementKind},
        id::Id,
        ty::{
            TypeKind,
            class::{Class, PrimitiveClass, RuntimeClass},
            value::Value,
        },
    },
};

pub(crate) fn element(input: &mut Stream) -> winnow::Result<Element> {
    explained_element_kind!(leading_element_kind("kind": "Element kind. Every element has this leading tag."));

    match leading_element_kind.parse_next(input)? {
        ElementKind::RefTypeObject => ref_type_object,
        ElementKind::RuntimeObject => runtime_object,
        ElementKind::String => string,
        ElementKind::GenericArray => generic_array,
        ElementKind::BoxedPrimitiveTypeValue => boxed_primitive_type_value,
        ElementKind::ObjectReference => object_reference,
        ElementKind::End => |_input: &mut Stream| Ok(Element::End),
        ElementKind::Assembly => assembly,
        ElementKind::ArrayOfPrimitiveType => array_of_primitive_type,
        ElementKind::Header
        | ElementKind::UntypedRuntimeObject
        | ElementKind::UntypedExternalObject
        | ElementKind::ExternalObject
        | ElementKind::NullValue
        | ElementKind::ArrayFiller8b
        | ElementKind::ArrayFiller32b
        | ElementKind::ArrayOfObject
        | ElementKind::ArrayOfString
        | ElementKind::Method
        | ElementKind::Unknown4
        | ElementKind::Unknown5
        | ElementKind::MethodCall
        | ElementKind::MethodResponse => {
            unimplemented!("this element kind was considered to be non-existent in saves")
        }
    }
    .parse_next(input)
}

// utils

explained_id!(element_id("id": "Element object ID. IDs are beginning with 1 and consecutive. In C#, IDs are processed as i64, written as i32 and read as u32. So IDs should be in [1, 2147483647]."));

fn runtime_value(input: &mut Stream) -> winnow::Result<Value> {
    element.parse_next(input).map(Into::into)
}

fn class_parser_of<'b>(kind: TypeKind) -> impl Parser<Stream<'b>, Class, ContextError> {
    explained_primitive_class!(primitive_class("class": "Primitive class."));
    explained_primitive_class!(member_primitive_class("member_class": "The primitive class of the array."));
    explained_runtime_class!(runtime_class("class": "Runtime class. LEB128 encoded C# type full name."));

    match kind {
        TypeKind::PrimitiveType => primitive_class,
        TypeKind::String => |_input: &mut Stream| Ok(Class::Primitive(PrimitiveClass::String)),
        TypeKind::ObjectType => |_input: &mut Stream| Ok(Class::Runtime(RuntimeClass::Object)),
        TypeKind::RuntimeType => runtime_class,
        TypeKind::ArrayOfPrimitiveType => |input: &mut Stream| {
            let class = match member_primitive_class.parse_next(input)? {
                Class::Primitive(primitive_class) => primitive_class,
                Class::Runtime(_) => unreachable!(),
            };
            let name = class
                .full_name()
                .map_err(|error| ContextError::from_external_error(input, error))?;
            Class::runtime(format!("{name}[]").into())
                .map_err(|error| ContextError::from_external_error(input, error))
        },
        TypeKind::GenericType | TypeKind::ArrayOfObject | TypeKind::ArrayOfString => {
            unimplemented!("this type kind was considered to be non-existent in saves")
        }
    }
}

fn value_parser_of<'b>(class: Class) -> impl Parser<Stream<'b>, Value, ContextError> {
    explained_bool_value!(bool_value("value": "Bool value."));
    explained_int_value!(int_value("value": "Int value."));
    explained_long_value!(long_value("value": "Long value."));
    explained_float_value!(float_value("value": "Float value."));

    match class {
        Class::Primitive(primitive_class) => match primitive_class {
            PrimitiveClass::Bool => bool_value,
            PrimitiveClass::Int => int_value,
            PrimitiveClass::Long => long_value,
            PrimitiveClass::Float => float_value,
            PrimitiveClass::String => runtime_value,
            PrimitiveClass::Byte
            | PrimitiveClass::Char
            | PrimitiveClass::Decimal
            | PrimitiveClass::Double
            | PrimitiveClass::Short
            | PrimitiveClass::SByte
            | PrimitiveClass::TimeSpan
            | PrimitiveClass::DateTime
            | PrimitiveClass::UShort
            | PrimitiveClass::UInt
            | PrimitiveClass::ULong
            | PrimitiveClass::Null => {
                unimplemented!("this primitive class was considered to be non-existent in saves")
            }
        },
        Class::Runtime(_) => runtime_value,
    }
}
