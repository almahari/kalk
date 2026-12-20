//! Local quantity evaluator with optional asynchronous currency updates.
mod catalog;
mod rates;
use std::{collections::HashMap, path::PathBuf};
type Catalog = HashMap<String, Unit>;
type Dim = [i16; 8];
type Answer<T> = Result<T, String>;

#[derive(Clone)]
struct Unit {
    dim: Dim,
    scale: f64,
    name: String,
}

impl Unit {
    fn new(dim: Dim, scale: f64, name: &str) -> Self {
        Self {
            dim,
            scale,
            name: name.into(),
        }
    }
    fn scalar() -> Self {
        Self::new([0; 8], 1., "")
    }
    fn offset(&self) -> f64 {
        match self.name.as_str() {
            "°C" => 273.15,
            "°F" => 273.15 - 32. * 5. / 9.,
            _ => 0.,
        }
    }
    fn power(mut self, n: i16) -> Answer<Self> {
        if !(-12..=12).contains(&n) || self.offset() != 0. && n != 1 {
            return Err("Invalid unit exponent".into());
        }
        if n == 0 {
            return Ok(Self::scalar());
        }
        for d in &mut self.dim {
            *d = d.checked_mul(n).ok_or("Unit exponent overflow")?;
        }
        self.scale = self.scale.powi(n.into());
        self.name = match n {
            1 => self.name,
            2 => format!("{}²", self.name),
            3 => format!("{}³", self.name),
            _ => format!("{}^{n}", self.name),
        };
        Ok(self)
    }
}

struct Quantity {
    value: f64,
    unit: Unit,
}
impl Quantity {
    fn combine(mut self, rhs: Self, op: char) -> Answer<Self> {
        let a = &mut self.unit;
        let b = rhs.unit;
        match op {
            '+' | '-' => {
                if a.dim != b.dim {
                    return Err("Incompatible units".into());
                }
                let v = (rhs.value * b.scale + b.offset() - a.offset()) / a.scale;
                self.value += if op == '+' { v } else { -v };
            }
            '*' | '/' => {
                let div = op == '/';
                if div && rhs.value == 0. {
                    return Err("Division by zero".into());
                }
                self.value = if div {
                    self.value / rhs.value
                } else {
                    self.value * rhs.value
                };
                if b.name.is_empty() {
                    return Ok(self);
                }
                if a.name.is_empty() && !div {
                    self.unit = b;
                    return Ok(self);
                }
                if a.offset() != 0. || b.offset() != 0. {
                    return Err("Use kelvin for compound units".into());
                }
                for (x, y) in a.dim.iter_mut().zip(b.dim) {
                    *x = if div {
                        x.checked_sub(y)
                    } else {
                        x.checked_add(y)
                    }
                    .ok_or("Dimension overflow")?;
                }
                a.scale = if div {
                    a.scale / b.scale
                } else {
                    a.scale * b.scale
                };
                if a.dim == [0; 8] {
                    self.value *= a.scale;
                    self.unit = Unit::scalar();
                } else if !div && a.name.strip_suffix(&format!("/{}", b.name)).is_some() {
                    a.name.truncate(a.name.len() - 1 - b.name.len());
                } else if a.name == b.name && !a.name.contains(['²', '³', '^', '/', '*']) {
                    a.name.push('²');
                } else {
                    if a.name.is_empty() {
                        a.name.push('1');
                    }
                    a.name.push(op);
                    if div && b.name.contains(['*', '/']) {
                        a.name.push_str(&format!("({})", b.name));
                    } else {
                        a.name.push_str(&b.name);
                    }
                }
            }
            _ => unreachable!(),
        }
        Ok(self)
    }
    fn display(self) -> Answer<String> {
        let n = self.value;
        if !n.is_finite() || !self.unit.scale.is_normal() {
            return Err("Result out of range".into());
        }
        let number = if n == 0. {
            "0".into()
        } else if n.abs() < 1e-9 || n.abs() >= 1e15 {
            format!("{n:.11e}")
        } else {
            let digits = (11. - n.abs().log10().floor()).clamp(0., 16.) as usize;
            let s = format!("{n:.digits$}");
            if digits > 0 {
                s.trim_end_matches('0').trim_end_matches('.').to_string()
            } else {
                s
            }
        };
        Ok(format!("{number} {}", self.unit.name).trim_end().into())
    }
}

