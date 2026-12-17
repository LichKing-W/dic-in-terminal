use crate::{
    dictionary::Entry,
    readout::group,
    theme::{
        Paint::{self, *},
        Tone::{self, *},
    },
};
use std::ops::Range;
use unicode_width::{UnicodeWidthChar, UnicodeWidthStr};

pub fn fit(s: &str, width: usize) -> &str {
    let mut used = 0;
    for (i, c) in s.char_indices() {
        used += c.width().unwrap_or_default();
        if used > width {
            return &s[..i];
        }
    }
    s
}

fn wrap(mut s: &str, width: usize) -> Vec<&str> {
    let mut lines = Vec::new();
    while !s.is_empty() {
        let mut part = fit(s, width);
        if part.is_empty() {
            part = &s[..s.chars().next().unwrap().len_utf8()];
        }
        if let Some(next) = s[part.len()..].chars().next()
            && !next.is_whitespace()
        {
            if let Some(i) = part.rfind(' ')
                && i > 0
                && part[..i].chars().count() >= part.chars().count() / 2
            {
                part = &part[..i];
            } else if ",.;，。；、）".contains(next)
                && let Some((i, _)) = part.char_indices().next_back()
                && i > 0
            {
                part = &part[..i];
            }
        }
        lines.push(part.trim_end());
        s = s[part.len()..].trim_start();
    }
    lines
}

pub enum Piece {
    Text(String, Paint),
    Sense(String, usize),
}
type Row = Vec<Piece>;
fn text(s: impl Into<String>, color: Paint) -> Piece {
    Piece::Text(s.into(), color)
}

pub struct Layout {
    pub rows: Vec<Row>,
    pub targets: Vec<(Tone, usize)>,
    pub examples_start: usize,
}

impl Layout {
    pub fn new(e: &Entry, columns: usize, page: usize) -> Self {
        let meaning = e.meaning.replace('\t', " ");
        let groups: Vec<_> = meaning
            .lines()
            .filter(|line| !line.is_empty())
            .map(group)
            .collect();
        let gutter = groups.iter().map(|g| g.label.width()).max().unwrap_or(4) + 2;
        let indent = gutter + 2;
        let available = columns - indent;
        let mut rows = Vec::new();
        let mut starts = Vec::new();
        let mut targets = Vec::new();
        for g in groups {
            if !rows.is_empty() {
                starts.push(rows.len());
            }
            let pad = gutter - g.label.width();
            let badge = format!(
                "{}{}{}",
                " ".repeat(pad / 2),
                g.label,
                " ".repeat(pad - pad / 2)
            );
            let mut row = vec![text(badge, Badge(g.tone)), text("  ", Base)];
            let mut used = 0;
            for part in g.parts {
                if used > 0 && used + 3 + part.width() > available {
                    rows.push(row);
                    row = vec![text(" ".repeat(indent), Base)];
                    used = 0;
                }
                if used > 0 {
                    row.push(text(" · ", Quiet));
                    used += 3;
                }
                let number = targets.len();
                targets.push((g.tone, rows.len()));
                for (i, line) in wrap(part, available).into_iter().enumerate() {
                    if i != 0 {
                        rows.push(row);
                        row = vec![text(" ".repeat(indent), Base)];
                        used = 0;
                    }
                    row.push(Piece::Sense(line.to_owned(), number));
                    used += line.width();
                }
            }
            rows.push(row);
        }
        let mut examples = example_rows(e, columns);
        if rows.len() + examples.len() >= page {
            examples.retain(|r| !r.is_empty());
        }
        // Reserve one row for the B-side separator before spacing out groups.
        if rows.len() + examples.len() + starts.len() + usize::from(!examples.is_empty()) <= page {
            for (_, line) in &mut targets {
                *line += starts.partition_point(|&start| start <= *line);
            }
            for i in starts.into_iter().rev() {
                rows.insert(i, Vec::new());
            }
        }
        if !examples.is_empty() && rows.len() + examples.len() != page {
            rows.push(Vec::new());
        }
        let examples_start = rows.len();
        rows.extend(examples);
        Self {
            rows,
            targets,
            examples_start,
        }
    }
}

