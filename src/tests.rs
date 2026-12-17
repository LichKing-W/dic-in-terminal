use super::*;
use app::App;
use dictionary::Dictionary;
use ratatui::crossterm::event::{
    KeyCode::{self, *},
    KeyEvent, KeyModifiers,
};
use ratatui::style::{Color, Modifier};
use ratatui::{Terminal, backend::TestBackend, buffer::Buffer, layout::Rect};
use std::path::Path;
use theme::{Palette, Tone};
use ui::View;

const DB: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/data/ecdict.sqlite3");
fn app() -> App {
    App::new(Dictionary::open(Path::new(DB)).unwrap())
}

fn render(app: &mut App, w: u16, h: u16) -> Buffer {
    let mut t = Terminal::new(TestBackend::new(w, h)).unwrap();
    let mut view = View::new(Palette::Rich);
    t.draw(|f| view.draw(f, app)).unwrap();
    t.backend().buffer().clone()
}

fn text(b: &Buffer) -> String {
    // TestBackend reserves a blank cell for the second column of a wide glyph.
    let mut out = String::new();
    let mut skip = false;
    for cell in &b.content {
        if !skip {
            out.push_str(cell.symbol());
            skip = unicode_width::UnicodeWidthStr::width(cell.symbol()) == 2;
        } else {
            skip = false;
        }
    }
    out
}
fn key(a: &mut App, c: KeyCode) -> bool {
    a.handle(KeyEvent::new(c, KeyModifiers::NONE)).unwrap()
}
fn type_in(a: &mut App, s: &str) {
    for c in s.chars() {
        assert!(key(a, Char(c)));
    }
}

#[test]
fn search_all_kinds_of_terms() {
    let db = Dictionary::open(Path::new(DB)).unwrap();
    for (q, w) in [
        ("APPle", "apple"),
        ("  Look    up ", "look up"),
        ("don’t", "don't"),
        ("state-of-the-art", "state-of-the-art"),
        ("serendipity", "serendipity"),
        ("zebra", "zebra"),
        (
            "pneumonoultramicroscopicsilicovolcanoconiosis",
            "pneumonoultramicroscopicsilicovolcanoconiosis",
        ),
    ] {
        assert_eq!(db.search(q).unwrap()[0], w);
        assert!(!db.lookup(w).unwrap().meaning.is_empty());
    }
    assert!(db.lookup("look up").unwrap().phonetic.is_empty());
    assert_eq!(db.lookup("apple").unwrap().examples.len(), 2);
    assert!(db.lookup("entropy").unwrap().examples.is_empty());
    for q in ["_", "%", "!", "' OR 1=1"] {
        for result in db.search(q).unwrap() {
            assert!(result.starts_with(q));
        }
    }
}
#[test]
#[ignore = "full offline dictionary scan"]
fn every_headword() {
    let db = Dictionary::open(Path::new(DB)).unwrap();
    let conn =
        rusqlite::Connection::open_with_flags(DB, rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY)
            .unwrap();
    let mut stmt = conn.prepare("SELECT word FROM entries").unwrap();
    let mut count = 0;
    for row in stmt.query_map([], |r| r.get::<_, String>(0)).unwrap() {
        let word = row.unwrap();
        assert_eq!(db.search(&word).unwrap().first(), Some(&word));
        let e = db.lookup(&word).unwrap();
        assert_eq!(e.word, word);
        assert!(!e.meaning.is_empty());
        let layout = ui::layout::Layout::new(&e, 21, 4);
        assert!(!layout.targets.is_empty());
        count += 1;
    }
    println!("Verified {count} entries");
}

#[test]
fn cassette_to_tracks_and_back() {
    let mut a = app();
    let b = render(&mut a, 80, 24);
    let s = text(&b);
    for label in [
        "D I C",
        "英汉词典",
        "EN → ZH",
        "READY",
        "C-60",
        "TYPE I",
        "STEREO",
        "输入英文单词或短语",
    ] {
        assert!(s.contains(label), "{label}");
    }
    assert_eq!(b[(0, 0)].bg, Color::Indexed(234));
    for (x, color) in [
        (2, 203),
        (9, 230),
        (48, 203),
        (51, 209),
        (54, 221),
        (57, 79),
    ] {
        assert_eq!(b[(x, 1)].bg, Color::Indexed(color));
    }
    type_in(&mut a, "terminal");
    let b = render(&mut a, 80, 24);
    let s = text(&b);
    for label in [
        "匹配  01 / 12",
        "候选词  /  TRACKS",
        "▶01 terminal",
        "义项 01/13",
        "终端机 · 终点",
        "例句",
        "Open a terminal",
    ] {
        assert!(s.contains(label), "{label}");
    }
    assert!(!s.contains("C-60"));
    assert_eq!(b[(2, 7)].bg, Color::Indexed(221));
    assert_eq!(b[(36, 7)].fg, Color::Indexed(221));
    key(&mut a, Down);
    let second = text(&render(&mut a, 80, 24));
    assert!(second.contains("预览  02 / 12"));
    assert!(second.contains("▶02 terminally"));
    assert!(s.find('◆') < second.find('◆'));
    key(&mut a, Up);
    key(&mut a, Up);
    assert_eq!(a.selected, 11);
    key(&mut a, Down);
    assert_eq!(a.selected, 0);
    ctrl(&mut a, 'u');
    assert!(text(&render(&mut a, 80, 24)).contains("READY"));
    type_in(&mut a, "zzzzzzzzzz");
    assert!(text(&render(&mut a, 80, 24)).contains("NO MATCH"));
    assert!(!key(&mut a, Esc));
}

