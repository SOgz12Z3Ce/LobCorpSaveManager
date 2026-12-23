use winnow::{
    Parser,
    combinator::repeat,
    error::{ContextError, FromExternalError},
};

use crate::serde::{
    de::{
        Stream,
        parser::{
            self,
            element::{class_parser_of, element_id, value_parser_of},
            util::{
                explained_count, explained_leb128, explained_runtime_class, explained_type_kind,
            },
        },
    },
    raw::{
        count::Count,
        element::{Element, Field, FieldMeta, field::FieldInfo},
        leb128_string::Leb128String,
        ty::{TypeKind, class::Class, value::Value},
    },
};

pub(crate) fn runtime_object(input: &mut Stream) -> winnow::Result<Element> {
    explained_runtime_class!(class("class": "Runtime object class. LEB128 encoded C# type full name."));
    explained_count!(field_count("count": "Runtime object field count."));
    explained_leb128!(field_name("name": "Runtime object field name. LEB128 encoded string."));
    explained_type_kind!(field_type_kind("kind": "Runtime object field type kind."));

    let mut input = parser::prologue(input, "runtime_object");

    let id = element_id.parse_next(&mut input)?;
    let class = class.parse_next(&mut input)?;

    // Fields
    let (names, kinds, classes) = {
        let mut input = parser::prologue(&mut input, "fields");

        let count = usize::from(field_count.parse_next(&mut input)?);
        let names: Vec<Leb128String> = repeat(count, field_name).parse_next(&mut input)?;
        let kinds: Vec<TypeKind> = repeat(count, field_type_kind).parse_next(&mut input)?;
        let classes: Vec<Class> = kinds
            .iter()
            .map(|kind| class_parser_of(*kind).parse_next(&mut input))
            .collect::<Result<_, _>>()?;
        (names, kinds, classes)
    };

    // Values
    let values = {
        let mut input = parser::prologue(&mut input, "values");

        let values: Vec<Value> = classes
            .iter()
            .map(|class| value_parser_of(*class).parse_next(&mut input))
            .collect::<Result<_, _>>()?;
        values
    };

    // Fill element fields
    let field_metas: Vec<FieldMeta> = names
        .into_iter()
        .zip(kinds)
        .zip(classes)
        .map(|((name, kind), class)| FieldMeta::new(name, kind, class))
        .collect();
    let fields: Vec<Field> = field_metas
        .clone()
        .into_iter()
        .zip(values)
        .map(|(field_meta, value)| Field::new(field_meta, value))
        .collect();

    // Register field infomation
    let field_info = FieldInfo::new(field_metas);
    input
        .state
        .register(id, field_info)
        .map_err(|error| ContextError::from_external_error(&input, error))?;

    Ok(Element::RuntimeObject { id, class, fields })
}