// Work in character positions while normalizing curly apostrophes. Preserve
// the original byte ranges so a wrapped phrase can be highlighted on both lines.
fn matches(english: &str, word: &str) -> Vec<Range<usize>> {
    if word.is_empty() {
        return Vec::new();
    }
    let chars: Vec<_> = english.char_indices().collect();
    let letters: Vec<_> = word.chars().collect();
    let boundary = |i: usize| {
        chars
            .get(i)
            .is_none_or(|&(_, c)| !c.is_alphanumeric() && c != '_')
    };
    let mut ranges = Vec::new();
    let mut next_start = 0;
    for (i, window) in chars.windows(letters.len()).enumerate() {
        let end = i + letters.len();
        if i < next_start || (i > 0 && !boundary(i - 1)) || !boundary(end) {
            continue;
        }
        if window.iter().zip(&letters).all(|(&(_, c), &letter)| {
            let c = if c == '’' { '\'' } else { c };
            c.eq_ignore_ascii_case(&letter)
        }) {
            ranges.push(chars[i].0..chars.get(end).map_or(english.len(), |p| p.0));
            next_start = end;
        }
    }
    ranges
}

fn example_rows(e: &Entry, columns: usize) -> Vec<Row> {
    if e.examples.is_empty() {
        return Vec::new();
    }
    let mut rows = vec![vec![
        text(" B ", Badge(Mint)),
        text("  例句  ", Teal),
        text("─".repeat(columns - 11), Rule),
    ]];
    for (i, (english, chinese)) in e.examples.iter().enumerate() {
        if i != 0 {
            rows.push(Vec::new());
        }
        let hits = matches(english, &e.word);
        let mut offset = 0;
        for (n, line) in wrap(english, columns - 4).into_iter().enumerate() {
            let mut row = vec![if n == 0 {
                text(format!("{:02}  ", i + 1), Teal)
            } else {
                text("  │ ", Teal)
            }];
            offset += english[offset..].find(line).unwrap();
            let mut last = 0;
            for hit in &hits {
                let start = hit.start.saturating_sub(offset);
                let end = hit.end.saturating_sub(offset).min(line.len());
                if start < end {
                    row.push(text(&line[last..start], White));
                    row.push(text(&line[start..end], Teal));
                    last = end;
                }
            }
            row.push(text(&line[last..], White));
            rows.push(row);
            offset += line.len();
        }
        for line in wrap(chinese, columns - 4) {
            rows.push(vec![text("  │ ", Rule), text(line, Base)]);
        }
    }
    rows
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn phrase_highlights_do_not_overlap() {
        assert_eq!(matches("ha ha ha", "ha ha"), vec![0..5]);
        assert_eq!(matches("It’s late.", "it's"), vec![0..6]);
        assert!(matches("late", "").is_empty());
    }

    #[test]
    fn wrapped_phrase_keeps_both_highlights() {
        let entry = Entry {
            word: "apple pie".into(),
            phonetic: String::new(),
            meaning: "苹果馅饼".into(),
            examples: vec![(
                "I ate an apple pie today.".into(),
                "我吃了苹果馅饼。".into(),
            )],
        };
        let rows = example_rows(&entry, 18);
        let highlighted: Vec<_> = rows
            .iter()
            .enumerate()
            .flat_map(|(line, row)| {
                row.iter().filter_map(move |piece| match piece {
                    Piece::Text(s, Teal) if s == "apple" || s == "pie" => Some((line, s.as_str())),
                    _ => None,
                })
            })
            .collect();
        assert_eq!(highlighted, [(1, "apple"), (2, "pie")]);
    }
}
