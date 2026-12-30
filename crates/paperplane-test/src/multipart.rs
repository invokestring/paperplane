use serde::Deserializer;
use serde::de::value::{BorrowedStrDeserializer, MapDeserializer};
use serde::de::{DeserializeOwned, Visitor};
use serde_json::Value;

pub(crate) fn decode<T: DeserializeOwned>(
    fields: &[(String, String)],
) -> Result<T, serde_json::Error> {
    let fields = fields.iter().map(|(name, value)| {
        (
            BorrowedStrDeserializer::<serde_json::Error>::new(name),
            Field(value),
        )
    });
    T::deserialize(MapDeserializer::new(fields))
}

struct Field<'de>(&'de str);

impl<'de> serde::de::IntoDeserializer<'de, serde_json::Error> for Field<'de> {
    type Deserializer = Self;

    fn into_deserializer(self) -> Self::Deserializer {
        self
    }
}

impl<'de> Deserializer<'de> for Field<'de> {
    type Error = serde_json::Error;

    fn deserialize_any<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, Self::Error> {
        match serde_json::from_str::<Value>(self.0) {
            Ok(value) => value.deserialize_any(visitor),
            Err(_) => visitor.visit_borrowed_str(self.0),
        }
    }

    fn deserialize_str<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, Self::Error> {
        visitor.visit_borrowed_str(self.0)
    }

    fn deserialize_string<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, Self::Error> {
        self.deserialize_str(visitor)
    }

    fn deserialize_option<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, Self::Error> {
        visitor.visit_some(self)
    }

    fn deserialize_newtype_struct<V: Visitor<'de>>(
        self,
        _name: &'static str,
        visitor: V,
    ) -> Result<V::Value, Self::Error> {
        visitor.visit_newtype_struct(self)
    }

    fn deserialize_enum<V: Visitor<'de>>(
        self,
        name: &'static str,
        variants: &'static [&'static str],
        visitor: V,
    ) -> Result<V::Value, Self::Error> {
        if !variants.contains(&self.0)
            && let Ok(Value::Object(object)) = serde_json::from_str(self.0)
        {
            return Value::Object(object).deserialize_enum(name, variants, visitor);
        }
        visitor.visit_enum(BorrowedStrDeserializer::<serde_json::Error>::new(self.0))
    }

    serde::forward_to_deserialize_any! {
        bool i8 i16 i32 i64 i128 u8 u16 u32 u64 u128 f32 f64 char bytes byte_buf
        unit unit_struct seq tuple tuple_struct map struct identifier ignored_any
    }
}

#[cfg(test)]
mod tests {
    use serde::Deserialize;

    use super::decode;

    #[derive(Debug, Deserialize, PartialEq)]
    enum Choice {
        #[serde(rename = "true")]
        Literal,
        Data {
            count: i64,
        },
    }

    #[derive(Debug, Deserialize, PartialEq)]
    struct EnumForm {
        choice: Choice,
    }

    #[test]
    fn enum_fields_accept_literal_variants_and_structured_payloads() {
        for (raw, expected) in [
            ("true", Choice::Literal),
            (r#"{"Data":{"count":7}}"#, Choice::Data { count: 7 }),
        ] {
            let form: EnumForm = decode(&[("choice".into(), raw.into())]).unwrap();
            assert_eq!(form.choice, expected);
        }
        assert!(decode::<EnumForm>(&[("choice".into(), "future".into())]).is_err());
    }

    #[derive(Debug, Deserialize, PartialEq)]
    #[serde(transparent)]
    struct Identifier(i64);

    #[derive(Debug, Deserialize, PartialEq)]
    struct Form {
        id: Identifier,
        text: Option<String>,
        values: Vec<i64>,
        enabled: bool,
    }

    #[test]
    fn newtypes_arrays_flags_and_present_null_strings_keep_their_declared_types() {
        let fields = [
            ("id", "42"),
            ("text", "null"),
            ("values", "[1,2]"),
            ("enabled", "false"),
        ]
        .map(|(name, value)| (name.into(), value.into()));
        let form: Form = decode(&fields).unwrap();
        assert_eq!(
            form,
            Form {
                id: Identifier(42),
                text: Some("null".into()),
                values: vec![1, 2],
                enabled: false
            }
        );
        let invalid = [
            ("id", "not an integer"),
            ("values", "[]"),
            ("enabled", "true"),
        ]
        .map(|(name, value)| (name.into(), value.into()));
        assert!(decode::<Form>(&invalid).is_err());
    }
}
