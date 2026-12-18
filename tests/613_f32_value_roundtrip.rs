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
