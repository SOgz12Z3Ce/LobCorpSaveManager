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
            element::{
                boxed_primitive_type_value, string,
                util::{
                    explained_count, explained_element_kind, explained_int_value, explained_leb128,
                    explained_primitive_class, explained_runtime_class, explained_type_kind,
                    id_parser,
                },
            },
        },
    },
    raw::{
        count::Count,
        element::{Element, Field, FieldMeta, field::FieldInfo, kind::ElementKind},
        leb128_string::Leb128String,
        ty::{
            TypeKind,
            class::{Class, PrimitiveClass, RuntimeClass},
            value::Value,
        },
    },
};

pub(crate) fn parser(input: &mut Stream) -> winnow::Result<Element> {
    let mut input = parser::prologue(input, "runtime_object");

    let id = id_parser.parse_next(&mut input)?;
    let class = class_parser.parse_next(&mut input)?;

    // Fields
    let count = usize::from(field_count_parser.parse_next(&mut input)?);
    let names: Vec<Leb128String> = repeat(count, field_name_parser).parse_next(&mut input)?;
    let kinds: Vec<TypeKind> = repeat(count, field_type_kind_parser).parse_next(&mut input)?;
    let classes: Vec<Class> = kinds
        .iter()
        .map(|kind| field_class_parser_of(*kind).parse_next(&mut input))
        .collect::<Result<_, _>>()?;
    let values: Vec<Value> = classes
        .iter()
        .map(|class| value_parser_of(*class).parse_next(&mut input))
        .collect::<Result<_, _>>()?;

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

explained_runtime_class!(class_parser("class": "Runtime object class. LEB128 encoded C# type full name."));
explained_count!(field_count_parser("field_count": "Runtime object field count."));
explained_leb128!(field_name_parser("field_name": "Runtime object field name. LEB128 encoded string."));
explained_type_kind!(field_type_kind_parser("field_kind": "Runtime object field type kind."));
explained_runtime_class!(field_runtime_class_parser("field_class": "Runtime object field class. This is a runtime class. LEB128 encoded C# type full name."));
explained_primitive_class!(field_primitive_class_parser("field_class": "Runtime object field class. This is a primitive class."));
explained_int_value!(int_field_parser("field_value": "Runtime object int field value."));
explained_element_kind!(field_element_kind_parser("kind": "Runtime type kind of runtime object field."));

fn field_class_parser_of<'b>(kind: TypeKind) -> impl Parser<Stream<'b>, Class, ContextError> {
    match kind {
        TypeKind::PrimitiveType => field_primitive_class_parser,
        TypeKind::String => |_input: &mut Stream| Ok(Class::Primitive(PrimitiveClass::String)),
        TypeKind::ObjectType => |_input: &mut Stream| Ok(Class::Runtime(RuntimeClass::Object)),
        TypeKind::RuntimeType => field_runtime_class_parser,
        TypeKind::GenericType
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
