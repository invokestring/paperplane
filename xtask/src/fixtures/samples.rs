use std::collections::{BTreeMap, TryReserveError};
use std::num::TryFromIntError;

use serde_json::{Map, Value};

use crate::codegen::graph::{GraphError, TypeGraph};
use crate::spec::ir::{
    Constraint, Field, LengthUnit, MethodDef, Spec, TypeDef, TypeExpr, TypeKind,
};

#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum SampleError {
    #[error("cannot sample invalid type graph: {0}")]
    Graph(#[from] GraphError),
    #[error("{location}: {message}")]
    Definition { location: String, message: String },
    #[error("required recursion has no finite sample: {path}", path = .path.join(" -> "))]
    Cycle { path: Vec<String> },
    #[error("{location}: invalid constant {value:?}: {source}")]
    Constant {
        location: String,
        value: String,
        #[source]
        source: serde_json::Error,
    },
    #[error("{location}: sample length does not fit this platform: {source}")]
    Length {
        location: String,
        #[source]
        source: TryFromIntError,
    },
    #[error("{location}: cannot allocate sample: {source}")]
    Allocation {
        location: String,
        #[source]
        source: TryReserveError,
    },
}

#[derive(Debug)]
pub struct Samples<'a> {
    types: BTreeMap<&'a str, &'a TypeDef>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Fields {
    Required,
    All,
}

impl<'a> Samples<'a> {
    pub fn new(spec: &'a Spec) -> Result<Self, SampleError> {
        TypeGraph::new(spec)?;
        Ok(Self {
            types: spec
                .types
                .iter()
                .map(|definition| (definition.name.as_str(), definition))
                .collect(),
        })
    }

    pub fn for_type(&self, name: &str) -> Result<Value, SampleError> {
        self.named(name, &mut Vec::new(), Fields::Required)
    }

    pub fn maximal_type(&self, name: &str) -> Result<Value, SampleError> {
        self.named(name, &mut Vec::new(), Fields::All)
    }

    pub fn maximal_method(&self, method: &MethodDef) -> Result<Value, SampleError> {
        let mut object = Map::new();
        for field in &method.params {
            let value = self.field(
                field,
                &format!("{}.{}", method.name, field.name),
                &mut Vec::new(),
                Fields::All,
            )?;
            object.insert(field.name.clone(), value);
        }
        Ok(Value::Object(object))
    }

    pub fn for_expression(&self, ty: &TypeExpr) -> Result<Value, SampleError> {
        self.expression(ty, "native form", &mut Vec::new(), Fields::Required)
    }

    pub fn with_field(&self, name: &str, field: &str) -> Result<Value, SampleError> {
        let location = format!("{name}.{field}");
        let definition = self.definition(name)?;
        let TypeKind::Object { fields } = &definition.kind else {
            return Err(invalid(&location, "expected an object"));
        };
        let selected = fields
            .iter()
            .find(|candidate| candidate.name == field)
            .ok_or_else(|| invalid(&location, "field does not exist"))?;
        let mut object = self.for_type(name)?;
        let value = self.field(selected, &location, &mut Vec::new(), Fields::Required)?;
        let Value::Object(ref mut fields) = object else {
            return Err(invalid(&location, "sample is not an object"));
        };
        fields.insert(field.into(), value);
        Ok(object)
    }

