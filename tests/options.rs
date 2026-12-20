use ron::{
    extensions::Extensions,
    options::{DefaultNumericType, FloatType, IntegerType},
    ser::PrettyConfig,
    value::Number,
    Options, Value,
};
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
struct Newtype(f64);

#[derive(Serialize, Deserialize)]
struct Struct(Option<u32>, Newtype);

#[test]
fn default_options() {
    let ron = Options::default();

    let de: Struct = ron.from_str("(Some(42),(4.2))").unwrap();
    let ser = ron.to_string(&de).unwrap();

    assert_eq!(ser, "(Some(42),(4.2))");
}

#[test]
fn without_any_options() {
    let mut ron = Options::default().with_default_extension(Extensions::all());
    for extension in Extensions::all().iter() {
        ron = ron.without_default_extension(extension);
    }

    let de: Struct = ron.from_str("(Some(42),(4.2))").unwrap();
    let ser = ron.to_string(&de).unwrap();

    assert_eq!(ser, "(Some(42),(4.2))");
}

#[test]
fn single_default_extension() {
    let ron = Options::default().with_default_extension(Extensions::IMPLICIT_SOME);

    let de: Struct = ron.from_str("(42,(4.2))").unwrap();
    let ser = ron.to_string(&de).unwrap();

    assert_eq!(ser, "(42,(4.2))");

    let de: Struct = ron.from_str("#![enable(implicit_some)](42,(4.2))").unwrap();
    let ser = ron.to_string(&de).unwrap();

    assert_eq!(ser, "(42,(4.2))");

    let de: Struct = ron
        .from_str("#![enable(implicit_some)]#![enable(unwrap_newtypes)](42,4.2)")
        .unwrap();
    let ser = ron.to_string(&de).unwrap();

    assert_eq!(ser, "(42,(4.2))");

    let de: Struct = ron
        .from_str("#![enable(implicit_some)]#![enable(unwrap_newtypes)](42,4.2)")
        .unwrap();
    let ser = ron
        .to_string_pretty(
            &de,
            PrettyConfig::default()
                .new_line("\n")
                .extensions(Extensions::UNWRAP_NEWTYPES),
        )
        .unwrap();

    assert_eq!(ser, "#![enable(unwrap_newtypes)]\n(42, 4.2)");
}

#[test]
fn default_numeric_type_smallest() {
    let ron = Options::default();

    assert_eq!(
        ron.from_str::<Value>("42").unwrap(),
        Value::Number(Number::U8(42))
    );
    assert_eq!(
        ron.from_str::<Value>("1.5").unwrap(),
        Value::Number(Number::F32(1.5f32.into()))
    );

    let ron = Options::default().with_default_numeric_type(DefaultNumericType::Smallest);

    assert_eq!(
        ron.from_str::<Value>("42").unwrap(),
        Value::Number(Number::U8(42))
    );
    assert_eq!(
        ron.from_str::<Value>("1.5").unwrap(),
        Value::Number(Number::F32(1.5f32.into()))
    );
}

#[test]
fn default_numeric_type_minimum() {
    let ron = Options::default().with_default_numeric_type(DefaultNumericType::Minimum {
        integer: IntegerType::U32,
        float: FloatType::F64,
    });

    assert_eq!(
        ron.from_str::<Value>("42").unwrap(),
        Value::Number(Number::U32(42))
    );
    // A negative value cannot be unsigned, so the smallest signed type is used
    assert_eq!(
        ron.from_str::<Value>("-42").unwrap(),
        Value::Number(Number::I8(-42))
    );
    // A value that does not fit falls back to the smallest type that does
    assert_eq!(
        ron.from_str::<Value>("4294967296").unwrap(),
        Value::Number(Number::U64(4294967296))
    );
    assert_eq!(
        ron.from_str::<Value>("1.5").unwrap(),
        Value::Number(Number::F64(1.5.into()))
    );

    // Explicit type suffixes are always respected
    assert_eq!(
        ron.from_str::<Value>("42u8").unwrap(),
        Value::Number(Number::U8(42))
    );
    assert_eq!(
        ron.from_str::<Value>("1.5f32").unwrap(),
        Value::Number(Number::F32(1.5f32.into()))
    );

    // The special float values follow the default float type too
    assert_eq!(
        ron.from_str::<Value>("inf").unwrap(),
        Value::Number(Number::F64(f64::INFINITY.into()))
    );
    assert_eq!(
        ron.from_str::<Value>("inff32").unwrap(),
        Value::Number(Number::F32(f32::INFINITY.into()))
    );
    assert!(matches!(
        ron.from_str::<Value>("NaN").unwrap(),
        Value::Number(Number::F64(_))
    ));
}

