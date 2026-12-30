use serde::{Deserialize, Serialize};

#[derive(Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", content = "value")]
enum TheEnum {
    Variant([f32; 3]),
}

#[test]
fn roundtrip_through_value() {
    let value = TheEnum::Variant([0.1, 0.1, 0.1]);

    let ron = ron::to_string(&value).unwrap();
    assert_eq!(ron, "(type:Variant,value:(0.1,0.1,0.1))");

    let de = ron::from_str::<TheEnum>(&ron).unwrap();
    assert_eq!(de, value);

    let ron_value = ron::from_str::<ron::Value>(&ron).unwrap();

    // Known bug: ron::Value only stores a unit, cannot find a variant
    let err = ron_value.into_rust::<TheEnum>().unwrap_err();
    assert_eq!(
        err,
        ron::Error::InvalidValueForType {
            expected: String::from("variant of enum TheEnum"),
            found: String::from("a unit value")
        }
    );

    let old_serde_ron: &str = "(type:\"Variant\",value:(0.1,0.1,0.1))";

    // Known bug: serde no longer uses strings in > v1.0.180 to deserialize the variant
    let err = ron::from_str::<TheEnum>(&old_serde_ron).unwrap_err();
    assert_eq!(
        err,
        ron::error::SpannedError {
            code: ron::Error::ExpectedIdentifier,
            span: ron::error::Span {
                start: ron::error::Position { line: 1, col: 7 },
                end: ron::error::Position { line: 1, col: 7 },
            }
        }
    );

    let ron_value = ron::from_str::<ron::Value>(&old_serde_ron).unwrap();

    // The string tag is stored in the `Value`, so it can be deserialised
    // into the enum even though serde asks for it with `deserialize_enum`.
    let de: TheEnum = ron_value.into_rust::<TheEnum>().unwrap();
    assert_eq!(de, value);

    // This still works, but is a bug as well
    let ron_value = ron::from_str::<ron::Value>("(\"Variant\",(0.1,0.1,0.1))").unwrap();
    let de: TheEnum = ron_value.into_rust::<TheEnum>().unwrap();
    assert_eq!(de, value);
}

#[derive(Debug, Deserialize, PartialEq)]
#[serde(tag = "type", content = "value")]
enum AdjacentlyTagged {
    Variant([f32; 3]),
    Struct { x: i32 },
    Unit,
}

#[derive(Debug, Deserialize, PartialEq)]
enum ExternallyTagged {
    Unit,
    Newtype(i32),
    Tuple(i32, String),
    Struct { x: i32 },
}

#[derive(Debug, Deserialize, PartialEq)]
#[serde(tag = "type")]
enum InternallyTagged {
    A { x: i32 },
    B,
}

fn into_rust<T: serde::de::DeserializeOwned>(ron: &str) -> ron::Result<T> {
    let value: ron::Value = ron::from_str(ron).unwrap();
    value.into_rust()
}

#[test]
fn adjacently_tagged_from_value() {
    assert_eq!(
        into_rust::<AdjacentlyTagged>(r#"(type: "Variant", value: (0.1, 0.1, 0.1))"#),
        Ok(AdjacentlyTagged::Variant([0.1, 0.1, 0.1]))
    );
    assert_eq!(
        into_rust::<AdjacentlyTagged>(r#"(value: (x: 1), type: "Struct")"#),
        Ok(AdjacentlyTagged::Struct { x: 1 })
    );
    assert_eq!(
        into_rust::<AdjacentlyTagged>(r#"(type: "Unit")"#),
        Ok(AdjacentlyTagged::Unit)
    );
}

#[test]
fn externally_tagged_from_value() {
    assert_eq!(
        into_rust::<ExternallyTagged>(r#""Unit""#),
        Ok(ExternallyTagged::Unit)
    );
    assert_eq!(
        into_rust::<ExternallyTagged>(r#"{"Newtype": 1}"#),
        Ok(ExternallyTagged::Newtype(1))
    );
    assert_eq!(
        into_rust::<ExternallyTagged>(r#"{"Tuple": (1, "hi")}"#),
        Ok(ExternallyTagged::Tuple(1, String::from("hi")))
    );
    assert_eq!(
        into_rust::<ExternallyTagged>(r#"{"Struct": (x: 1)}"#),
        Ok(ExternallyTagged::Struct { x: 1 })
    );
    assert_eq!(
        into_rust::<Vec<ExternallyTagged>>(r#"["Unit", {"Newtype": 2}]"#),
        Ok(vec![ExternallyTagged::Unit, ExternallyTagged::Newtype(2)])
    );
}

#[test]
fn internally_tagged_from_value() {
    assert_eq!(
        into_rust::<InternallyTagged>(r#"(type: "A", x: 1)"#),
        Ok(InternallyTagged::A { x: 1 })
    );
    assert_eq!(
        into_rust::<InternallyTagged>(r#"(type: "B")"#),
        Ok(InternallyTagged::B)
    );
}

#[test]
fn enum_from_value_errors() {
    // An unknown variant name is still rejected.
    assert!(into_rust::<ExternallyTagged>(r#""Nope""#).is_err());
    assert!(into_rust::<AdjacentlyTagged>(r#"(type: "Nope", value: 1)"#).is_err());
    // A map naming more than one variant is not an externally tagged enum.
    assert!(into_rust::<ExternallyTagged>(r#"{"Unit": (), "Newtype": 1}"#).is_err());
    // A unit variant must not carry content, and a newtype variant needs it.
    assert!(into_rust::<ExternallyTagged>(r#"{"Unit": 1}"#).is_err());
    assert!(into_rust::<ExternallyTagged>(r#""Newtype""#).is_err());
    assert!(into_rust::<ExternallyTagged>(r#""Tuple""#).is_err());
    assert!(into_rust::<ExternallyTagged>(r#""Struct""#).is_err());
}