pub struct Units {
    catalog: Catalog,
    rates: rates::Rates,
}

impl Units {
    pub fn new(cache_dir: PathBuf) -> Self {
        Self {
            catalog: catalog::physical(),
            rates: rates::Rates::new(cache_dir),
        }
    }
    pub fn rate_status(&self) -> String {
        self.rates.status()
    }
    pub fn configure(&mut self, definitions: &str, online: bool) -> Answer<()> {
        if !online {
            self.rates.enable(false)?;
        }
        let mut catalog = catalog::physical();
        let rates = self.rates.snapshot();
        for line in definitions.lines().map(str::trim).filter(|s| !s.is_empty()) {
            let (name, expr) = line
                .strip_prefix("unit ")
                .and_then(|s| s.split_once('='))
                .ok_or("Expected unit name = quantity")?;
            let name = name.trim();
            if !name.starts_with(char::is_alphabetic)
                || !name.chars().all(|c| c.is_alphanumeric() || c == '_')
                || matches!(name, "to" | "as" | "per")
                || catalog.contains_key(name)
                || rates.lookup(name).is_some()
            {
                return Err(format!("Invalid or reserved unit name: {name}"));
            }
            let q = Parser::new(expr, &catalog, &rates).parse()?;
            let scale = q.value * q.unit.scale;
            if q.unit.dim == [0; 8]
                || q.unit.dim[7] != 0
                || q.unit.offset() != 0.
                || scale <= 0.
                || !scale.is_normal()
            {
                return Err(format!("Invalid physical unit definition: {name}"));
            }
            catalog.insert(name.into(), Unit::new(q.unit.dim, scale, name));
        }
        self.rates.enable(online)?;
        self.catalog = catalog;
        Ok(())
    }
    pub fn evaluate(&self, expr: &str) -> Option<Answer<String>> {
        let text = expr.trim();
        if !text.starts_with(|c: char| c.is_ascii_digit() || ".(+-−$€£¥₹₿".contains(c)) {
            return None;
        }
        let normalized = text
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ")
            .replace("1INCH", "oneinch_token")
            .replace(['×', '·'], "*")
            .replace('÷', "/")
            .replace('−', "-")
            .replace(" per ", "/")
            .replace("fl oz", "floz")
            .replace("nautical miles", "nmi")
            .replace("nautical mile", "nmi")
            .replace("square meters", "m²")
            .replace("square feet", "ft²")
            .replace("cubic meters", "m³")
            .replace("->", " to ")
            .replace('→', " to ");
        let (src, target) = [" to ", " as ", " in "]
            .iter()
            .find_map(|sep| {
                let (a, b) = normalized.rsplit_once(sep)?;
                if *sep == " in " && b.trim_start().starts_with(['+', '-', '*', '/', '^']) {
                    None
                } else {
                    Some((a, Some(b)))
                }
            })
            .unwrap_or((&normalized, None));
        let rates = self.rates.snapshot();
        let mut p = Parser::new(src, &self.catalog, &rates);
        let result = p.parse();
        if !p.seen {
            return None;
        }
        Some(result.and_then(|mut q| {
            if let Some(t) = target {
                let dst = Parser::new(t, &self.catalog, &rates).parse()?;
                if dst.value != 1. || dst.unit.name.is_empty() || dst.unit.dim != q.unit.dim {
                    return Err("Incompatible conversion".into());
                }
                q.value =
                    (q.value * q.unit.scale + q.unit.offset() - dst.unit.offset()) / dst.unit.scale;
                q.unit = dst.unit;
            }
            q.display()
        }))
    }
}