#[test]
fn default_numeric_type_minimum_signed_and_f32() {
    let ron = Options::default().with_default_numeric_type(DefaultNumericType::Minimum {
        integer: IntegerType::I16,
        float: FloatType::F32,
    });

    assert_eq!(
        ron.from_str::<Value>("42").unwrap(),
        Value::Number(Number::I16(42))
    );
    assert_eq!(
        ron.from_str::<Value>("-42").unwrap(),
        Value::Number(Number::I16(-42))
    );
    // A value that does not fit the minimum falls back to the smallest type that does
    assert_eq!(
        ron.from_str::<Value>("40000").unwrap(),
        Value::Number(Number::U16(40000))
    );
    assert_eq!(
        ron.from_str::<Value>("1.5").unwrap(),
        Value::Number(Number::F32(1.5f32.into()))
    );
    // A value that is not exactly representable as an f32 stays an f64
    assert_eq!(
        ron.from_str::<Value>("1.234567890123").unwrap(),
        Value::Number(Number::F64(1.234567890123.into()))
    );
}

#[test]
fn default_numeric_type_does_not_override_the_target_type() {
    let ron = Options::default().with_default_numeric_type(DefaultNumericType::Minimum {
        integer: IntegerType::U32,
        float: FloatType::F64,
    });

    assert_eq!(ron.from_str::<u8>("42").unwrap(), 42u8);
    assert_eq!(ron.from_str::<i32>("-42").unwrap(), -42i32);
    assert_eq!(ron.from_str::<f32>("1.5").unwrap(), 1.5f32);
    assert_eq!(ron.from_str::<f64>("1.5").unwrap(), 1.5f64);
}

#[test]
fn default_numeric_type_roundtrips_through_serde() {
    let ron = Options::default().with_default_numeric_type(DefaultNumericType::Minimum {
        integer: IntegerType::U32,
        float: FloatType::F64,
    });

    let ser = Options::default().to_string(&ron).unwrap();
    let de: Options = Options::default().from_str(&ser).unwrap();

    assert_eq!(de.default_numeric_type, ron.default_numeric_type);
}

#[cfg(feature = "std")]
#[test]
fn reader_io_error() {
    struct Reader<'a> {
        buf: &'a [u8],
    }

    impl<'a> std::io::Read for Reader<'a> {
        fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
            let written = self.buf.read(buf)?;
            if written == 0 {
                Err(std::io::Error::new(std::io::ErrorKind::BrokenPipe, "oh no"))
            } else {
                Ok(written)
            }
        }
    }

    assert_eq!(
        ron::de::from_reader::<Reader, ()>(Reader { buf: b"" }).unwrap_err(),
        ron::error::SpannedError {
            code: ron::Error::Io(String::from("oh no")),
            span: ron::error::Span {
                start: ron::error::Position { line: 1, col: 1 },
                end: ron::error::Position { line: 1, col: 1 },
            }
        }
    );
    assert_eq!(
        ron::de::from_reader::<Reader, ()>(Reader { buf: b"hello" }).unwrap_err(),
        ron::error::SpannedError {
            code: ron::Error::Io(String::from("oh no")),
            span: ron::error::Span {
                start: ron::error::Position { line: 1, col: 1 },
                end: ron::error::Position { line: 1, col: 6 },
            }
        }
    );
    assert_eq!(
        ron::de::from_reader::<Reader, ()>(Reader {
            buf: b"hello\nmy \xff"
        })
        .unwrap_err(),
        ron::error::SpannedError {
            code: ron::Error::Io(String::from("oh no")),
            span: ron::error::Span {
                start: ron::error::Position { line: 1, col: 1 },
                end: ron::error::Position { line: 2, col: 4 },
            }
        }
    );
}
