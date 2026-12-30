use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Spec {
    pub version: String,
    pub release_date: String,
    pub sections: Vec<String>,
    pub types: Vec<TypeDef>,
    pub methods: Vec<MethodDef>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TypeDef {
    pub name: String,
    pub section: String,
    pub description: String,
    pub kind: TypeKind,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum TypeKind {
    Object {
        fields: Vec<Field>,
    },
    Union {
        variants: Vec<String>,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        native_forms: Vec<TypeExpr>,
        discriminator: Option<Discriminator>,
    },
    Marker,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Field {
    pub name: String,
    pub ty: TypeExpr,
    pub required: bool,
    pub description: String,
    pub constraints: Vec<Constraint>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MethodDef {
    pub name: String,
    pub section: String,
    pub description: String,
    pub params: Vec<Field>,
    pub returns: Option<TypeExpr>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(
    tag = "kind",
    content = "value",
    rename_all = "snake_case",
    deny_unknown_fields
)]
pub enum TypeExpr {
    Integer,
    Float,
    Boolean,
    True,
    String,
    InputFile,
    Named(String),
    Array(Box<TypeExpr>),
    OneOf(Vec<TypeExpr>),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum Discriminator {
    Tagged {
        field: String,
        mapping: BTreeMap<String, String>,
    },
    TaggedAlternatives {
        field: String,
        mapping: BTreeMap<String, Vec<String>>,
    },
    Value {
        field: String,
        value: serde_json::Value,
        matching: String,
        otherwise: String,
    },
    Untagged,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", content = "value", rename_all = "snake_case")]
pub enum Constraint {
    Length {
        min: u64,
        max: u64,
        unit: LengthUnit,
    },
    Range {
        min: i64,
        max: i64,
    },
    Default(String),
    Values(Vec<String>),
    Constant(String),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LengthUnit {
    Characters,
    Bytes,
    Items,
}
