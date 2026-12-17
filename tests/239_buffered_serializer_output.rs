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

impl LimitedWriter {
    fn new(remaining: usize) -> Self {
        Self { remaining }
    }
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
    assert!(ron::ser::to_writer(LimitedWriter::new(3), &Point { x: 1, y: 2 }).is_err());
    assert!(ron::ser::to_writer(LimitedWriter::new(100), &Point { x: 1, y: 2 }).is_ok());
}

#[test]
fn to_writer_output_matches_to_string() {
    let point = Point { x: 1, y: 2 };

    let mut output = String::new();
    ron::ser::to_writer(&mut output, &point).unwrap();

    assert_eq!(output, ron::to_string(&point).unwrap());
}

#[test]
fn buffered_serializer_output_matches_to_string() {
    let point = Point { x: 1, y: 2 };

    let mut output = String::new();
    {
        let mut ser = ron::Serializer::new(ron::ser::Buffered::new(&mut output), None).unwrap();
        point.serialize(&mut ser).unwrap();
        ser.flush().unwrap();
    }

    assert_eq!(output, ron::to_string(&point).unwrap());
}

#[test]
fn buffered_adapter_defers_writes_until_flush() {
    // A zero-capacity writer fails on any eager write, so serializing
    // successfully proves that the adapter only buffers.
    let mut writer = LimitedWriter::new(0);
    let mut buffered = ron::ser::Buffered::new(&mut writer);
    ron::ser::to_writer(&mut buffered, &Point { x: 1, y: 2 }).unwrap();

    // The buffered output is then written and the writer error is reported.
    assert!(buffered.flush().is_err());
}

#[test]
fn buffered_adapter_flushes_to_writer() {
    let mut writer = LimitedWriter::new("(x:1,y:2)".len());
    let mut buffered = ron::ser::Buffered::new(&mut writer);
    ron::ser::to_writer(&mut buffered, &Point { x: 1, y: 2 }).unwrap();
    buffered.flush().unwrap();
    drop(buffered);

    assert_eq!(writer.remaining, 0);
}
