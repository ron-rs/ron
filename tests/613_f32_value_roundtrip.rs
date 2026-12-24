use ron::value::{Number, Value};

fn roundtrip(v: Value) -> Value {
    let ron = ron::to_string(&v).unwrap();
    ron::from_str(&ron).unwrap()
}

const F32_VALUES: &[f32] = &[
    0.1,
    -0.1,
    1.1,
    -0.0,
    924_444_480.0, // shortest decimal is 924444500.0
    f32::MAX,
    f32::MIN_POSITIVE / 3.0, // subnormal
    f32::INFINITY,
    f32::NEG_INFINITY,
];

#[test]
fn f32_value_roundtrip() {
    // The shortest decimal of an f32 is not always the same number when it is
    // read back as an f64, e.g. `0.1f32` prints as `0.1`, which is `0.1f64`
    // and does not narrow back to the original f32.
    for &f in F32_VALUES {
        let v = Value::Number(Number::F32(f.into()));
        assert_eq!(roundtrip(v.clone()), v, "f32 {f:?} did not round-trip");
    }
}

#[test]
fn f32_value_roundtrip_with_number_suffixes() {
    // With number suffixes, an f32 must not be written with an `f64` suffix:
    // the suffix has to stay `f32` so that the explicit type is not lost.
    let config = ron::ser::PrettyConfig::default().number_suffixes(true);

    for &f in F32_VALUES {
        let v = Value::Number(Number::F32(f.into()));
        let ron = ron::ser::to_string_pretty(&v, config.clone()).unwrap();
        assert!(ron.ends_with("f32"), "expected an f32 suffix in {ron}");
        assert_eq!(
            ron::from_str::<Value>(&ron).unwrap(),
            v,
            "f32 {f:?} did not round-trip with number suffixes as {ron}"
        );
    }

    // The f32 is written at its shortest precision, not as the exact f64
    let v = Value::Number(Number::F32(0.1_f32.into()));
    assert_eq!(ron::ser::to_string_pretty(&v, config).unwrap(), "0.1f32");
}

#[test]
fn f32_value_does_not_drift() {
    // https://github.com/ron-rs/ron/issues/613
    let v: Value = ron::from_str("924444480.0").unwrap();
    assert_eq!(v, Value::Number(Number::F32(924_444_480.0f32.into())));

    let ron = ron::to_string(&v).unwrap();
    let back: Value = ron::from_str(&ron).unwrap();
    assert_eq!(v, back, "value drifted to {back:?}");
}

#[test]
fn f32_value_through_serde_json() {
    // Non-RON serialisers see the private token as a plain newtype around the
    // f32, so they write an ordinary number and never hit the RON-only path.
    let v = Value::Number(Number::F32(0.1_f32.into()));

    let json = serde_json::to_string(&v).unwrap();
    assert_eq!(json, "0.1");

    // JSON has no f32 type: the value comes back as the f64 nearest to the
    // f32's shortest decimal, but it deserialises into a Value without error.
    assert_eq!(
        serde_json::from_str::<Value>(&json).unwrap(),
        Value::Number(Number::F64(0.1_f64.into()))
    );
}

/// A minimal serde data format that cares about newtype structs, unlike
/// `serde_json` which treats them transparently: a `serialize_newtype_struct`
/// is kept as a token, and on deserialisation it is handed to the visitor via
/// `visit_newtype_struct`. It only supports the newtype and float cases needed
/// to round-trip a `Value`'s `f32` token.
mod newtype_format {
    use std::fmt;

    use serde::{
        de::{self, Visitor},
        ser::{self, Impossible, Serialize},
        Deserializer,
    };

    /// One token of the serialised form.
    #[derive(Debug, PartialEq)]
    pub enum Token {
        Newtype(&'static str),
        F32(f32),
        F64(f64),
    }

    #[derive(Debug)]
    pub struct Error(&'static str);

    impl fmt::Display for Error {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            f.write_str(self.0)
        }
    }

    impl std::error::Error for Error {}

    impl ser::Error for Error {
        fn custom<T: fmt::Display>(_: T) -> Self {
            Error("unsupported method")
        }
    }

