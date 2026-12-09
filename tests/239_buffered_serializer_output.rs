use serde::Serialize;
use std::fmt;

#[derive(Debug, Serialize)]
struct Point {
    x: u32,
    y: u32,
}

/// A writer that fails once its capacity is exhausted.
struct LimitedWriter {
    remaining: usize,
}

impl fmt::Write for LimitedWriter {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        if s.len() > self.remaining {
            return Err(fmt::Error);
        }
        self.remaining -= s.len();
        Ok(())
    }
}

#[test]
fn into_inner_returns_all_serialized_output() {
    let mut ser = ron::Serializer::new(String::new(), None).unwrap();

    // Serialize multiple values progressively, like a markup builder would.
    1_u32.serialize(&mut ser).unwrap();
    "hi".serialize(&mut ser).unwrap();
    Point { x: 1, y: 2 }.serialize(&mut ser).unwrap();

    assert_eq!(ser.into_inner(), "1\"hi\"(x:1,y:2)");
}

#[test]
fn to_writer_reports_writer_errors() {
    assert!(ron::ser::to_writer(LimitedWriter { remaining: 3 }, &Point { x: 1, y: 2 }).is_err());
    assert!(ron::ser::to_writer(LimitedWriter { remaining: 100 }, &Point { x: 1, y: 2 }).is_ok());
}

#[test]
fn to_writer_output_matches_to_string() {
    let point = Point { x: 1, y: 2 };

    let mut output = String::new();
    ron::ser::to_writer(&mut output, &point).unwrap();

    assert_eq!(output, ron::to_string(&point).unwrap());
}
