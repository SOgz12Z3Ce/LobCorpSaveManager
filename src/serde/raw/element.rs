pub(crate) mod field;
pub(crate) mod kind;

use crate::serde::raw::{
    count::Count,
    id::Id,
    leb128_string::Leb128String,
    ty::{TypeKind, class::Class, value::Value},
    u8_size::U8Size,
};

#[allow(unused)] // TODO: It will be used someday.
#[derive(Debug)]
pub(crate) enum Element {
    // Header,
    RefTypeObject {
        id: Id,
        reference_id: Id,
        fields: Vec<Field>,
    },
    // UntypedRuntimeObject,
    // UntypedExternalObject,
    RuntimeObject {
        id: Id,
        class: Class,
        fields: Vec<Field>,
    },
    // ExternalObject,
    String {
        id: Id,
        content: Leb128String,
    },
    /// Only 1-dimension array implemented.
    GenericArray {
        id: Id,
        length: Count,
        class: Class,
        values: Vec<Value>,
    },
    BoxedPrimitiveTypeValue(Box<Value>),
    ObjectReference(Id),
    NullValue,
    End,
    Assembly {
        id: Id,
        name: Leb128String,
    },
    ArrayFiller8b {
        length: U8Size,
    },
    // ArrayFiller32b,
    ArrayOfPrimitiveType {
        id: Id,
        class: Class,
        values: Vec<Value>,
    },
    // ArrayOfObject,
    // ArrayOfString,
    // Method,
    // Unknown4,
    // Unknown5,
    // MethodCall,
    // MethodResponse,
}

#[allow(unused)] // TODO: It will be used someday.
#[derive(Debug, Clone)]
pub(crate) struct FieldMeta {
    name: Leb128String,
    kind: TypeKind,
    pub(crate) class: Class,
}

impl FieldMeta {
    pub(crate) fn new(name: Leb128String, kind: TypeKind, class: Class) -> Self {
        Self { name, kind, class }
    }
}

#[allow(unused)] // TODO: It will be used someday.
#[derive(Debug)]
pub(crate) struct Field {
    meta: FieldMeta,
    value: Value,
}

impl Field {
    pub(crate) fn new(meta: FieldMeta, value: Value) -> Self {
        Self { meta, value }
    }
}
