use serde::{Deserialize, Serialize};

#[derive(Debug, PartialEq, Serialize, Deserialize)]
enum Other {
    Env(String),
}

#[derive(Debug, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
enum MaybeEnv {
    Value(String),
    Other(Other),
}

#[test]
fn enum_in_untagged_enum() {
    check_roundtrip(&MaybeEnv::Value(String::from("foo")), "\"foo\"");
    check_roundtrip(
        &MaybeEnv::Other(Other::Env(String::from("bar"))),
        "Env(\"bar\")",
    );
}

fn check_roundtrip<T: Serialize + serde::de::DeserializeOwned + core::fmt::Debug + PartialEq>(
    val: &T,
    check: &str,
) {
    let ron = ron::to_string(&val).unwrap();
    assert_eq!(ron, check);

    let de = ron::from_str::<T>(&ron).unwrap();
    assert_eq!(&de, val);
}

#[test]
fn byte_literal_in_newtype_lookahead() {
    #[derive(Debug, PartialEq, Deserialize)]
    enum Cmd {
        Echo(Msg),
    }

    #[derive(Debug, PartialEq, Deserialize)]
    #[serde(untagged)]
    enum Msg {
        One(u8),
        Many(Vec<ron::Value>),
    }

    #[derive(Debug, PartialEq, Deserialize)]
    #[serde(untagged)]
    enum Untagged {
        Cmd(Cmd),
    }

    let check_both = |ron: &str, expected: &Cmd| {
        assert_eq!(
            ron::from_str::<Cmd>(&format!("#![enable(unwrap_variant_newtypes)] {}", ron)).as_ref(),
            Ok(expected),
            "{}",
            ron,
        );
        assert_eq!(
            ron::from_str::<Untagged>(ron)
                .map(|Untagged::Cmd(cmd)| cmd)
                .as_ref(),
            Ok(expected),
            "{}",
            ron,
        );
    };

    // Single non-ASCII byte literal (with and without trailing comment)
    let single = Cmd::Echo(Msg::One(0x80));
    check_both(r"Echo(b'\x80')", &single);
    check_both(r"Echo(b'\x80'/*,x*/)", &single);

    // Non-ASCII byte literal followed by a char literal containing structural characters
    for (ron, ch) in [
        (r"Echo(b'\x80',')')", ')'),
        (r#"Echo(b'\x80','"')"#, '"'),
        (r"Echo(b'\x80','(')", '('),
    ] {
        let expected = Cmd::Echo(Msg::Many(vec![
            ron::Value::Number(ron::value::Number::U8(0x80)),
            ron::Value::Char(ch),
        ]));
        check_both(ron, &expected);
    }

    // Non-ASCII byte literal inside a nested tuple before a top-level comma
    let nested = Cmd::Echo(Msg::Many(vec![
        ron::Value::Seq(vec![
            ron::Value::Number(ron::value::Number::U8(0x80)),
            ron::Value::Char(')'),
        ]),
        ron::Value::Number(ron::value::Number::U8(1)),
    ]));
    check_both(r"Echo((b'\x80',')'),1)", &nested);
}
