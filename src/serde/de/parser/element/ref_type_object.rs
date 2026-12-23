use winnow::{
    Parser,
    error::{ContextError, FromExternalError},
};

use crate::serde::{
    de::{
        Stream,
        parser::{
            self,
            element::{element_id, value_parser_of},
        },
    },
    raw::element::{Element, Field},
};

pub(crate) fn ref_type_object(input: &mut Stream) -> winnow::Result<Element> {
    let mut input = parser::prologue(input, "runtime_object");

    let id = element_id.parse_next(&mut input)?;
    let reference_id = element_id.parse_next(&mut input)?;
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
