mod boxed_primitive_type_value;
mod generic_array;
mod ref_type_object;
mod runtime_object;
mod string;
mod util;

use winnow::Parser;

use crate::serde::{
    de::{Stream, parser::element::util::explained_element_kind},
    raw::element::{Element, kind::ElementKind},
};

pub(crate) fn element_parser(input: &mut Stream) -> winnow::Result<Element> {
    match leading_element_kind_parser.parse_next(input)? {
        ElementKind::RuntimeObject => runtime_object::parser.parse_next(input),
        ElementKind::String => string::parser.parse_next(input),
        ElementKind::GenericArray => generic_array::parser.parse_next(input),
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

explained_element_kind!(leading_element_kind_parser("kind": "Element kind. Every element is leaded with this tag."));
