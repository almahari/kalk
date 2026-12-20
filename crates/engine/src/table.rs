use super::{Notebook, Result, normalize, parser};
use std::collections::HashMap;

/// Inclusive line numbers. Only paired markers change the meaning of a heading.
pub fn table_blocks(text: &str) -> Vec<(usize, usize)> {
    let mut blocks = Vec::new();
    let mut start = None;
    for (i, line) in text.split('\n').enumerate() {
        let Some(name) = line.trim().strip_prefix('#') else {
            continue;
        };
        if name.eq_ignore_ascii_case("endtable") {
            if let Some(begin) = start.take() {
                blocks.push((begin, i));
            }
        } else if parser::valid_word(name) {
            start = Some(i);
        }
    }
    blocks
}

pub(super) struct Table {
    columns: HashMap<String, usize>,
    rows: Vec<csv::StringRecord>,
}

impl Table {
    pub fn parse(body: &str) -> Result<Self> {
        let mut reader = csv::ReaderBuilder::new()
            .trim(csv::Trim::All)
            .from_reader(body.as_bytes());
        let headers = reader.headers().map_err(|e| e.to_string())?;
        if headers.is_empty() {
            return Err("Missing CSV header".into());
        }
        let mut columns = HashMap::new();
        for (i, header) in headers.iter().enumerate() {
            if !parser::valid_word(header) {
                return Err(format!("Invalid column name: {header}"));
            }
            if columns.insert(header.to_lowercase(), i).is_some() {
                return Err(format!("Duplicate column: {header}"));
            }
        }
        let rows = reader
            .records()
            .collect::<csv::Result<Vec<_>>>()
            .map_err(|e| e.to_string())?;
        Ok(Self { columns, rows })
    }
}

impl Notebook {
    // Only substitute validated numbers. CSV text must never become executable notebook syntax.
    pub(super) fn expand_cells(&self, mut input: &str) -> Result<String> {
        let mut out = String::new();
        while let Some((before, rest)) = input.split_once('[') {
            let prefix = before.trim_end_matches(parser::word_char);
            let name = &before[prefix.len()..];
            let table = self
                .tables
                .get(&name.to_lowercase())
                .ok_or_else(|| format!("Unknown table: {name}"))?;
            let (index, rest) = rest.split_once("].").ok_or("Expected table[row].column")?;
            let index = index.trim();
            let row = if let Ok(n) = index.parse::<usize>() {
                n
            } else {
                let v = self.lookup(&normalize(index))?.n;
                if v.fract() != 0. || v < 1. {
                    return Err("Expected a positive row number".into());
                }
                v as usize
            };
            let end = rest.find(|c| !parser::word_char(c)).unwrap_or(rest.len());
            let field = &rest[..end];
            let col = *table
                .columns
                .get(&field.to_lowercase())
                .ok_or_else(|| format!("Unknown column: {field}"))?;
            let record = row
                .checked_sub(1)
                .and_then(|i| table.rows.get(i))
                .ok_or_else(|| {
                    format!(
                        "Row {row} out of range for {name} ({} rows, starting at 1)",
                        table.rows.len()
                    )
                })?;
            let value = record[col]
                .parse::<f64>()
                .ok()
                .filter(|v| v.is_finite())
                .ok_or_else(|| format!("{name}[{row}].{field} is not numeric"))?;
            out.push_str(prefix);
            if value.is_sign_negative() {
                out.push_str(&format!("({value})"));
            } else {
                out.push_str(&value.to_string());
            }
            input = &rest[end..];
        }
        out.push_str(input);
        Ok(out)
    }
}
