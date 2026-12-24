use winnow::{
    Parser,
    ascii::digit1,
    combinator::alt,
    error::{ContextError, FromExternalError, ParserError},
    token::{literal, one_of, take_while},
};

use crate::serde::raw::ty::class::{Class, PrimitiveClass, RuntimeClass};

pub(crate) fn runtime_class(input: &mut &str) -> winnow::Result<RuntimeClass> {
    // if class.parse_peek(input).is_err() {
    //     class.parse_next(input);
    //     todo!()
    // }
    match class.parse_next(input)? {
        Class::Primitive(_) => Err(ContextError::from_input(input)),
        Class::Runtime(runtime_class) => Ok(runtime_class),
    }
}

fn class(input: &mut &str) -> winnow::Result<Class> {
    let (ty, parameter_count) = identifier.parse_next(input)?;
    let mut parameters = match parameter_count {
        Some(mut parameter_count) => {
            literal("[").parse_next(input)?;
            let mut buffer = Vec::new();
            loop {
                let parameter = parameter.parse_next(input)?;
                buffer.push(parameter);
                parameter_count -= 1;
                if parameter_count <= 0 {
                    break;
                }
                literal(',').parse_next(input)?;
            }
            literal("]").parse_next(input)?;
            buffer.reverse();
            buffer
        }
        None => Vec::new(),
    };

    let ty = match ty {
        "System.Boolean" => Class::Primitive(PrimitiveClass::Bool),
        "System.Byte" => Class::Primitive(PrimitiveClass::Byte),
        "System.Char" => Class::Primitive(PrimitiveClass::Char),
        "System.Decimal" => Class::Primitive(PrimitiveClass::Decimal),
        "System.Double" => Class::Primitive(PrimitiveClass::Double),
        "System.Int16" => Class::Primitive(PrimitiveClass::Short),
        "System.Int32" => Class::Primitive(PrimitiveClass::Int),
        "System.Int64" => Class::Primitive(PrimitiveClass::Long),
        "System.SByte" => Class::Primitive(PrimitiveClass::SByte),
        "System.Single" => Class::Primitive(PrimitiveClass::Float),
        "System.TimeSpan" => Class::Primitive(PrimitiveClass::TimeSpan),
        "System.DateTime" => Class::Primitive(PrimitiveClass::DateTime),
        "System.UInt16" => Class::Primitive(PrimitiveClass::UShort),
        "System.UInt32" => Class::Primitive(PrimitiveClass::UInt),
        "System.UInt64" => Class::Primitive(PrimitiveClass::ULong),
        "System.String" => Class::Primitive(PrimitiveClass::String),
        "System.Object" => Class::Runtime(RuntimeClass::Object),
        "System.Collections.Generic.Dictionary" => Class::Runtime(RuntimeClass::Dictionary(
            Box::new(pop_parameter(input, &mut parameters)?),
            Box::new(pop_parameter(input, &mut parameters)?),
        )),
        "System.Collections.Generic.GenericEqualityComparer" => Class::Runtime(
            RuntimeClass::GenericEqualityComparer(Box::new(pop_parameter(input, &mut parameters)?)),
        ),
        "System.Collections.Generic.KeyValuePair" => Class::Runtime(RuntimeClass::KeyValuePair(
            Box::new(pop_parameter(input, &mut parameters)?),
            Box::new(pop_parameter(input, &mut parameters)?),
        )),
        "System.Collections.Generic.List" => Class::Runtime(RuntimeClass::List(Box::new(
            pop_parameter(input, &mut parameters)?,
        ))),
        _ => return Err(ContextError::from_input(input)),
    };

    let mut ty = ty;
    while literal::<_, _, ContextError>("[]")
        .parse_next(input)
        .is_ok()
    {
        ty = Class::Runtime(RuntimeClass::Array(Box::new(ty)));
    }
    let ty = ty;

    Ok(ty)
}

fn identifier<'b>(input: &mut &'b str) -> winnow::Result<(&'b str, Option<usize>)> {
    let ty = take_while(0.., |c: char| {
        c.is_ascii_alphabetic() || c.is_ascii_digit() || c == '.' || c == '+'
    })
    .parse_next(input)?;
    if literal::<_, _, ContextError>("`")
        .parse_next(input)
        .is_err()
    {
        return Ok((ty, None));
    }
    let parameter_count = digit1
        .parse_next(input)?
        .parse()
        .map_err(|error| ContextError::from_external_error(input, error))?;
    Ok((ty, Some(parameter_count)))
}

fn parameter<'b>(input: &mut &'b str) -> winnow::Result<Class> {
    literal('[').parse_next(input)?;
    let class = class.parse_next(input)?;
    alt((
        literal(", mscorlib, Version=2.0.0.0, Culture=neutral, PublicKeyToken=b77a5c561934e089"),
        literal(", Assembly-CSharp, Version=1.0.0.0, Culture=neutral, PublicKeyToken=null"),
    ))
    .parse_next(input)?;
    literal(']').parse_next(input)?;
    Ok(class)
}

fn pop_parameter(input: &mut &str, parameters: &mut Vec<Class>) -> Result<Class, ContextError> {
    Ok(parameters
        .pop()
        .ok_or_else(|| ContextError::from_input(input))?)
}
