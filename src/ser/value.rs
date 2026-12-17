use serde::ser::{Serialize, Serializer};

use crate::value::{Number, Value};

/// The private newtype token used to serialize an `f32` [`Number`].
///
/// The payload is the exact `f64` value of the `f32`. The RON serializer
/// recognises the token and keeps the `f32` type information, which a plain
/// `f64` payload would lose when number suffixes are enabled. Other
/// serializers just see a newtype around the `f64` value.
pub(crate) const F32_VALUE_TOKEN: &str = "$ron::private::F32Value";

impl Serialize for Value {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        match *self {
            Value::Bool(b) => serializer.serialize_bool(b),
            Value::Char(c) => serializer.serialize_char(c),
            Value::Map(ref m) => Serialize::serialize(m, serializer),
            // Serialize an f32 as the exact f64 value it represents,
            // wrapped in the private `F32_VALUE_TOKEN` newtype. The RON
            // parser reads a suffix-less float literal as f64 and only narrows
            // it back to f32 if that f64 is exactly an f32. f32's shortest
            // decimal (e.g. `0.1`) is also a valid f64 literal but not the same
            // number, so it would lose the f32 value on a round-trip through
            // `Value`. The exact f64 decimal, however, always narrows back to
            // the original f32.
            //
            // The RON serializer uses the token to write an `f32` suffix when
            // number suffixes are enabled, so that the f32 does not come back
            // as an f64 from the explicit suffix.
            Value::Number(Number::F32(v)) => {
                serializer.serialize_newtype_struct(F32_VALUE_TOKEN, &f64::from(v.get()))
            }
            Value::Number(ref number) => Serialize::serialize(number, serializer),
            Value::Option(Some(ref o)) => serializer.serialize_some(o.as_ref()),
            Value::Option(None) => serializer.serialize_none(),
            Value::String(ref s) => serializer.serialize_str(s),
            Value::Bytes(ref b) => serializer.serialize_bytes(b),
            Value::Seq(ref s) => Serialize::serialize(s, serializer),
            Value::Unit => serializer.serialize_unit(),
        }
    }
}