fn ctrl(a: &mut App, c: char) -> bool {
    a.handle(KeyEvent::new(Char(c), KeyModifiers::CONTROL))
        .unwrap()
}

#[test]
fn confirm_replaces_but_tab_continues() {
    let mut a = app();
    type_in(&mut a, "appl");
    key(&mut a, Down);
    let choice = a.results[1].clone();
    key(&mut a, Enter);
    assert_eq!(a.query, choice);
    key(&mut a, F(2));
    type_in(&mut a, "apple");
    assert_eq!(a.query, "apple");
    key(&mut a, Tab);
    type_in(&mut a, " pie");
    assert_eq!(a.entry.as_ref().unwrap().word, "apple pie");
    key(&mut a, Enter);
    key(&mut a, Left);
    key(&mut a, Backspace);
    assert_eq!(a.query, "apple pe");
    key(&mut a, Char('i'));
    assert_eq!(a.query, "apple pie");
    ctrl(&mut a, 'a');
    key(&mut a, Delete);
    assert_eq!(a.query, "pple pie");
    ctrl(&mut a, 'l');
    type_in(&mut a, "don’t");
    key(&mut a, Left);
    key(&mut a, Backspace);
    assert_eq!(a.query, "dont");
    key(&mut a, Home);
    key(&mut a, Right);
    assert_eq!(a.cursor, 1);
    key(&mut a, End);
    assert_eq!(a.cursor, 4);
    assert!(!ctrl(&mut a, 'd'));
}

#[test]
fn preserves_complex_definitions() {
    let g = readout::group("n. 梦, 愿望；梦想");
    assert_eq!(
        (g.label, g.tone, g.parts),
        ("名词", Tone::Gold, vec!["梦", "愿望", "梦想"])
    );
    assert_eq!(readout::group("vi. 做梦").label, "不及物");
    assert_eq!(readout::group("[计] 休眠").label, "计算机");
    assert_eq!(
        readout::group("[罕见用法] (甲, 乙)").parts,
        vec!["[罕见用法] (甲, 乙)"]
    );
    assert_eq!(readout::group("run的过去式").label, "词形");
}

#[test]
fn sense_jump_and_examples() {
    let mut a = app();
    type_in(&mut a, "terminal");
    key(&mut a, F(2));
    let s = text(&render(&mut a, 80, 24));
    assert!(s.contains("义项 02/13"));
    a.handle(KeyEvent::new(F(2), KeyModifiers::SHIFT)).unwrap();
    assert!(text(&render(&mut a, 80, 24)).contains("义项 01/13"));
    key(&mut a, F(14));
    let b = render(&mut a, 80, 24);
    assert!(text(&b).contains("义项 13/13"));
    assert_eq!(b[(26, 5)].bg, Color::Indexed(111));
    render(&mut a, 60, 12);
    key(&mut a, F(3));
    let page = text(&render(&mut a, 60, 12));
    assert!(page.contains(" B "));
    assert!(a.reader.scroll > 0);
    key(&mut a, F(3));
    render(&mut a, 60, 12);
    assert_eq!(a.reader.scroll, 0);
    key(&mut a, PageDown);
    render(&mut a, 60, 12);
    assert!(a.reader.scroll > 0);
    key(&mut a, PageUp);
    assert_eq!(a.reader.scroll, 0);
}

#[test]
fn resize_and_monochrome() {
    let mut a = app();
    type_in(&mut a, "run");
    let mut view = View::new(Palette::Mono);
    let mut term = Terminal::new(TestBackend::new(160, 50)).unwrap();
    for (w, h) in [
        (160, 50),
        (80, 24),
        (60, 18),
        (58, 10),
        (57, 10),
        (40, 12),
        (24, 8),
        (20, 7),
        (1, 1),
        (0, 0),
        (80, 24),
    ] {
        term.backend_mut().resize(w, h);
        term.resize(Rect::new(0, 0, w, h)).unwrap();
        term.draw(|f| view.draw(f, &mut a)).unwrap();
        let b = term.backend().buffer();
        let s = text(b);
        assert_eq!(s.contains("TRACKS"), w >= 58);
        if w >= 24 {
            assert!(s.contains("Esc"));
            assert!(
                b.content
                    .iter()
                    .any(|c| c.modifier.contains(Modifier::REVERSED))
            );
            assert!(
                b.content
                    .iter()
                    .any(|c| c.modifier.contains(Modifier::UNDERLINED))
            );
        }
    }
}

#[test]
fn prefix_and_entry_cache() {
    let mut a = app();
    type_in(&mut a, "app");
    let results = a.results.clone();
    let entry = a.entry.clone().unwrap();
    type_in(&mut a, "l");
    key(&mut a, Backspace);
    assert!(std::rc::Rc::ptr_eq(&results, &a.results));
    assert!(std::rc::Rc::ptr_eq(&entry, a.entry.as_ref().unwrap()));
}