    fn definition(&self, name: &str) -> Result<&'a TypeDef, SampleError> {
        self.types
            .get(name)
            .copied()
            .ok_or_else(|| invalid(name, "unknown type"))
    }

    fn named(
        &self,
        name: &str,
        stack: &mut Vec<String>,
        mode: Fields,
    ) -> Result<Value, SampleError> {
        let definition = self.definition(name)?;
        if stack.iter().any(|parent| parent == name) {
            if mode == Fields::All {
                return self.named(name, &mut Vec::new(), Fields::Required);
            }
            return Err(SampleError::Cycle {
                path: stack.iter().cloned().chain([name.into()]).collect(),
            });
        }
        if name == "InputFile" {
            return Ok(Value::String("file-id".into()));
        }
        stack.push(name.into());
        let result = self.type_value(definition, stack, mode);
        stack.pop();
        result
    }

    fn type_value(
        &self,
        definition: &TypeDef,
        stack: &mut Vec<String>,
        mode: Fields,
    ) -> Result<Value, SampleError> {
        match &definition.kind {
            TypeKind::Object { fields } => {
                let mut object = Map::new();
                for field in fields
                    .iter()
                    .filter(|field| field.required || mode == Fields::All)
                {
                    let location = format!("{}.{}", definition.name, field.name);
                    object.insert(
                        field.name.clone(),
                        self.field(field, &location, stack, mode)?,
                    );
                }
                Ok(Value::Object(object))
            }
            TypeKind::Union {
                variants,
                native_forms,
                ..
            } => {
                let variants: Vec<_> = native_forms
                    .iter()
                    .cloned()
                    .chain(variants.iter().map(|name| TypeExpr::Named(name.clone())))
                    .collect();
                self.alternative(&variants, &definition.name, stack, mode)
            }
            TypeKind::Marker => Ok(Value::Object(Map::new())),
        }
    }

    fn field(
        &self,
        field: &Field,
        location: &str,
        stack: &mut Vec<String>,
        mode: Fields,
    ) -> Result<Value, SampleError> {
        if let Some(value) = field.constraints.iter().find_map(|constraint| {
            if let Constraint::Constant(value) = constraint {
                Some(value)
            } else {
                None
            }
        }) {
            return constant(&field.ty, value, location);
        }
        if let Some(values) = field.constraints.iter().find_map(|constraint| {
            if let Constraint::Values(values) = constraint {
                Some(values)
            } else {
                None
            }
        }) {
            if field.ty != TypeExpr::String {
                return Err(invalid(location, "enumerated values require a string"));
            }
            return values
                .first()
                .cloned()
                .map(Value::String)
                .ok_or_else(|| invalid(location, "enum has no values"));
        }
        match &field.ty {
            TypeExpr::Integer => {
                let (minimum, maximum) = range(field, location)?;
                Ok(Value::from(1_i64.clamp(minimum, maximum)))
            }
            TypeExpr::Float => {
                let (minimum, maximum) = range(field, location)?;
                let minimum = serde_json::Number::from(minimum)
                    .as_f64()
                    .expect("every i64 has a finite f64 representation");
                let maximum = serde_json::Number::from(maximum)
                    .as_f64()
                    .expect("every i64 has a finite f64 representation");
                Ok(Value::from(1.25_f64.clamp(minimum, maximum)))
            }
            TypeExpr::String => string(field, location),
            TypeExpr::Array(item) => {
                let (minimum, maximum) = length(field, location, LengthUnit::Items)?;
                self.array(item, location, stack, minimum, maximum, mode)
            }
            ty => self.expression(ty, location, stack, mode),
        }
    }

    fn expression(
        &self,
        ty: &TypeExpr,
        location: &str,
        stack: &mut Vec<String>,
        mode: Fields,
    ) -> Result<Value, SampleError> {
        match ty {
            TypeExpr::Integer => Ok(Value::from(1)),
            TypeExpr::Float => Ok(Value::from(1.25)),
            TypeExpr::Boolean => Ok(Value::Bool(false)),
            TypeExpr::True => Ok(Value::Bool(true)),
            TypeExpr::String => Ok(Value::String("sample".into())),
            TypeExpr::InputFile => Ok(Value::String("file-id".into())),
            TypeExpr::Named(name) => self.named(name, stack, mode),
            TypeExpr::Array(item) => self.array(item, location, stack, 0, u64::MAX, mode),
            TypeExpr::OneOf(variants) => self.alternative(variants, location, stack, mode),
        }
    }

    fn alternative(
        &self,
        variants: &[TypeExpr],
        location: &str,
        stack: &mut Vec<String>,
        mode: Fields,
    ) -> Result<Value, SampleError> {
        let mut recursive = None;
        for variant in variants {
            match self.expression(variant, location, stack, mode) {
                Ok(value) => return Ok(value),
                Err(error @ SampleError::Cycle { .. }) => recursive = Some(error),
                Err(error) => return Err(error),
            }
        }
        Err(recursive.unwrap_or_else(|| invalid(location, "union has no variants")))
    }

    fn array(
        &self,
        item: &TypeExpr,
        location: &str,
        stack: &mut Vec<String>,
        minimum: u64,
        maximum: u64,
        mode: Fields,
    ) -> Result<Value, SampleError> {
        let count = 1_u64.clamp(minimum, maximum);
        if count == 0 {
            return Ok(Value::Array(vec![]));
        }
        let item = match self.expression(item, location, stack, mode) {
            Ok(value) => value,
            Err(SampleError::Cycle { .. }) if minimum == 0 => return Ok(Value::Array(vec![])),
            Err(error) => return Err(error),
        };
        let count = sample_length(count, location)?;
        let mut items = Vec::new();
        items
            .try_reserve_exact(count)
            .map_err(|source| SampleError::Allocation {
                location: location.into(),
                source,
            })?;
        items.extend(std::iter::repeat_n(item, count));
        Ok(Value::Array(items))
    }
}