    impl de::Error for Error {
        fn custom<T: fmt::Display>(_: T) -> Self {
            Error("unsupported method")
        }
    }

    pub struct TokenSerializer {
        tokens: Vec<Token>,
    }

    macro_rules! unsupported_serialize {
        ($($method:ident($($arg:ident: $ty:ty),*);)*) => {
            $(
                fn $method(self $(, $arg: $ty)*) -> Result<Self::Ok, Self::Error> {
                    $(let _ = $arg;)*
                    Err(ser::Error::custom(stringify!($method)))
                }
            )*
        };
    }

    impl ser::Serializer for &mut TokenSerializer {
        type Ok = ();
        type Error = Error;
        type SerializeSeq = Impossible<(), Error>;
        type SerializeTuple = Impossible<(), Error>;
        type SerializeTupleStruct = Impossible<(), Error>;
        type SerializeTupleVariant = Impossible<(), Error>;
        type SerializeMap = Impossible<(), Error>;
        type SerializeStruct = Impossible<(), Error>;
        type SerializeStructVariant = Impossible<(), Error>;

        fn serialize_newtype_struct<T>(self, name: &'static str, value: &T) -> Result<(), Error>
        where
            T: ?Sized + Serialize,
        {
            self.tokens.push(Token::Newtype(name));
            value.serialize(self)
        }

        fn serialize_f32(self, v: f32) -> Result<(), Error> {
            self.tokens.push(Token::F32(v));
            Ok(())
        }

        fn serialize_f64(self, v: f64) -> Result<(), Error> {
            self.tokens.push(Token::F64(v));
            Ok(())
        }

        unsupported_serialize! {
            serialize_bool(v: bool);
            serialize_i8(v: i8);
            serialize_i16(v: i16);
            serialize_i32(v: i32);
            serialize_i64(v: i64);
            serialize_i128(v: i128);
            serialize_u8(v: u8);
            serialize_u16(v: u16);
            serialize_u32(v: u32);
            serialize_u64(v: u64);
            serialize_u128(v: u128);
            serialize_char(v: char);
            serialize_str(v: &str);
            serialize_bytes(v: &[u8]);
            serialize_unit();
            serialize_unit_struct(name: &'static str);
            serialize_unit_variant(name: &'static str, index: u32, variant: &'static str);
        }

        fn serialize_none(self) -> Result<(), Error> {
            Err(ser::Error::custom("none"))
        }

        fn serialize_some<T>(self, _: &T) -> Result<(), Error>
        where
            T: ?Sized + Serialize,
        {
            Err(ser::Error::custom("some"))
        }

        fn serialize_newtype_variant<T>(
            self,
            _: &'static str,
            _: u32,
            _: &'static str,
            _: &T,
        ) -> Result<(), Error>
        where
            T: ?Sized + Serialize,
        {
            Err(ser::Error::custom("newtype variant"))
        }

        fn serialize_seq(self, _: Option<usize>) -> Result<Self::SerializeSeq, Error> {
            Err(ser::Error::custom("seq"))
        }

        fn serialize_tuple(self, _: usize) -> Result<Self::SerializeTuple, Error> {
            Err(ser::Error::custom("tuple"))
        }

        fn serialize_tuple_struct(
            self,
            _: &'static str,
            _: usize,
        ) -> Result<Self::SerializeTupleStruct, Error> {
            Err(ser::Error::custom("tuple struct"))
        }

        fn serialize_tuple_variant(
            self,
            _: &'static str,
            _: u32,
            _: &'static str,
            _: usize,
        ) -> Result<Self::SerializeTupleVariant, Error> {
            Err(ser::Error::custom("tuple variant"))
        }

        fn serialize_map(self, _: Option<usize>) -> Result<Self::SerializeMap, Error> {
            Err(ser::Error::custom("map"))
        }

        fn serialize_struct(
            self,
            _: &'static str,
            _: usize,
        ) -> Result<Self::SerializeStruct, Error> {
            Err(ser::Error::custom("struct"))
        }

        fn serialize_struct_variant(
            self,
            _: &'static str,
            _: u32,
            _: &'static str,
            _: usize,
        ) -> Result<Self::SerializeStructVariant, Error> {
            Err(ser::Error::custom("struct variant"))
        }
    }

    pub struct TokenDeserializer {
        tokens: std::vec::IntoIter<Token>,
    }

    impl TokenDeserializer {
        pub fn new(tokens: Vec<Token>) -> Self {
            Self {
                tokens: tokens.into_iter(),
            }
        }
    }

    impl<'de> Deserializer<'de> for TokenDeserializer {
        type Error = Error;

        fn deserialize_any<V: Visitor<'de>>(mut self, visitor: V) -> Result<V::Value, Error> {
            match self.tokens.next() {
                // Hand the newtype to the visitor instead of silently
                // unwrapping it, like a format that cares about newtypes.
                Some(Token::Newtype(_)) => visitor.visit_newtype_struct(self),
                Some(Token::F32(v)) => visitor.visit_f32(v),
                Some(Token::F64(v)) => visitor.visit_f64(v),
                None => Err(de::Error::custom("unexpected end of tokens")),
            }
        }

        serde::forward_to_deserialize_any! {
            bool i8 i16 i32 i64 i128 u8 u16 u32 u64 u128 f32 f64 char str string
            bytes byte_buf option unit unit_struct newtype_struct seq tuple
            tuple_struct map struct enum identifier ignored_any
        }
    }

