use winnow::{
    Parser,
    binary::{le_f32, le_i32, le_i64, le_u32, u8},
    error::{ContextError, FromExternalError, ParserError},
    token::take,
};

#[cfg(feature = "log")]
use crate::serde::de::log::Log;
use crate::serde::{
    de::Stream,
    raw::{
        count::Count,
        element::kind::ElementKind,
        id::Id,
        leb128_string::Leb128String,
        ty::{TypeKind, class::Class, value::Value},
    },
};

#[cfg(feature = "log")]
pub(crate) fn explain<'b, F, O>(
    input: &mut Stream<'b>,
    process: F,
    explaination: &'static str,
) -> winnow::Result<O>
where
    F: FnOnce(&mut Stream<'b>) -> winnow::Result<O>,
    O: Log,
{
    let value = process(input)?;
    input.state.log_engine.log(&value, explaination);
    Ok(value)
}

#[cfg(not(feature = "log"))]
pub(crate) fn explain<'b, F, O>(
    input: &mut Stream<'b>,
    process: F,
    _explaination: &'static str,
) -> winnow::Result<O>
where
    F: FnOnce(&mut Stream<'b>) -> winnow::Result<O>,
{
    process(input)
}

macro_rules! explained {
    ($input:ident, $parser:expr => $explaination:literal) => {
        crate::serde::de::parser::util::explain(
            &mut $input,
            move |$input| $parser.parse_next($input),
            $explaination,
        )
    };
}
pub(crate) use explained;

macro_rules! explained_parser {
    ($name:ident: $parser:ident -> $result:ty) => {
        macro_rules! $name {
            ($func:ident($stage:literal: $explaination:literal)) => {
                fn $func<'a, 'b>(
                    input: &'a mut crate::serde::de::Stream<'b>,
                ) -> winnow::Result<$result> {
                    let mut input = crate::serde::de::parser::prologue(input, $stage);
                    crate::serde::de::parser::util::explained!(input, crate::serde::de::parser::util::$parser => $explaination)
                }
            };
        }
        pub(crate) use $name;
    };
}

explained_parser!(explained_u8: u8_parser -> u8);
explained_parser!(explained_id: id_parser -> Id);
explained_parser!(explained_element_kind: element_kind_parser -> ElementKind);
explained_parser!(explained_type_kind: type_kind_parser -> TypeKind);
explained_parser!(explained_primitive_class: primitive_class_parser -> Class);
explained_parser!(explained_runtime_class: runtime_class_parser -> Class);
explained_parser!(explained_count: count_parser -> Count);
explained_parser!(explained_bool_value: bool_parser -> Value);
explained_parser!(explained_int_value: int_parser -> Value);
explained_parser!(explained_long_value: long_parser -> Value);
explained_parser!(explained_float_value: float_parser -> Value);
explained_parser!(explained_leb128: leb128_string_parser -> Leb128String);

pub(crate) fn u8_parser(input: &mut Stream) -> winnow::Result<u8> {
    u8.parse_next(input)
}

pub(crate) fn id_parser(input: &mut Stream) -> winnow::Result<Id> {
    le_u32
        .parse_next(input)?
        .try_into()
        .map_err(|error| ContextError::from_external_error(input, error))
}

pub(crate) fn element_kind_parser(input: &mut Stream) -> winnow::Result<ElementKind> {
    u8.parse_next(input)?
        .try_into()
        .map_err(|error| ContextError::from_external_error(input, error))
}

pub(crate) fn type_kind_parser(input: &mut Stream) -> winnow::Result<TypeKind> {
    u8.parse_next(input)?
        .try_into()
        .map_err(|error| ContextError::from_external_error(input, error))
}

pub(crate) fn primitive_class_parser(input: &mut Stream) -> winnow::Result<Class> {
    let code = u8.parse_next(input)?;
    Class::primitive(code).map_err(|error| ContextError::from_external_error(input, error))
}

pub(crate) fn runtime_class_parser(input: &mut Stream) -> winnow::Result<Class> {
    let name = leb128_string_parser.parse_next(input)?;
    Class::runtime(name).map_err(|error| ContextError::from_external_error(input, error))
}

pub(crate) fn count_parser(input: &mut Stream) -> winnow::Result<Count> {
    let count = le_i32.parse_next(input)?;
    if count < 0 {
        Err(ContextError::from_input(input))
    } else {
        Count::try_from(count).map_err(|error| ContextError::from_external_error(input, error))
    }
}

pub(crate) fn bool_parser(input: &mut Stream) -> winnow::Result<Value> {
    let value = u8.parse_next(input)?;
    if value != 0 {
        Ok(Value::Bool(true))
    } else {
        Ok(Value::Bool(false))
    }
}

pub(crate) fn int_parser(input: &mut Stream) -> winnow::Result<Value> {
    Ok(le_i32.parse_next(input)?.into())
}

pub(crate) fn long_parser(input: &mut Stream) -> winnow::Result<Value> {
    Ok(le_i64.parse_next(input)?.into())
}

pub(crate) fn float_parser(input: &mut Stream) -> winnow::Result<Value> {
    Ok(le_f32.parse_next(input)?.into())
}

pub(crate) fn leb128_string_parser(input: &mut Stream) -> winnow::Result<Leb128String> {
    let length = {
        let mut buffer = 0u64;
        let mut shift = 0usize;

        let mut counter = 0usize;
        loop {
            let byte = u8.parse_next(input)?;
            let end = byte & 0b10000000 == 0;
            let section = byte & 0b01111111;
            buffer |= (section as u64) << shift;
            if end {
                break;
            }
            counter += 1;

            if counter >= 5 {
                // sic (@06001598). Somehow, C# allows reading 5 bytes but
                // store them in a i32 buffer. The buffer should be larger than
                // 5 * 7 = 35 bits and unsigned.
                //
                // This is a little worrying. We choose not to process this.
                // ([...], not because they are easy, but because they are
                // hard; [...])
                return Err(ContextError::from_input(input));
            }
            shift += 7;
        }
        buffer
    };
    if length <= 0 {
        return Err(ContextError::from_input(input));
    }

    let content = take(length as usize).parse_next(input)?;
    let content = str::from_utf8(content);
    match content {
        Ok(content) => Ok(content.into()),
        Err(error) => Err(ContextError::from_external_error(input, error)),
    }
}
