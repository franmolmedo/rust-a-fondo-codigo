use std::collections::BTreeMap;
use std::io::{self, Write};

use rust_appendix_lab::data::write_report;
use serde::Serialize;

use crate::cli::Format;

#[derive(Debug, Serialize)]
struct Report<'a> {
    items: Vec<Item<'a>>,
}

#[derive(Debug, Serialize)]
struct Item<'a> {
    name: &'a str,
    quantity: u64,
}

pub fn write<W: Write>(
    mut writer: W,
    totals: &BTreeMap<String, u64>,
    format: Format,
) -> io::Result<()> {
    match format {
        Format::Text => write_report(writer, totals),
        Format::Json => {
            let items = totals
                .iter()
                .map(|(name, &quantity)| Item { name, quantity })
                .collect();
            serde_json::to_writer(&mut writer, &Report { items })?;
            writeln!(writer)?;
            writer.flush()
        }
    }
}

pub fn accept_closed_pipe(result: io::Result<()>) -> io::Result<()> {
    match result {
        Err(error) if error.kind() == io::ErrorKind::BrokenPipe => Ok(()),
        other => other,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Failing(io::ErrorKind);

    impl Write for Failing {
        fn write(&mut self, _: &[u8]) -> io::Result<usize> {
            Err(self.0.into())
        }

        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }

    #[test]
    fn json_escapes_names() {
        let totals = BTreeMap::from([(String::from("3\" pipe"), 2)]);
        let mut output = Vec::new();
        write(&mut output, &totals, Format::Json).unwrap();
        assert_eq!(
            output,
            b"{\"items\":[{\"name\":\"3\\\" pipe\",\"quantity\":2}]}\n"
        );
    }

    #[test]
    fn only_a_closed_pipe_is_accepted() {
        let totals = BTreeMap::from([(String::from("cable"), 7)]);
        for format in [Format::Text, Format::Json] {
            let closed = write(Failing(io::ErrorKind::BrokenPipe), &totals, format);
            assert!(accept_closed_pipe(closed).is_ok());
            let full = write(Failing(io::ErrorKind::StorageFull), &totals, format);
            assert!(accept_closed_pipe(full).is_err());
        }
    }
}