    pub fn to_tokens<T>(value: &T) -> Vec<Token>
    where
        T: ?Sized + Serialize,
    {
        let mut serializer = TokenSerializer { tokens: Vec::new() };
        value.serialize(&mut serializer).unwrap();
        serializer.tokens
    }

    pub fn from_tokens<T>(tokens: Vec<Token>) -> T
    where
        T: de::DeserializeOwned,
    {
        T::deserialize(TokenDeserializer::new(tokens)).unwrap()
    }
}

#[test]
fn f32_value_serializes_as_a_newtype_token() {
    // A serialiser that cares about newtypes sees the private token as a
    // newtype around the f32 (and not around an f64), so the payload keeps its
    // f32 type on the way out.
    let v = Value::Number(Number::F32(0.1_f32.into()));

    assert_eq!(
        newtype_format::to_tokens(&v),
        vec![
            newtype_format::Token::Newtype("$ron::private::Number::F32"),
            newtype_format::Token::F32(0.1),
        ]
    );
}

#[test]
fn f32_value_from_a_newtype_token() {
    // When a deserialiser that cares about newtypes hands the token back to
    // `Value`, it is unwrapped and the f32 payload is read as Number::F32.
    let v: Value = newtype_format::from_tokens(vec![
        newtype_format::Token::Newtype("$ron::private::Number::F32"),
        newtype_format::Token::F32(0.1),
    ]);

    assert_eq!(v, Value::Number(Number::F32(0.1_f32.into())));
}

#[test]
fn f32_value_roundtrip_through_newtype_format() {
    for &f in F32_VALUES {
        let v = Value::Number(Number::F32(f.into()));
        let tokens = newtype_format::to_tokens(&v);
        assert_eq!(
            newtype_format::from_tokens::<Value>(tokens),
            v,
            "f32 {f:?} did not round-trip through a newtype-preserving format"
        );
    }
}

#[test]
fn f64_value_roundtrip() {
    for f in [0.1_f64, -4.19, core::f64::consts::PI, 1e300, f64::MAX] {
        let v = Value::Number(Number::F64(f.into()));
        assert_eq!(roundtrip(v.clone()), v, "f64 {f:?} did not round-trip");
    }
}

#[test]
fn f64_value_roundtrip_with_number_suffixes() {
    let config = ron::ser::PrettyConfig::default().number_suffixes(true);

    for f in [0.1_f64, -4.19, core::f64::consts::PI, 1e300, f64::MAX] {
        let v = Value::Number(Number::F64(f.into()));
        let ron = ron::ser::to_string_pretty(&v, config.clone()).unwrap();
        assert!(ron.ends_with("f64"), "expected an f64 suffix in {ron}");
        assert_eq!(ron::from_str::<Value>(&ron).unwrap(), v);
    }
}

#[test]
fn f32_number_roundtrip() {
    // A `Number::F32` serialised directly (not wrapped in a `Value`) must
    // preserve the f32 in the same way: reading the output back as a `Value`
    // must not flip it to an f64 or drift the numeric value.
    for &f in F32_VALUES {
        let n = Number::F32(f.into());
        let ron = ron::to_string(&n).unwrap();
        assert_eq!(
            ron::from_str::<Value>(&ron).unwrap(),
            Value::Number(n),
            "f32 {f:?} did not round-trip as {ron}"
        );

        // The same holds nested, e.g. in a sequence or as a map key.
        let ron = ron::to_string(&vec![n]).unwrap();
        assert_eq!(
            ron::from_str::<Value>(&ron).unwrap(),
            Value::Seq(vec![Value::Number(n)]),
            "f32 {f:?} did not round-trip in a sequence as {ron}"
        );
    }
}

#[test]
fn f32_number_roundtrip_with_number_suffixes() {
    let config = ron::ser::PrettyConfig::default().number_suffixes(true);

    for &f in F32_VALUES {
        let n = Number::F32(f.into());
        let ron = ron::ser::to_string_pretty(&n, config.clone()).unwrap();
        assert!(ron.ends_with("f32"), "expected an f32 suffix in {ron}");
        assert_eq!(
            ron::from_str::<Value>(&ron).unwrap(),
            Value::Number(n),
            "f32 {f:?} did not round-trip with number suffixes as {ron}"
        );
    }
}

#[test]
fn f32_number_compact_range_roundtrip() {
    let compact = ron::ser::PrettyConfig::new().compact_ranges(true);

    // Bounds that are `Number::F32` or `Value`s holding one keep their f32
    // type in compact range syntax.
    let range = Number::F32(0.1_f32.into())..Number::F32(0.2_f32.into());
    let ron = ron::ser::to_string_pretty(&range, compact.clone()).unwrap();
    assert_eq!(
        ron::from_str::<std::ops::Range<Value>>(&ron).unwrap(),
        Value::Number(range.start)..Value::Number(range.end),
        "compact Number range did not round-trip as {ron}"
    );

    let range = Value::from(0.1_f32)..Value::from(0.2_f32);
    let ron = ron::ser::to_string_pretty(&range, compact.clone()).unwrap();
    assert_eq!(
        ron::from_str::<std::ops::Range<Value>>(&ron).unwrap(),
        range,
        "compact Value range did not round-trip as {ron}"
    );

    // Plain typed f32 bounds keep their shortest decimal form.
    let ron = ron::ser::to_string_pretty(&(0.1_f32..0.2_f32), compact.clone()).unwrap();
    assert_eq!(ron, "0.1..0.2");

    // The same distinction holds when a non-numeric bound makes the range
    // fall back to struct form and the buffered first bound is replayed.
    enum Bound {
        Plain(f32),
        Number(Number),
        Text(&'static str),
    }
    impl serde::Serialize for Bound {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
            match self {
                Bound::Plain(v) => serializer.serialize_f32(*v),
                Bound::Number(n) => serde::Serialize::serialize(n, serializer),
                Bound::Text(v) => serializer.serialize_str(v),
            }
        }
    }

    let ron = ron::ser::to_string_pretty(
        &(Bound::Number(Number::F32(0.1_f32.into()))..Bound::Text("z")),
        compact.clone(),
    )
    .unwrap();
    assert_eq!(
        ron::from_str::<std::ops::Range<Value>>(&ron).unwrap(),
        Value::Number(Number::F32(0.1_f32.into()))..Value::from("z"),
        "fallback Number range did not round-trip as {ron}"
    );

    let ron =
        ron::ser::to_string_pretty(&(Bound::Plain(0.1_f32)..Bound::Text("z")), compact).unwrap();
    assert!(
        ron.contains("start: 0.1"),
        "plain f32 bound changed form in fallback: {ron}"
    );
}
