use crate::{
    Result,
    parser::{self, Op},
};
use std::{
    collections::{HashMap, HashSet},
    f64::consts,
};

#[derive(Clone, Copy, Default)]
pub struct Value {
    pub n: f64,
    pub percent: bool,
}

impl Value {
    fn checked(n: f64) -> Result<Self> {
        if !n.is_finite() {
            return Err("Result outside the real number range".into());
        }
        Ok(Self { n, percent: false })
    }
}

pub fn constant(name: &str) -> Option<f64> {
    match name {
        "pi" | "π" => Some(consts::PI),
        "e" => Some(consts::E),
        "tau" | "τ" => Some(consts::TAU),
        _ => None,
    }
}

fn binary(op: char, a: f64, b: Value) -> Result<Value> {
    let n = b.n;
    Value::checked(match op {
        '+' if b.percent => a + a * n,
        '-' if b.percent => a - a * n,
        '+' => a + n,
        '-' => a - n,
        '*' => a * n,
        '/' | '%' if n == 0.0 => return Err("Division by zero".into()),
        '/' => a / n,
        '%' => a % n,
        '^' => a.powf(n),
        '↓' => n * (1.0 - a),
        '↑' => n * (1.0 + a),
        _ => unreachable!(),
    })
}

fn factorial(n: f64) -> Result<f64> {
    if !(0.0..=170.0).contains(&n) || n.fract() != 0.0 {
        return Err("Factorial needs an integer from 0 to 170".into());
    }
    Ok((1..=n as u32).fold(1.0, |p, i| p * f64::from(i)))
}

type Builtin = fn(&[f64]) -> f64;
fn builtin(name: &str) -> Option<(usize, usize, Builtin)> {
    Some(match name {
        "abs" => (1, 1, |a| a[0].abs()),
        "sqrt" => (1, 1, |a| a[0].sqrt()),
        "cbrt" => (1, 1, |a| a[0].cbrt()),
        "exp" => (1, 1, |a| a[0].exp()),
        "ln" => (1, 1, |a| a[0].ln()),
        "log" | "log10" => (1, 2, |a| {
            if a.len() == 1 {
                a[0].log10()
            } else if a[1] <= 0.0 {
                f64::NAN
            } else {
                a[0].log(a[1])
            }
        }),
        "log2" => (1, 1, |a| a[0].log2()),
        "sin" => (1, 1, |a| a[0].sin()),
        "cos" => (1, 1, |a| a[0].cos()),
        "tan" => (1, 1, |a| a[0].tan()),
        "asin" => (1, 1, |a| a[0].asin()),
        "acos" => (1, 1, |a| a[0].acos()),
        "atan" => (1, 1, |a| a[0].atan()),
        "atan2" => (2, 2, |a| a[0].atan2(a[1])),
        "deg" | "degrees" => (1, 1, |a| a[0].to_degrees()),
        "rad" | "radians" => (1, 1, |a| a[0].to_radians()),
        "floor" => (1, 1, |a| a[0].floor()),
        "ceil" => (1, 1, |a| a[0].ceil()),
        "round" => (1, 2, |a| {
            let places = a.get(1).copied().unwrap_or(0.0);
            if places.fract() != 0.0 || places.abs() > 308.0 {
                return f64::NAN;
            }
            let scale = 10f64.powi(places as i32);
            (a[0] * scale).round() / scale
        }),
        "pow" => (2, 2, |a| a[0].powf(a[1])),
        "hypot" => (2, 2, |a| a[0].hypot(a[1])),
        "mod" => (2, 2, |a| a[0] % a[1]),
        "clamp" => (3, 3, |a| {
            if a[1] <= a[2] {
                a[0].clamp(a[1], a[2])
            } else {
                f64::NAN
            }
        }),
        "min" => (1, usize::MAX, |a| {
            a.iter().copied().reduce(f64::min).unwrap()
        }),
        "max" => (1, usize::MAX, |a| {
            a.iter().copied().reduce(f64::max).unwrap()
        }),
        "sum" | "total" => (1, usize::MAX, |a| a.iter().sum()),
        "avg" | "average" | "mean" => (1, usize::MAX, |a| a.iter().sum::<f64>() / a.len() as f64),
        "count" => (1, usize::MAX, |a| a.len() as f64),
        _ => return None,
    })
}

#[derive(Default)]
pub struct Formulas(HashMap<String, Formula>);

struct Formula {
    args: Vec<String>,
    code: Vec<Op>,
    line: usize,
}

pub fn identifier(s: &str) -> bool {
    parser::valid_word(s) && !matches!(s, "of" | "off" | "on" | "mod" | "percent")
}

