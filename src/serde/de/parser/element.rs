mod boxed_primitive_type_value;
mod generic_array;
mod ref_type_object;
mod runtime_object;
mod string;

use winnow::Parser;

use crate::serde::{
    de::{
        Stream,
        parser::{
            element::{
                generic_array::generic_array, runtime_object::runtime_object, string::string,
            },
            util::{explained_element_kind, explained_id},
        },
    },
    raw::{
        element::{Element, kind::ElementKind},
        id::Id,
    },
};

pub(crate) fn element(input: &mut Stream) -> winnow::Result<Element> {
    match leading_element_kind.parse_next(input)? {
        ElementKind::RuntimeObject => runtime_object.parse_next(input),
        ElementKind::String => string.parse_next(input),
        ElementKind::GenericArray => generic_array.parse_next(input),
        ElementKind::End => Ok(Element::End),
        ElementKind::Header
        | ElementKind::RefTypeObject
        | ElementKind::UntypedRuntimeObject
        | ElementKind::UntypedExternalObject
        | ElementKind::ExternalObject
        | ElementKind::BoxedPrimitiveTypeValue
        | ElementKind::ObjectReference
        | ElementKind::NullValue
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
            unimplemented!("this element kind was considered to be non-existent in saves")
        }
    }
}

explained_element_kind!(leading_element_kind("kind": "Element kind. Every element is with this leading tag."));
explained_id!(element_id("id": "Element ID. IDs are beginning with 1 and consecutive. In C#, IDs are processed as i64, written as i32 and read as u32. So IDs should be in [1, 2147483647]."));
