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
            util::explained_id,
        },
    },
    raw::{
        element::{Element, Field},
        id::Id,
    },
};

pub(crate) fn ref_type_object(input: &mut Stream) -> winnow::Result<Element> {
    explained_id!(reference_id("reference_id": "Reference object ID. IDs are beginning with 1 and consecutive. In C#, IDs are processed as i64, written as i32 and read as u32. So IDs should be in [1, 2147483647]."));

    let mut input = parser::prologue(input, "ref_type_object");

    let id = element_id.parse_next(&mut input)?;
    let reference_id = reference_id.parse_next(&mut input)?;
    let field_info = input
        .state
        .find(reference_id)
        .map_err(|error| ContextError::from_external_error(&input, error))?
        .clone();

    // Fields
    let fields = {
        let mut input = parser::prologue(&mut input, "fields");

        let mut buffer = Vec::new();
        for field_meta in field_info.0 {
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
