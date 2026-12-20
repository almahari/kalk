//! Line-oriented calculation engine. Each evaluation starts a fresh notebook.
mod math;
mod parser;
mod table;
pub use table::table_blocks;

use kalk_units::Units;
use math::{Formulas, Value};
use std::{collections::HashMap, path::PathBuf};

type Result<T> = std::result::Result<T, String>;

pub struct Engine {
    units: Units,
    formulas: Formulas,
}

fn uncomment(s: &str) -> &str {
    s.split_once("//")
        .map_or(s, |(s, _)| s)
        .split('#')
        .next()
        .unwrap()
        .trim()
}

impl Engine {
    pub fn new(cache_dir: PathBuf) -> Self {
        Self {
            units: Units::new(cache_dir),
            formulas: Formulas::default(),
        }
    }

    pub fn rate_status(&self) -> String {
        self.units.rate_status()
    }

    /// Replace the definitions. Check the entire formula set before configuring units.
    pub fn configure(&mut self, definitions: &str, online: bool) -> Result<()> {
        let mut formulas = Formulas::default();
        let mut units = String::new();
        for (i, line) in definitions.lines().enumerate() {
            let line = uncomment(line);
            if let Some(rest) = line.strip_prefix("fn ") {
                formulas
                    .insert(rest, i + 1)
                    .map_err(|e| format!("Line {}: {e}", i + 1))?;
            } else if line.starts_with("unit ") {
                units.push_str(line);
                units.push('\n');
            } else if !line.is_empty() {
                return Err(format!("Line {}: expected 'fn' or 'unit'", i + 1));
            }
        }
        formulas.validate()?;
        self.units.configure(&units, online)?;
        self.formulas = formulas;
        Ok(())
    }

    /// Includes a result for the empty line after a trailing newline.
    pub fn evaluate(&mut self, text: &str) -> Vec<Result<String>> {
        let mut book = Notebook::default();
        let lines: Vec<_> = text.split('\n').collect();
        let mut answers = Vec::with_capacity(lines.len());
        let mut blocks = table_blocks(text).into_iter().peekable();
        while answers.len() < lines.len() {
            let i = answers.len();
            if let Some(&(start, end)) = blocks.peek()
                && i == start
            {
                blocks.next();
                let name = lines[i].trim()[1..].to_lowercase();
                book.tables.remove(&name);
                let parsed = table::Table::parse(&lines[i + 1..end].join("\n"));
                answers.push(parsed.map(|table| {
                    book.tables.insert(name, table);
                    String::new()
                }));
                answers.resize_with(end + 1, || Ok(String::new()));
                continue;
            }
            let line = uncomment(lines[i]);
            let answer = if lines[i].trim().eq_ignore_ascii_case("#endtable") {
                Err("Missing #name before #endtable".into())
            } else if line.contains('[') && !line.starts_with(';') && line.len() <= 16384 {
                book.expand_cells(line)
                    .and_then(|expanded| book.line(self, &expanded))
            } else {
                book.line(self, line)
            };
            answers.push(answer);
        }
        answers
    }
}

#[derive(Clone)]
enum Answer {
    Numeric(Value),
    Text(String),
}

impl Answer {
    fn display(&self) -> String {
        match self {
            Self::Text(s) => s.clone(),
            Self::Numeric(v) => format_number(v.n),
        }
    }
}

fn format_number(n: f64) -> String {
    if n == 0.0 {
        return "0".into();
    }
    if !(1e-9..1e15).contains(&n.abs()) {
        let scientific = format!("{n:.13e}");
        let (m, exp) = scientific.split_once('e').unwrap();
        let mantissa = m.trim_end_matches('0').trim_end_matches('.');
        return format!("{mantissa}e{exp}");
    }
    let places = (13.0 - n.abs().log10().floor()).max(0.0) as usize;
    let s = format!("{n:.places$}");
    if places == 0 {
        s
    } else {
        s.trim_end_matches('0').trim_end_matches('.').into()
    }
}

#[derive(Default)]
struct Notebook {
    tables: HashMap<String, table::Table>,
    variables: HashMap<String, Answer>,
    previous: Option<Answer>,
    count: usize,
    sum: f64,
    min: f64,
    max: f64,
}

fn aggregate(name: &str) -> bool {
    matches!(
        name,
        "total" | "sum" | "average" | "avg" | "mean" | "min" | "max" | "count"
    )
}

fn previous(name: &str) -> bool {
    matches!(
        name,
        "ans" | "prev" | "previous" | "last" | "previous result"
    )
}

fn normalize(s: &str) -> String {
    s.split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_lowercase()
}

impl Notebook {
    fn reference(&self, name: &str) -> Option<&Answer> {
        if previous(name) {
            self.previous.as_ref()
        } else {
            self.variables.get(name)
        }
    }

