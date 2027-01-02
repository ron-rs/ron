use std::collections::BTreeMap;

use ron::{
    error::{Position, Span, SpannedError},
    extensions::Extensions,
    ser::PrettyConfig,
    value::RawValue,
    Error, Options, Value,
};
use serde::{de::DeserializeOwned, Deserialize, Serialize};

#[derive(Debug, PartialEq, Serialize, Deserialize)]
struct Person {
    age: u8,
}

#[derive(Debug, PartialEq, Serialize, Deserialize)]
struct Empty {}

#[derive(Debug, PartialEq, Serialize, Deserialize)]
struct Pair(Person, u8);

#[derive(Debug, PartialEq, Serialize, Deserialize)]
struct Wrapper(Person);

#[derive(Debug, PartialEq, Serialize, Deserialize)]
struct Raw {
    r#type: u8,
}

#[derive(Debug, PartialEq, Serialize, Deserialize)]
enum Enum {
    Unit,
    Struct { a: u8, person: Option<Person> },
    Newtype(Person),
    Nested(Wrapper),
    Optional(Option<Person>),
    Tuple(Person, u8),
    Map(BTreeMap<String, u8>),
}

#[derive(Debug, PartialEq, Serialize, Deserialize)]
struct Everything {
    people: Vec<Person>,
    by_name: BTreeMap<String, Person>,
    pair: Pair,
    wrapper: Wrapper,
    enums: Vec<Enum>,
    text: String,
    letter: char,
    float: f64,
    tuple: (Person, bool),
    unit: (),
}

fn everything() -> Everything {
    Everything {
        people: vec![Person { age: 1 }, Person { age: 2 }],
        by_name: BTreeMap::from([(String::from("a } b"), Person { age: 3 })]),
        pair: Pair(Person { age: 4 }, 5),
        wrapper: Wrapper(Person { age: 6 }),
        enums: vec![
            Enum::Unit,
            Enum::Struct {
                a: 7,
                person: Some(Person { age: 8 }),
            },
            Enum::Struct { a: 9, person: None },
            Enum::Newtype(Person { age: 10 }),
            Enum::Nested(Wrapper(Person { age: 11 })),
            Enum::Optional(Some(Person { age: 12 })),
            Enum::Optional(None),
            Enum::Tuple(Person { age: 13 }, 14),
            Enum::Map(BTreeMap::from([(String::from("k"), 15)])),
        ],
        text: String::from("\"quoted\"\n\u{200b}"),
        letter: '\'',
        float: -1.5e300,
        tuple: (Person { age: 16 }, true),
        unit: (),
    }
}

#[test]
fn deserialize_debug_output() {
    let value = everything();

    assert_eq!(ron::from_str(&format!("{:?}", value)), Ok(everything()));
    assert_eq!(ron::from_str(&format!("{:#?}", value)), Ok(everything()));
}