struct Parser<'a> {
    rest: &'a str,
    catalog: &'a Catalog,
    rates: &'a rates::Snapshot,
    seen: bool,
}
impl<'a> Parser<'a> {
    fn new(rest: &'a str, catalog: &'a Catalog, rates: &'a rates::Snapshot) -> Self {
        Self {
            rest: rest.trim(),
            catalog,
            rates,
            seen: false,
        }
    }
    fn take(&mut self, c: char) -> bool {
        if let Some(s) = self.rest.strip_prefix(c) {
            self.rest = s.trim_start();
            true
        } else {
            false
        }
    }
    fn parse(&mut self) -> Answer<Quantity> {
        let q = self.expr(0, 0)?;
        if !self.rest.is_empty() {
            return Err(format!("Unexpected input: {}", self.rest));
        }
        Ok(q)
    }
    fn expr(&mut self, min: u8, depth: u8) -> Answer<Quantity> {
        if depth > 48 {
            return Err("Expression too deep".into());
        }
        let sign = if self.take('-') {
            -1.
        } else {
            self.take('+');
            1.
        };
        let mut q = if self.take('(') {
            let nested = self.expr(0, depth + 1)?;
            if !self.take(')') {
                return Err("Missing closing parenthesis".into());
            }
            nested
        } else {
            let prefix = self.rest.starts_with(['$', '€', '£', '¥', '₹', '₿']);
            let unit = if prefix { self.unit()? } else { Unit::scalar() };
            let number = self.number()?;
            if !prefix && number.is_none() && !self.rest.starts_with(unit_char) {
                return Err("Expected a quantity".into());
            }
            Quantity {
                value: number.unwrap_or(1.),
                unit,
            }
        };
        q.value *= sign;
        if self.rest.starts_with(unit_char) {
            let u = self.unit()?;
            q = q.combine(Quantity { value: 1., unit: u }, '*')?;
        }
        while !q.unit.name.is_empty() && self.rest.starts_with(|c: char| c.is_ascii_digit()) {
            let value = self.number()?.unwrap() * sign;
            let unit = self.unit()?;
            q = q.combine(Quantity { value, unit }, '+')?;
        }
        while let Some(op) = self.rest.chars().next() {
            let prec = match op {
                '+' | '-' => 1,
                '*' | '/' => 2,
                _ => break,
            };
            if prec < min {
                break;
            }
            self.take(op);
            q = q.combine(self.expr(prec + 1, depth + 1)?, op)?;
        }
        Ok(q)
    }
    fn number(&mut self) -> Answer<Option<f64>> {
        let bytes = self.rest.as_bytes();
        let mut i = 0;
        while bytes
            .get(i)
            .is_some_and(|b| b.is_ascii_digit() || *b == b'.')
        {
            i += 1
        }
        if i == 0 {
            return Ok(None);
        }
        if matches!(bytes.get(i), Some(b'e' | b'E')) {
            let mut j = i + 1;
            if matches!(bytes.get(j), Some(b'+' | b'-')) {
                j += 1
            }
            if bytes.get(j).is_some_and(u8::is_ascii_digit) {
                i = j;
                while bytes.get(i).is_some_and(u8::is_ascii_digit) {
                    i += 1
                }
            }
        }
        let n = self.rest[..i].parse().map_err(|_| "Invalid number")?;
        self.rest = self.rest[i..].trim_start();
        Ok(Some(n))
    }
    fn unit(&mut self) -> Answer<Unit> {
        let len = if self.rest.starts_with(['$', '€', '£', '¥', '₹', '₿']) {
            self.rest.chars().next().unwrap().len_utf8()
        } else {
            self.rest
                .find(|c: char| !unit_char(c) && !c.is_ascii_digit())
                .unwrap_or(self.rest.len())
        };
        let mut word = &self.rest[..len];
        let mut exponent = 1;
        if !self.catalog.contains_key(word) && word.ends_with(['2', '3']) {
            exponent = (word.as_bytes()[len - 1] - b'0') as i16;
            word = &word[..len - 1];
        }
        if word == "oneinch_token" {
            word = "1INCH";
        }
        let mut u = self
            .catalog
            .get(word)
            .cloned()
            .or_else(|| self.rates.lookup(word))
            .or_else(|| {
                word.strip_suffix('s')
                    .and_then(|s| self.catalog.get(s))
                    .cloned()
            })
            .ok_or_else(|| format!("Unknown unit: {word}"))?;
        self.seen = true;
        self.rest = self.rest[len..].trim_start();
        if exponent != 1 {
            u = u.power(exponent)?
        } else if self.take('²') {
            u = u.power(2)?
        } else if self.take('³') {
            u = u.power(3)?
        } else if self.take('^') {
            let sign = if self.take('-') { -1 } else { 1 };
            let n = self.number()?.ok_or("Expected exponent")?;
            if n.fract() != 0. || n > 12. {
                return Err("Invalid unit exponent".into());
            }
            u = u.power(sign * n as i16)?;
        }
        Ok(u)
    }
}
fn unit_char(c: char) -> bool {
    c.is_alphabetic() || "_°′″$€£¥₹₿".contains(c)
}
