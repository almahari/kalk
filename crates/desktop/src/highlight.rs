use eframe::egui::{
    Color32, FontId,
    text::{LayoutJob, TextFormat},
};
use std::collections::HashSet;

pub fn layout(
    text: &str,
    answers: &[Result<String, String>],
    font: &FontId,
    ink: Color32,
    dark: bool,
    width: f32,
) -> LayoutJob {
    let [heading, keyword, variable, comment] = if dark {
        [
            [255, 193, 115],
            [211, 161, 255],
            [90, 222, 201],
            [157, 166, 189],
        ]
    } else {
        [
            [153, 77, 10],
            [122, 53, 175],
            [0, 111, 104],
            [101, 110, 132],
        ]
    }
    .map(|[r, g, b]| Color32::from_rgb(r, g, b));
    let mut job = LayoutJob::default();
    job.wrap.max_width = width;
    let mut paint = |s: &str, color| {
        if !s.is_empty() || text.is_empty() {
            job.append(
                s,
                0.,
                TextFormat {
                    font_id: font.clone(),
                    color,
                    line_height: Some(font.size * 1.96),
                    ..Default::default()
                },
            );
        }
    };
    let mut names = HashSet::<String>::new();
    let mut blocks = kalk_engine::table_blocks(text).into_iter().peekable();
    let word = |c: char| c.is_alphabetic() || c.is_ascii_digit() || c == '_';
    for (i, line) in text.split('\n').enumerate() {
        if i > 0 {
            paint("\n", ink);
        }
        if let Some(&(start, end)) = blocks.peek()
            && i >= start
        {
            if i == start {
                names.insert(line.trim()[1..].to_lowercase());
            }
            if i == end {
                blocks.next();
            }
            paint(
                line,
                if i == start || i == end {
                    heading
                } else if i == start + 1 {
                    keyword
                } else {
                    ink
                },
            );
            continue;
        }
        if line.trim_start().starts_with('#') {
            paint(line, heading);
            continue;
        }
        if line.trim_start().starts_with(';') || line.trim_start().starts_with("//") {
            paint(line, comment);
            continue;
        }
        let end = line
            .find('#')
            .into_iter()
            .chain(line.find("//"))
            .min()
            .unwrap_or(line.len());
        let (code, tail) = line.split_at(end);
        let mut rest = code;
        if let Some((lhs, rhs)) = code.split_once('=') {
            let key = lhs
                .split_whitespace()
                .collect::<Vec<_>>()
                .join(" ")
                .to_lowercase();
            if !key.is_empty() {
                names.insert(key);
            }
            paint(lhs, variable);
            paint("=", ink);
            rest = rhs;
        } else if answers
            .get(i)
            .is_some_and(|a| matches!(a,Ok(s) if s.is_empty()))
        {
            paint(code, heading);
            rest = "";
        }
        while !rest.is_empty() {
            let prefix = rest.find(word).unwrap_or(rest.len());
            if prefix > 0 {
                paint(&rest[..prefix], ink);
                rest = &rest[prefix..];
                continue;
            }
            let len = rest.find(|c| !word(c)).unwrap_or(rest.len());
            let first = rest[..len].to_lowercase();
            let mut key = first.clone();
            let mut n = len;
            let mut matched = None;
            // Match multiword names longest first, preserving original whitespace.
            for _ in 0..12 {
                let suffix = &rest[n..];
                let next = suffix.trim_start();
                if names.contains(&key) && !next.starts_with('(') {
                    matched = Some(n);
                }
                if next.len() == suffix.len() || !next.starts_with(word) {
                    break;
                }
                let size = next.find(|c| !word(c)).unwrap_or(next.len());
                key.push(' ');
                key.push_str(&next[..size].to_lowercase());
                n = rest.len() - next.len() + size;
            }
            let (count, color) = if let Some(size) = matched {
                (size, variable)
            } else if rest[len..].trim_start().starts_with('(')
                || matches!(
                    first.as_str(),
                    "in" | "to"
                        | "as"
                        | "of"
                        | "off"
                        | "on"
                        | "percent"
                        | "mod"
                        | "ans"
                        | "prev"
                        | "previous"
                        | "last"
                        | "total"
                        | "sum"
                        | "average"
                        | "avg"
                        | "mean"
                        | "min"
                        | "max"
                        | "count"
                        | "today"
                        | "tomorrow"
                        | "yesterday"
                        | "now"
                        | "time"
                        | "next"
                        | "ago"
                        | "at"
                        | "from"
                        | "pi"
                        | "e"
                )
            {
                (len, keyword)
            } else {
                (len, ink)
            };
            paint(&rest[..count], color);
            rest = &rest[count..];
        }
        paint(tail, comment);
    }
    job
}

#[test]
fn colors_preserve_text_and_names() {
    let input = "Budget\nHourly rate = 42\n20% of HOURLY  rate # test\n# Δ\n";
    for dark in [true, false] {
        let job = layout(
            input,
            &[Ok(String::new())],
            &FontId::monospace(16.),
            Color32::GRAY,
            dark,
            400.,
        );
        assert_eq!(job.text, input);
        let color = |s: &str| {
            job.sections
                .iter()
                .find(|span| job.text[span.byte_range.clone()].trim() == s)
                .unwrap()
                .format
                .color
        };
        assert_eq!(color("Hourly rate"), color("HOURLY  rate"));
        assert_eq!(color("Budget"), color("# Δ"));
        assert_ne!(color("Budget"), color("of"));
        assert_ne!(color("Hourly rate"), color("of"));
        assert_ne!(color("Hourly rate"), color("Budget"));
    }
}