    fn lookup(&self, name: &str) -> Result<Value> {
        if let Some(answer) = self.reference(name) {
            return match answer {
                Answer::Numeric(v) => Ok(*v),
                Answer::Text(_) => Err(format!("Cannot use '{name}' as a number")),
            };
        }
        let n = if let Some(n) = math::constant(name) {
            n
        } else if previous(name) {
            return Err("No previous result".into());
        } else if aggregate(name) {
            match name {
                "count" => self.count as f64,
                "sum" | "total" => self.sum,
                _ if self.count == 0 => return Err("No numeric results yet".into()),
                "min" => self.min,
                "max" => self.max,
                _ => self.sum / self.count as f64,
            }
        } else {
            return Err(format!("Unknown variable '{name}'"));
        };
        if !n.is_finite() {
            return Err("Aggregate out of range".into());
        }
        Ok(Value { n, percent: false })
    }

    // Match whole names longest-first. Never reinterpret replacement text as a name.
    fn substitute(&self, mut s: &str) -> Result<String> {
        let mut out = String::new();
        while !s.is_empty() {
            let prefix = s.find(parser::word_char).unwrap_or(s.len());
            out.push_str(&s[..prefix]);
            s = &s[prefix..];
            if s.is_empty() {
                break;
            }
            // Preserve a unit suffix even when a variable shares its name (e.g. hours).
            let after_number = out.trim_end().ends_with(|c: char| c.is_ascii_digit());
            let mut rest = s;
            let mut selected = None;
            let mut key = String::new();
            for _ in 0..12 {
                let end = rest.find(|c| !parser::word_char(c)).unwrap_or(rest.len());
                if end == 0 {
                    break;
                }
                if !key.is_empty() {
                    key.push(' ');
                }
                key.push_str(&rest[..end].to_lowercase());
                rest = &rest[end..];
                if !after_number
                    && let Some(v) = self.reference(&key)
                    && !rest.trim_start().starts_with('(')
                {
                    selected = Some((v, rest));
                }
                if !rest.starts_with(char::is_whitespace) {
                    break;
                }
                rest = rest.trim_start();
            }
            if let Some((v, tail)) = selected {
                match v {
                    Answer::Numeric(n) => out.push_str(&n.n.to_string()),
                    Answer::Text(t) => out.push_str(t),
                }
                s = tail;
            } else {
                let end = s.find(|c| !parser::word_char(c)).unwrap_or(s.len());
                out.push_str(&s[..end]);
                s = &s[end..];
            }
            if out.len() > 65536 {
                return Err("Expanded expression too long".into());
            }
        }
        Ok(out)
    }

    fn is_note(&self, expr: &str, key: &str) -> bool {
        if previous(key)
            || aggregate(key)
            || math::constant(key).is_some()
            || expr.starts_with(|c: char| c.is_ascii_digit() || c == '.')
            || expr.contains(['+', '-', '*', '/', '^', '(', ')', '%', '×', '÷', '−', '·'])
        {
            return false;
        }
        let lhs = key
            .strip_suffix('!')
            .or_else(|| key.strip_suffix(" percent"))
            .or_else(|| {
                [" percent ", " of ", " off ", " on ", " mod "]
                    .iter()
                    .find_map(|op| key.split_once(op).map(|(l, _)| l))
            });
        !lhs.is_some_and(|l| self.lookup(l.trim()).is_ok())
    }

    fn line(&mut self, engine: &Engine, line: &str) -> Result<String> {
        if line.is_empty() || line.starts_with(';') {
            return Ok(String::new());
        }
        if line.len() > 16384 {
            return Err("Line too long".into());
        }
        let (binding, expr) = if let Some((name, expr)) = line.split_once('=') {
            let name = normalize(name);
            if name.is_empty()
                || name.split(' ').count() > 12
                || !name.split(' ').all(math::identifier)
                || previous(&name)
                || math::constant(&name).is_some()
            {
                return Err("Invalid or reserved variable name".into());
            }
            (Some(name), expr.trim())
        } else {
            (None, line)
        };
        let key = normalize(expr);
        let answer = if let Some(v) = self.reference(&key) {
            v.clone()
        } else {
            let expanded = self.substitute(expr)?;
            let math = || {
                engine
                    .formulas
                    .evaluate(expr, &|name| self.lookup(name))
                    .map(Answer::Numeric)
            };
            if let Some(result) = kalk_calendar::evaluate(&expanded) {
                Answer::Text(result?)
            } else if let Some(result) = engine.units.evaluate(&expanded) {
                match result {
                    Ok(text) => match text.parse::<f64>() {
                        Ok(n) if n.is_finite() => Answer::Numeric(Value { n, percent: false }),
                        _ => Answer::Text(text),
                    },
                    // A math function such as min() can also be a unit symbol.
                    Err(error) => math().map_err(|_| error)?,
                }
            } else if binding.is_none() && self.is_note(expr, &key) {
                return Ok(String::new());
            } else {
                math()?
            }
        };
        if let Answer::Numeric(v) = answer {
            if self.count == 0 {
                self.min = v.n;
                self.max = v.n;
            }
            self.min = self.min.min(v.n);
            self.max = self.max.max(v.n);
            self.count += 1;
            self.sum += v.n;
        }
        if let Some(name) = binding {
            self.variables.insert(name, answer.clone());
        }
        let result = answer.display();
        self.previous = Some(answer);
        Ok(result)
    }
}
