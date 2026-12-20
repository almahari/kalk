use crate::Result;

#[derive(Debug)]
pub enum Op {
    Number(f64),
    Name(String),
    Call(String, usize),
    Negate,
    Percent,
    Factorial,
    Binary(char),
}

#[derive(Clone, PartialEq)]
enum Token {
    Number(f64),
    Word(String),
    Symbol(char),
    End,
}

pub fn word_start(c: char) -> bool {
    c.is_alphabetic() || c == '_'
}

pub fn word_char(c: char) -> bool {
    word_start(c) || c.is_ascii_digit()
}

pub fn valid_word(s: &str) -> bool {
    s.starts_with(word_start) && s.chars().all(word_char)
}

fn number(input: &str) -> Result<(f64, usize)> {
    let bytes = input.as_bytes();
    let mut i = 0;
    let digit = |i: usize| bytes.get(i).is_some_and(u8::is_ascii_digit);
    while digit(i) || (bytes.get(i) == Some(&b'_') && digit(i + 1)) {
        i += 1;
    }
    if bytes.get(i) == Some(&b'.') {
        i += 1;
        while digit(i) {
            i += 1;
        }
    }
    if matches!(bytes.get(i), Some(b'e' | b'E')) {
        i += 1;
        if matches!(bytes.get(i), Some(b'+' | b'-')) {
            i += 1;
        }
        while digit(i) {
            i += 1;
        }
    }
    let value = input[..i]
        .replace('_', "")
        .parse::<f64>()
        .map_err(|_| "Invalid number")?;
    Ok((value, i))
}

fn tokenize(mut s: &str) -> Result<Vec<Token>> {
    let mut tokens = Vec::new();
    while let Some(c) = s.chars().next() {
        if tokens.len() >= 512 {
            return Err("Expression too long".into());
        }
        if c.is_ascii_digit() || c == '.' {
            let (value, len) = number(s)?;
            tokens.push(Token::Number(value));
            s = &s[len..];
        } else if word_start(c) {
            let len = s.find(|c| !word_char(c)).unwrap_or(s.len());
            let word = s[..len].to_lowercase();
            tokens.push(if word == "percent" {
                Token::Symbol('%')
            } else {
                Token::Word(word)
            });
            s = &s[len..];
        } else {
            s = &s[c.len_utf8()..];
            if c.is_whitespace() {
                continue;
            }
            tokens.push(Token::Symbol(match c {
                '×' | '·' => '*',
                '÷' => '/',
                '−' => '-',
                '*' if s.starts_with('*') => {
                    s = &s[1..];
                    '^'
                }
                _ => c,
            }));
        }
    }
    tokens.push(Token::End);
    Ok(tokens)
}

// Emit a stack program so long left-associated chains have constant evaluation depth.
pub fn parse(s: &str) -> Result<Vec<Op>> {
    let mut parser = Parser {
        tokens: tokenize(s)?,
        index: 0,
        code: Vec::new(),
    };
    parser.expression(0, 0)?;
    if parser.peek() != &Token::End {
        return Err("Expected an operator".into());
    }
    Ok(parser.code)
}

struct Parser {
    tokens: Vec<Token>,
    index: usize,
    code: Vec<Op>,
}

impl Parser {
    fn peek(&self) -> &Token {
        &self.tokens[self.index]
    }

    fn take(&mut self, c: char) -> bool {
        if self.peek() != &Token::Symbol(c) {
            return false;
        }
        self.index += 1;
        true
    }

    fn close(&mut self) -> Result<()> {
        if self.take(')') {
            Ok(())
        } else {
            Err("Expected ')'".into())
        }
    }

    fn expression(&mut self, min: u8, depth: usize) -> Result<()> {
        if depth > 48 {
            return Err("Expression nested too deeply".into());
        }
        let first = self.peek().clone();
        self.index += 1;
        match first {
            Token::Number(n) => self.code.push(Op::Number(n)),
            Token::Symbol('(') => {
                self.expression(0, depth + 1)?;
                self.close()?;
            }
            Token::Symbol(sign @ ('-' | '+')) => {
                self.expression(6, depth + 1)?;
                if sign == '-' {
                    self.code.push(Op::Negate);
                }
            }
            Token::Word(mut name) => {
                if self.take('(') {
                    let mut argc = 0;
                    if !self.take(')') {
                        loop {
                            self.expression(0, depth + 1)?;
                            argc += 1;
                            if !self.take(',') {
                                break;
                            }
                        }
                        self.close()?;
                    }
                    self.code.push(Op::Call(name, argc));
                } else {
                    while let Token::Word(next) = self.peek() {
                        if matches!(next.as_str(), "of" | "off" | "on" | "mod") {
                            break;
                        }
                        name.push(' ');
                        name.push_str(next);
                        self.index += 1;
                    }
                    self.code.push(Op::Name(name));
                }
            }
            _ => return Err("Expected a number, name or '('".into()),
        }
        loop {
            if self.take('%') {
                self.code.push(Op::Percent);
                continue;
            }
            if self.take('!') {
                self.code.push(Op::Factorial);
                continue;
            }
            let (op, left, right) = match self.peek() {
                Token::Symbol(c @ ('+' | '-')) => (*c, 1, 2),
                Token::Symbol(c @ ('*' | '/')) => (*c, 3, 4),
                Token::Word(w) if w == "mod" => ('%', 3, 4),
                Token::Word(w) if w == "of" => ('*', 5, 6),
                Token::Word(w) if w == "off" => ('↓', 5, 6),
                Token::Word(w) if w == "on" => ('↑', 5, 6),
                Token::Symbol('^') => ('^', 7, 7),
                _ => break,
            };
            if left < min {
                break;
            }
            self.index += 1;
            self.expression(right, depth + 1)?;
            self.code.push(Op::Binary(op));
        }
        Ok(())
    }
}