fn constant(ty: &TypeExpr, value: &str, location: &str) -> Result<Value, SampleError> {
    let failure = |source| SampleError::Constant {
        location: location.into(),
        value: value.into(),
        source,
    };
    match ty {
        TypeExpr::String => Ok(Value::String(value.into())),
        TypeExpr::Integer => serde_json::from_str::<i64>(value)
            .map(Value::from)
            .map_err(failure),
        TypeExpr::Float => serde_json::from_str::<f64>(value)
            .map(Value::from)
            .map_err(failure),
        TypeExpr::Boolean | TypeExpr::True => {
            let parsed =
                serde_json::from_str::<bool>(&value.to_ascii_lowercase()).map_err(failure)?;
            if *ty == TypeExpr::True && !parsed {
                return Err(invalid(location, "True constant cannot be false"));
            }
            Ok(Value::Bool(parsed))
        }
        _ => Err(invalid(
            location,
            format!("unsupported constant for {ty:?}"),
        )),
    }
}

fn range(field: &Field, location: &str) -> Result<(i64, i64), SampleError> {
    let (mut minimum, mut maximum) = (i64::MIN, i64::MAX);
    for constraint in &field.constraints {
        if let Constraint::Range { min, max } = constraint {
            minimum = minimum.max(*min);
            maximum = maximum.min(*max);
        }
    }
    if minimum > maximum {
        return Err(invalid(location, "empty numeric range"));
    }
    Ok((minimum, maximum))
}

fn length(field: &Field, location: &str, expected: LengthUnit) -> Result<(u64, u64), SampleError> {
    let (mut minimum, mut maximum) = (0, u64::MAX);
    for constraint in &field.constraints {
        if let Constraint::Length { min, max, unit } = constraint
            && (*unit == expected
                || (expected == LengthUnit::Characters && *unit == LengthUnit::Bytes))
        {
            minimum = minimum.max(*min);
            maximum = maximum.min(*max);
        }
    }
    if minimum > maximum {
        return Err(invalid(location, "empty length range"));
    }
    Ok((minimum, maximum))
}

fn string(field: &Field, location: &str) -> Result<Value, SampleError> {
    let base = if field.name.ends_with("url") {
        "https://example.org/sample"
    } else {
        "sample"
    };
    let (minimum, maximum) = length(field, location, LengthUnit::Characters)?;
    let count = u64::try_from(base.len())
        .expect("short ASCII sample string fits u64")
        .clamp(minimum, maximum);
    let count = sample_length(count, location)?;
    if count == base.len() {
        return Ok(Value::String(base.into()));
    }
    let mut value = String::new();
    value
        .try_reserve_exact(count)
        .map_err(|source| SampleError::Allocation {
            location: location.into(),
            source,
        })?;
    value.extend(std::iter::repeat_n('s', count));
    Ok(Value::String(value))
}

fn sample_length(count: u64, location: &str) -> Result<usize, SampleError> {
    usize::try_from(count).map_err(|source| SampleError::Length {
        location: location.into(),
        source,
    })
}

fn invalid(location: &str, message: impl Into<String>) -> SampleError {
    SampleError::Definition {
        location: location.into(),
        message: message.into(),
    }
}
