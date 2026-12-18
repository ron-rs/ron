use core::fmt;

use serde::{ser, Serialize};

use super::{Error, Result};

/// The private newtype token used to serialize [`Number::F32`].
///
/// The payload is the `f32` value. The RON serializer recognises the token and
/// keeps the `f32` type information, which a plain `f32` payload would lose:
/// without number suffixes, a suffix-less float literal is parsed back as an
/// `f64` and only narrowed to an `f32` if it is exactly an `f32`, and with
/// number suffixes the `f32` suffix has to be written explicitly. Other
/// serializers just see a newtype around the `f32` value.
///
/// [`Number::F32`]: crate::value::Number::F32
pub(crate) const F32_VALUE_TOKEN: &str = "$ron::private::Number::F32";

/// The private serializer for the `f32` payload of [`F32_VALUE_TOKEN`].
///
/// It only supports [`ser::Serializer::serialize_f32`]: without number suffixes
/// it writes the exact `f64` value of the `f32`, which the parser narrows back
/// to the original `f32`, and with number suffixes it writes the shortest `f32`
/// literal with an `f32` suffix, so that the type survives as well.
pub struct Serializer<'a, W: fmt::Write> {
    ser: &'a mut super::Serializer<W>,
}

impl<'a, W: fmt::Write> Serializer<'a, W> {
    pub fn new(ser: &'a mut super::Serializer<W>) -> Self {
        Self { ser }
    }
}

impl<W: fmt::Write> ser::Serializer for Serializer<'_, W> {
    type Error = Error;
    type Ok = ();
    type SerializeMap = ser::Impossible<(), Error>;
    type SerializeSeq = ser::Impossible<(), Error>;
    type SerializeStruct = ser::Impossible<(), Error>;
    type SerializeStructVariant = ser::Impossible<(), Error>;
    type SerializeTuple = ser::Impossible<(), Error>;
    type SerializeTupleStruct = ser::Impossible<(), Error>;
    type SerializeTupleVariant = ser::Impossible<(), Error>;

    fn serialize_f32(self, v: f32) -> Result<()> {
        if self.ser.number_suffixes() {
            ser::Serializer::serialize_f32(self.ser, v)
        } else {
            ser::Serializer::serialize_f64(self.ser, f64::from(v))
        }
    }

    fn serialize_bool(self, _: bool) -> Result<()> {
        Err(Error::ExpectedFloat)
    }

    fn serialize_i8(self, _: i8) -> Result<()> {
        Err(Error::ExpectedFloat)
    }

    fn serialize_i16(self, _: i16) -> Result<()> {
        Err(Error::ExpectedFloat)
    }

    fn serialize_i32(self, _: i32) -> Result<()> {
        Err(Error::ExpectedFloat)
    }

    fn serialize_i64(self, _: i64) -> Result<()> {
        Err(Error::ExpectedFloat)
    }

    #[cfg(feature = "integer128")]
    fn serialize_i128(self, _: i128) -> Result<()> {
        Err(Error::ExpectedFloat)
    }

    fn serialize_u8(self, _: u8) -> Result<()> {
        Err(Error::ExpectedFloat)
    }

    fn serialize_u16(self, _: u16) -> Result<()> {
        Err(Error::ExpectedFloat)
    }

    fn serialize_u32(self, _: u32) -> Result<()> {
        Err(Error::ExpectedFloat)
    }

    fn serialize_u64(self, _: u64) -> Result<()> {
        Err(Error::ExpectedFloat)
    }

    #[cfg(feature = "integer128")]
    fn serialize_u128(self, _: u128) -> Result<()> {
        Err(Error::ExpectedFloat)
    }

    fn serialize_f64(self, _: f64) -> Result<()> {
        Err(Error::ExpectedFloat)
    }

    fn serialize_char(self, _: char) -> Result<()> {
        Err(Error::ExpectedFloat)
    }

    fn serialize_str(self, _: &str) -> Result<()> {
        Err(Error::ExpectedFloat)
    }

    fn serialize_bytes(self, _: &[u8]) -> Result<()> {
        Err(Error::ExpectedFloat)
    }

    fn serialize_none(self) -> Result<()> {
        Err(Error::ExpectedFloat)
    }

    fn serialize_some<T: ?Sized + Serialize>(self, _: &T) -> Result<()> {
        Err(Error::ExpectedFloat)
    }

    fn serialize_unit(self) -> Result<()> {
        Err(Error::ExpectedFloat)
    }

    fn serialize_unit_struct(self, _: &'static str) -> Result<()> {
        Err(Error::ExpectedFloat)
    }

    fn serialize_unit_variant(self, _: &'static str, _: u32, _: &'static str) -> Result<()> {
        Err(Error::ExpectedFloat)
    }

    fn serialize_newtype_struct<T: ?Sized + Serialize>(self, _: &'static str, _: &T) -> Result<()> {
        Err(Error::ExpectedFloat)
    }

    fn serialize_newtype_variant<T: ?Sized + Serialize>(
        self,
        _: &'static str,
        _: u32,
        _: &'static str,
        _: &T,
    ) -> Result<()> {
        Err(Error::ExpectedFloat)
    }

    fn serialize_seq(self, _: Option<usize>) -> Result<Self::SerializeSeq> {
        Err(Error::ExpectedFloat)
    }

    fn serialize_tuple(self, _: usize) -> Result<Self::SerializeTuple> {
        Err(Error::ExpectedFloat)
    }

    fn serialize_tuple_struct(
        self,
        _: &'static str,
        _: usize,
    ) -> Result<Self::SerializeTupleStruct> {
        Err(Error::ExpectedFloat)
    }

    fn serialize_tuple_variant(
        self,
        _: &'static str,
        _: u32,
        _: &'static str,
        _: usize,
    ) -> Result<Self::SerializeTupleVariant> {
        Err(Error::ExpectedFloat)
    }

    fn serialize_map(self, _: Option<usize>) -> Result<Self::SerializeMap> {
        Err(Error::ExpectedFloat)
    }

    fn serialize_struct(self, _: &'static str, _: usize) -> Result<Self::SerializeStruct> {
        Err(Error::ExpectedFloat)
    }

    fn serialize_struct_variant(
        self,
        _: &'static str,
        _: u32,
        _: &'static str,
        _: usize,
    ) -> Result<Self::SerializeStructVariant> {
        Err(Error::ExpectedFloat)
    }
}

#[cfg(test)]
mod tests {
    use serde::{Serialize, Serializer};

    #[test]
    fn test_non_f32_value() {
        struct Inner;

        impl Serialize for Inner {
            fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
                serializer.serialize_f64(0.1)
            }
        }

        #[derive(Debug)]
        struct Newtype;

        impl Serialize for Newtype {
            fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
                serializer.serialize_newtype_struct(super::F32_VALUE_TOKEN, &Inner)
            }
        }

        assert_eq!(
            crate::to_string(&Newtype).unwrap_err(),
            crate::Error::ExpectedFloat
        );
    }
}