#[test]
fn deserialize_braced() {
    for ron in [
        "Person { age: 42 }",
        "Person{age:42}",
        "Person /* a */ { /* b */ age: 42, /* c */ } // d",
    ] {
        assert_eq!(ron::from_str(ron), Ok(Person { age: 42 }));
    }

    assert_eq!(ron::from_str("Empty {}"), Ok(Empty {}));
    assert_eq!(ron::from_str("Empty { }"), Ok(Empty {}));
    assert_eq!(ron::from_str("r#Raw { r#type: 1 }"), Ok(Raw { r#type: 1 }));

    let explicit = Options::default().with_default_extension(Extensions::EXPLICIT_STRUCT_NAMES);
    assert_eq!(
        explicit.from_str("Person { age: 42 }"),
        Ok(Person { age: 42 })
    );
}

#[test]
fn deserialize_braced_untyped() {
    for (braced, parenthesised) in [
        ("Person { age: 42 }", "Person(age: 42)"),
        ("Some(Person { age: 42 })", "Some(Person(age: 42))"),
        ("[A { a: B { b: 1 } }, 2]", "[A(a: B(b: 1)), 2]"),
        ("(A { a: 1 }, 2)", "(A(a: 1), 2)"),
    ] {
        assert_eq!(
            ron::from_str::<Value>(braced).unwrap(),
            ron::from_str::<Value>(parenthesised).unwrap(),
        );
    }

    assert_eq!(
        ron::from_str("Empty {}"),
        Ok(Value::Map(ron::Map::new())),
        "braces always mean a struct with named fields",
    );
}

#[test]
fn deserialize_braced_inside_newtype_variant() {
    let unwrap = Options::default().with_default_extension(Extensions::UNWRAP_VARIANT_NEWTYPES);

    for ron in [
        "Newtype(age: 42)",
        "Newtype(Person { age: 42 })",
        "Newtype(Person /* { */ { age: 42 },)",
    ] {
        assert_eq!(
            unwrap.from_str(ron),
            Ok(Enum::Newtype(Person { age: 42 })),
            "{}",
            ron
        );
    }

    assert_eq!(
        unwrap.from_str("Nested(Person { age: 42 })"),
        Ok(Enum::Nested(Wrapper(Person { age: 42 })))
    );
    assert_eq!(
        unwrap.from_str("Some(Person { age: 42 })"),
        Ok(Some(Person { age: 42 }))
    );

    // the braced struct may also only be the first element of a tuple
    assert_eq!(
        unwrap.from_str("Some(Person { age: 42 }, 1)"),
        Ok(Some(Pair(Person { age: 42 }, 1)))
    );
    for (unwrapped, wrapped) in [
        ("Some(Person { age: 42 })", "Some(Person(age: 42))"),
        ("Some(Person { age: 42 }, 1)", "Some((Person(age: 42), 1))"),
        ("Some(Empty {})", "Some({})"),
    ] {
        assert_eq!(
            unwrap.from_str::<Value>(unwrapped).unwrap(),
            ron::from_str::<Value>(wrapped).unwrap(),
            "{}",
            unwrapped
        );
    }
}

#[test]
fn deserialize_braced_inside_serde_content() {
    #[derive(Debug, PartialEq, Deserialize)]
    #[serde(untagged)]
    enum Untagged {
        Enum(Enum),
    }

    #[derive(Debug, PartialEq, Deserialize)]
    #[serde(tag = "tag")]
    enum Internal {
        A { a: u8 },
    }

    assert_eq!(
        ron::from_str("Struct { a: 1, person: None }"),
        Ok(Untagged::Enum(Enum::Struct { a: 1, person: None }))
    );
    assert_eq!(
        ron::from_str("Internal { tag: \"A\", a: 1 }"),
        Ok(Internal::A { a: 1 })
    );
}

fn check_error<T: std::fmt::Debug + PartialEq + DeserializeOwned>(
    ron: &str,
    code: Error,
    start: usize,
    end: usize,
) {
    let position = |col| Position { line: 1, col };

    assert_eq!(
        ron::from_str::<T>(ron),
        Err(SpannedError {
            code,
            span: Span {
                start: position(start),
                end: position(end),
            },
        }),
        "{}",
        ron
    );
}

#[test]
fn braced_errors() {
    // without the name it would be a map
    check_error::<Person>(
        "{ age: 42 }",
        Error::ExpectedNamedStructLike("Person"),
        1,
        1,
    );
    check_error::<Person>(
        "Human { age: 42 }",
        Error::ExpectedDifferentStructName {
            expected: "Person",
            found: String::from("Human"),
        },
        1,
        6,
    );
    check_error::<Person>("Person { age: 42 )", Error::ExpectedComma, 18, 18);
    check_error::<Person>("Person(age: 42 }", Error::ExpectedComma, 16, 16);
    check_error::<Person>(
        "Person {}",
        Error::MissingStructField {
            field: "age",
            outer: Some(String::from("Person")),
        },
        9,
        9,
    );

    // tuples cannot be braced
    assert!(ron::from_str::<Wrapper>("Wrapper { Person { age: 42 } }").is_err());
    assert!(ron::from_str::<Enum>("Tuple { Person { age: 42 }, 1 }").is_err());
    assert!(ron::from_str::<Value>("Tuple { 1, 2 }").is_err());
}

#[test]
fn braced_missing_end() {
    // does not ask for the remaining fields
    #[derive(Debug, PartialEq)]
    struct Lazy;

    impl<'de> Deserialize<'de> for Lazy {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
            struct Visitor;

            impl<'de> serde::de::Visitor<'de> for Visitor {
                type Value = Lazy;

                // GRCOV_EXCL_START
                fn expecting(&self, fmt: &mut std::fmt::Formatter) -> std::fmt::Result {
                    fmt.write_str("struct Lazy")
                }
                // GRCOV_EXCL_STOP

                fn visit_map<A: serde::de::MapAccess<'de>>(
                    self,
                    _map: A,
                ) -> Result<Self::Value, A::Error> {
                    Ok(Lazy)
                }
            }

            deserializer.deserialize_struct("Lazy", &[], Visitor)
        }
    }

    assert_eq!(ron::from_str("Lazy {}"), Ok(Lazy));
    assert_eq!(
        ron::from_str::<Lazy>("Lazy { a: 1 }").unwrap_err().code,
        Error::ExpectedMapEnd
    );
    assert_eq!(
        ron::from_str::<Lazy>("Lazy(a: 1)").unwrap_err().code,
        Error::ExpectedStructLikeEnd
    );
}

#[test]
fn raw_value() {
    let raw: Vec<Box<RawValue>> = ron::from_str(
        r#"
[abc, 922e37, Value, [[]], None, (a: 7), {a: 7}, Person { age: 42 }]
"#,
    )
    .unwrap();

    assert_eq!(raw[7].get_ron(), "Person { age: 42 }");
    assert_eq!(raw[7].into_rust(), Ok(Person { age: 42 }));
}

#[test]
fn serialize_braced() {
    let config = PrettyConfig::new().new_line("\n").braced_structs(true);
    let compact = config.clone().compact_structs(true);

    let person = Person { age: 42 };
    assert_eq!(
        ron::ser::to_string_pretty(&person, config.clone()).unwrap(),
        "Person {\n    age: 42,\n}"
    );
    assert_eq!(
        ron::ser::to_string_pretty(&person, compact.clone()).unwrap(),
        "Person {age: 42}"
    );
    assert_eq!(
        ron::ser::to_string_pretty(&Raw { r#type: 1 }, compact.clone()).unwrap(),
        "Raw {type: 1}"
    );
    assert_eq!(
        ron::ser::to_string_pretty(&Empty {}, config).unwrap(),
        "Empty {}"
    );
    assert_eq!(
        ron::ser::to_string_pretty(&Enum::Struct { a: 1, person: None }, compact.clone()).unwrap(),
        "Struct {a: 1, person: None}"
    );

    // only the struct form of a range is affected
    let ranges = compact.compact_ranges(true);
    assert_eq!(
        ron::ser::to_string_pretty(&(0..5), ranges.clone()).unwrap(),
        "0..5"
    );
    let range = String::from("a")..String::from("z");
    let ron = ron::ser::to_string_pretty(&range, ranges).unwrap();
    assert_eq!(ron, "Range {start: \"a\", end: \"z\"}");
    assert_eq!(ron::from_str(&ron), Ok(range));
}

#[test]
fn roundtrip_braced() {
    let extensions = [
        Extensions::empty(),
        Extensions::UNWRAP_NEWTYPES,
        Extensions::IMPLICIT_SOME,
        Extensions::UNWRAP_VARIANT_NEWTYPES,
        Extensions::EXPLICIT_STRUCT_NAMES,
        Extensions::all(),
    ];

    for extensions in extensions {
        for compact in [false, true] {
            let config = PrettyConfig::new()
                .braced_structs(true)
                .compact_structs(compact)
                .extensions(extensions);

            let ron = ron::ser::to_string_pretty(&everything(), config).unwrap();
            assert_eq!(ron::from_str(&ron), Ok(everything()), "{}", ron);
        }
    }
}
