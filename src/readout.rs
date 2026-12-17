// Parse the original ECDICT translation without changing punctuation in
// complex phrases. A group is one line, a sense is one selectable part.
use crate::theme::Tone::{self, *};

pub struct Group<'a> {
    pub label: &'a str,
    pub tone: Tone,
    pub parts: Vec<&'a str>,
}

fn part_of_speech(pos: &str) -> Option<(&'static str, Tone)> {
    Some(match pos {
        "n." => ("名词", Gold),
        "pl." => ("复数", Gold),
        "v." => ("动词", Orange),
        "vi." => ("不及物", Orange),
        "vt." => ("及物", Orange),
        "a." | "adj." => ("形容词", Mint),
        "adv." => ("副词", Mint),
        "pron." => ("代词", Lilac),
        "num." => ("数词", Lilac),
        "prep." => ("介词", Lilac),
        "conj." => ("连词", Lilac),
        "art." => ("冠词", Lilac),
        "abbr." => ("缩写", Lilac),
        "int." | "interj." => ("叹词", Lilac),
        _ => return None,
    })
}

fn domain(name: &str) -> &str {
    match name {
        "医" => "医学",
        "计" => "计算机",
        "电" => "电学",
        "化" => "化学",
        "经" => "经贸",
        "法" => "法律",
        "机" => "机械",
        "建" => "建筑",
        "药" => "药学",
        _ => name,
    }
}

fn han(c: char) -> bool {
    ('一'..='鿿').contains(&c)
}

fn classify(line: &str) -> (&str, Tone, &str) {
    if let Some((pos, body)) = line.split_once(char::is_whitespace)
        && pos.len() > 1
        && pos.ends_with('.')
        && pos[..pos.len() - 1].bytes().all(|b| b.is_ascii_lowercase())
        && !body.trim_start().is_empty()
    {
        if let Some((label, tone)) = part_of_speech(pos) {
            return (label, tone, body.trim_start());
        }
    } else if let Some((name, body)) = line.strip_prefix('[').and_then(|s| s.split_once(']'))
        && (1..=3).contains(&name.chars().count())
        && name.chars().all(han)
        && !body.trim_start().is_empty()
    {
        return (domain(name), Blue, body.trim_start());
    } else if [
        "的过去式",
        "的过去分词",
        "的现在分词",
        "的复数",
        "的第三人称",
        "的比较级",
        "的最高级",
    ]
    .iter()
    .any(|s| line.contains(s))
    {
        return ("词形", Lilac, line);
    }
    ("释义", Gold, line)
}

pub fn group(line: &str) -> Group<'_> {
    let (label, tone, body) = classify(line);
    let mut parts = Vec::new();
    let mut start = 0;
    if !body.contains(|c| "()（）[]【】：“”「」。:".contains(c)) {
        for (i, c) in body.match_indices([',', ';', '，', '、', '；']) {
            let rest = &body[i + c.len()..];
            if matches!(c, "," | ";") && !rest.starts_with(' ') {
                continue;
            }
            let tail = rest.trim_start();
            if body[..i].chars().next_back().is_some_and(han)
                && tail.chars().next().is_some_and(han)
            {
                parts.push(&body[start..i]);
                start = body.len() - tail.len();
            }
        }
    }
    parts.push(&body[start..]);
    Group { label, tone, parts }
}