impl Formulas {
    pub fn insert(&mut self, s: &str, line: usize) -> Result<()> {
        let (header, body) = s
            .split_once('=')
            .ok_or("Expected fn name(x) = expression")?;
        let (name, args) = header
            .trim()
            .strip_suffix(')')
            .and_then(|h| h.split_once('('))
            .ok_or("Invalid function signature")?;
        let name = name.trim().to_lowercase();
        if !identifier(&name) || builtin(&name).is_some() || self.0.contains_key(&name) {
            return Err(format!("Invalid or duplicate function '{name}'"));
        }
        let mut params = Vec::new();
        if !args.trim().is_empty() {
            for arg in args.split(',') {
                let arg = arg.trim().to_lowercase();
                if !identifier(&arg) || params.contains(&arg) || params.len() >= 32 {
                    return Err(format!("Invalid, duplicate or excess parameter '{arg}'"));
                }
                params.push(arg);
            }
        }
        self.0.insert(
            name,
            Formula {
                args: params,
                code: parser::parse(body)?,
                line,
            },
        );
        Ok(())
    }

    fn check_call(&self, name: &str, n: usize) -> Result<()> {
        let (min, max) = if let Some((min, max, _)) = builtin(name) {
            (min, max)
        } else if let Some(f) = self.0.get(name) {
            (f.args.len(), f.args.len())
        } else {
            return Err(format!("Unknown function '{name}'"));
        };
        if !(min..=max).contains(&n) {
            return Err(format!("Wrong number of arguments for {name}"));
        }
        Ok(())
    }

    pub fn validate(&self) -> Result<()> {
        let mut checked = HashSet::new();
        let mut names: Vec<_> = self.0.keys().collect();
        names.sort_by_key(|name| self.0[*name].line);
        for name in names {
            self.visit(name, &mut checked, &mut Vec::new())?;
        }
        Ok(())
    }

    fn visit<'a>(
        &'a self,
        name: &'a str,
        checked: &mut HashSet<&'a str>,
        path: &mut Vec<&'a str>,
    ) -> Result<()> {
        if checked.contains(name) {
            return Ok(());
        }
        let f = &self.0[name];
        if path.contains(&name) || path.len() >= 32 {
            return Err(format!(
                "Line {}: recursive or deeply nested function {name}",
                f.line
            ));
        }
        path.push(name);
        for op in &f.code {
            match op {
                Op::Name(arg) if constant(arg).is_none() && !f.args.contains(arg) => {
                    return Err(format!("Line {}: unknown parameter '{arg}'", f.line));
                }
                Op::Call(callee, n) => {
                    self.check_call(callee, *n)
                        .map_err(|e| format!("Line {}: {e}", f.line))?;
                    if self.0.contains_key(callee) {
                        self.visit(callee, checked, path)?;
                    }
                }
                _ => {}
            }
        }
        path.pop();
        checked.insert(name);
        Ok(())
    }

    pub fn evaluate(&self, s: &str, lookup: &dyn Fn(&str) -> Result<Value>) -> Result<Value> {
        self.run(&parser::parse(s)?, lookup, &mut 20000, 0)
    }

    fn run(
        &self,
        code: &[Op],
        lookup: &dyn Fn(&str) -> Result<Value>,
        budget: &mut usize,
        depth: usize,
    ) -> Result<Value> {
        if depth > 32 || code.len() > *budget {
            return Err("Formula evaluation limit exceeded".into());
        }
        *budget -= code.len();
        let mut stack: Vec<Value> = Vec::new();
        // Only parser-produced programs reach here. Every operator follows its operands.
        for op in code {
            let v = match op {
                Op::Number(n) => Value::checked(*n)?,
                Op::Name(name) => lookup(name)?,
                Op::Negate => {
                    let mut v = stack.pop().unwrap();
                    v.n = -v.n;
                    v
                }
                Op::Percent => Value {
                    n: stack.pop().unwrap().n / 100.0,
                    percent: true,
                },
                Op::Factorial => Value::checked(factorial(stack.pop().unwrap().n)?)?,
                Op::Binary(op) => {
                    let b = stack.pop().unwrap();
                    binary(*op, stack.pop().unwrap().n, b)?
                }
                Op::Call(name, n) => {
                    if *n == 0 && depth == 0 && crate::aggregate(name) {
                        stack.push(lookup(name)?);
                        continue;
                    }
                    self.check_call(name, *n)?;
                    let start = stack.len() - n;
                    let result = if let Some((_, _, apply)) = builtin(name) {
                        let args: Vec<_> = stack[start..].iter().map(|v| v.n).collect();
                        Value::checked(apply(&args))?
                    } else {
                        let f = &self.0[name];
                        self.run(
                            &f.code,
                            &|arg| {
                                if let Some(i) = f.args.iter().position(|a| a == arg) {
                                    Ok(stack[start + i])
                                } else {
                                    Value::checked(constant(arg).ok_or("Unknown parameter")?)
                                }
                            },
                            budget,
                            depth + 1,
                        )?
                    };
                    stack.truncate(start);
                    result
                }
            };
            stack.push(v);
        }
        Ok(stack[0])
    }
}
