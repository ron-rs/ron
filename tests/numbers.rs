use ron::{
    de::from_str,
    error::{Error, Position, Span, SpannedError},
};

#[test]
fn test_hex() {
    assert_eq!(from_str("0x507"), Ok(0x507));
    assert_eq!(from_str("0x1A5"), Ok(0x1A5));
    assert_eq!(from_str("0x53C537"), Ok(0x53C537));

    assert_eq!(
        from_str::<u8>("0x"),
        Err(SpannedError {
            code: Error::ExpectedInteger,
            span: Span {
                start: Position { line: 1, col: 1 },
                end: Position { line: 1, col: 3 },
            }
        })
    );
    assert_eq!(
        from_str::<u8>("0x_1"),
        Err(SpannedError {
            code: Error::UnderscoreAtBeginning,
            span: Span {
                start: Position { line: 1, col: 1 },
                end: Position { line: 1, col: 3 },
            }
        })
    );
    assert_eq!(
        from_str::<u8>("0xFFF"),
        Err(SpannedError {
            code: Error::IntegerOutOfBounds,
            span: Span {
                start: Position { line: 1, col: 3 },
                end: Position { line: 1, col: 6 },
            }
        })
    );
}

#[test]
fn test_bin() {
    assert_eq!(from_str("0b101"), Ok(0b101));
    assert_eq!(from_str("0b001"), Ok(0b001));
    assert_eq!(from_str("0b100100"), Ok(0b100100));

    assert_eq!(
        from_str::<u8>("0b"),
        Err(SpannedError {
            code: Error::ExpectedInteger,
            span: Span {
                start: Position { line: 1, col: 1 },
                end: Position { line: 1, col: 3 },
            }
        })
    );
    assert_eq!(
        from_str::<u8>("0b_1"),
        Err(SpannedError {
            code: Error::UnderscoreAtBeginning,
            span: Span {
                start: Position { line: 1, col: 1 },
                end: Position { line: 1, col: 3 },
            }
        })
    );
    assert_eq!(
        from_str::<u8>("0b111111111"),
        Err(SpannedError {
            code: Error::IntegerOutOfBounds,
            span: Span {
                start: Position { line: 1, col: 3 },
                end: Position { line: 1, col: 12 },
            }
        })
    );
}

#[test]
fn test_oct() {
    assert_eq!(from_str("0o1461"), Ok(0o1461));
    assert_eq!(from_str("0o051"), Ok(0o051));
    assert_eq!(from_str("0o150700"), Ok(0o150700));

    assert_eq!(
        from_str::<u8>("0o"),
        Err(SpannedError {
            code: Error::ExpectedInteger,
            span: Span {
                start: Position { line: 1, col: 1 },
                end: Position { line: 1, col: 3 },
            }
        })
    );
    assert_eq!(
        from_str::<u8>("0o_1"),
        Err(SpannedError {
            code: Error::UnderscoreAtBeginning,
            span: Span {
                start: Position { line: 1, col: 1 },
                end: Position { line: 1, col: 3 },
            }
        })
    );
    assert_eq!(
        from_str::<u8>("0o77777"),
        Err(SpannedError {
            code: Error::IntegerOutOfBounds,
            span: Span {
                start: Position { line: 1, col: 3 },
                end: Position { line: 1, col: 8 },
            }
        })
    );
}

#[test]
fn test_dec() {
    assert_eq!(from_str("1461"), Ok(1461));
    assert_eq!(from_str("51"), Ok(51));
    assert_eq!(from_str("150700"), Ok(150700));

    assert_eq!(
        from_str::<i8>("-_1"),
        Err(SpannedError {
            code: Error::UnderscoreAtBeginning,
            span: Span {
                start: Position { line: 1, col: 1 },
                end: Position { line: 1, col: 2 },
            }
        })
    );
    assert_eq!(
        from_str::<u8>("256"),
        Err(SpannedError {
            code: Error::IntegerOutOfBounds,
            span: Span {
                start: Position { line: 1, col: 1 },
                end: Position { line: 1, col: 4 },
            }
        })
    );
}

#[test]
fn test_untyped_huge_integer_does_not_overflow_to_infinity() {
    // An out-of-range integer literal is read as a float while it stays
    // finite, e.g. the decimal expansion of `f64::MAX`.
    assert_eq!(
        from_str::<ron::Value>(&format!("{}", f64::MAX)),
        Ok(ron::Value::Number(f64::MAX.into()))
    );
    assert_eq!(
        from_str::<ron::Value>(&format!("{}", f64::MIN)),
        Ok(ron::Value::Number(f64::MIN.into()))
    );

    // But a very long integer literal must not silently overflow to
    // infinity, in a list or as a range bound either.
    let huge = format!("1{}", "0".repeat(400));
    for input in [
        huge.clone(),
        format!("-{huge}"),
        format!("+{huge}"),
        format!("[{huge}]"),
        format!("{huge}..{huge}"),
        format!("1{}", "_000".repeat(134)),
    ] {
        assert_eq!(
            from_str::<ron::Value>(&input).map_err(|err| err.code),
            Err(Error::IntegerOutOfBounds),
            "{input}"
        );
    }

    // Explicit infinity and float notation are unchanged, as are
    // signed `inf`/`NaN` literals.
    for input in ["inf", "-inf", "+inf", "1e999", "-1e999"] {
        assert!(matches!(
            from_str::<ron::Value>(input),
            Ok(ron::Value::Number(_))
        ));
    }
    assert!(matches!(
        from_str::<ron::Value>("-NaN"),
        Ok(ron::Value::Number(_))
    ));
    assert_eq!(from_str::<f64>(&huge), Ok(f64::INFINITY));
}
