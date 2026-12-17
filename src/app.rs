use crate::dictionary::{Dictionary, Entry};
use lru::LruCache;
use ratatui::crossterm::event::{KeyCode::*, KeyEvent, KeyModifiers};
use rusqlite::Result;
use std::rc::Rc;

#[derive(Clone, Copy)]
pub enum Jump {
    Sense,
    Examples,
}

#[derive(Default)]
pub struct Reader {
    pub focus: isize,
    pub scroll: usize,
    pub page: usize,
    pub jump: Option<Jump>,
}

pub struct App {
    db: Dictionary,
    prefixes: LruCache<String, Rc<Vec<String>>>,
    entries: LruCache<String, Rc<Entry>>,
    pub query: String,
    // Byte offset, always on a UTF-8 character boundary.
    pub cursor: usize,
    pub results: Rc<Vec<String>>,
    pub selected: usize,
    pub entry: Option<Rc<Entry>>,
    pub reader: Reader,
    confirmed: bool,
}

impl App {
    pub fn new(db: Dictionary) -> Self {
        Self {
            db,
            prefixes: LruCache::new(96.try_into().unwrap()),
            entries: LruCache::new(96.try_into().unwrap()),
            query: String::new(),
            cursor: 0,
            results: Rc::default(),
            selected: 0,
            entry: None,
            reader: Reader::default(),
            confirmed: false,
        }
    }

    fn preview(&mut self) -> Result<()> {
        self.reader = Reader::default();
        self.entry = match self.results.get(self.selected) {
            Some(word) => Some(
                self.entries
                    .try_get_or_insert(word.clone(), || self.db.lookup(word).map(Rc::new))?
                    .clone(),
            ),
            None => None,
        };
        Ok(())
    }

    fn search(&mut self) -> Result<()> {
        self.results = self
            .prefixes
            .try_get_or_insert(self.query.clone(), || {
                self.db.search(&self.query).map(Rc::new)
            })?
            .clone();
        self.selected = 0;
        self.preview()
    }

    fn previous(&self) -> usize {
        self.query[..self.cursor]
            .char_indices()
            .next_back()
            .map_or(0, |(i, _)| i)
    }

    fn next(&self) -> usize {
        self.cursor
            + self.query[self.cursor..]
                .chars()
                .next()
                .map_or(0, char::len_utf8)
    }

    pub fn handle(&mut self, key: KeyEvent) -> Result<bool> {
        let ctrl = key.modifiers.contains(KeyModifiers::CONTROL);
        let count = self.results.len();
        let reader = &mut self.reader;
        // Navigation preserves Enter's pending replacement until the next edit.
        match key.code {
            Esc => return Ok(false),
            Char('d' | 'c') if ctrl => return Ok(false),
            Up | Down if count > 0 => {
                let step = if key.code == Down { 1 } else { count - 1 };
                self.selected = (self.selected + step) % count;
                self.preview()?;
                return Ok(true);
            }
            F(2) | F(14) if count > 0 => {
                let backwards = key.code == F(14) || key.modifiers.contains(KeyModifiers::SHIFT);
                reader.focus += if backwards { -1 } else { 1 };
                reader.jump = Some(Jump::Sense);
                return Ok(true);
            }
            F(3) if self.entry.as_ref().is_some_and(|e| !e.examples.is_empty()) => {
                reader.jump = Some(Jump::Examples);
                return Ok(true);
            }
            PageUp | PageDown => {
                reader.scroll = if key.code == PageUp {
                    reader.scroll.saturating_sub(reader.page)
                } else {
                    reader.scroll.saturating_add(reader.page)
                };
                return Ok(true);
            }
            _ => (),
        }

        let replace = std::mem::take(&mut self.confirmed);
        let previous = self.query.clone();
        match key.code {
            Enter | Tab if count > 0 => {
                self.query.clone_from(&self.results[self.selected]);
                self.cursor = self.query.len();
                self.confirmed = key.code == Enter;
            }
            Char('u' | 'l') if ctrl => {
                self.query.clear();
                self.cursor = 0;
            }
            Backspace if self.cursor > 0 => {
                let start = self.previous();
                self.query.drain(start..self.cursor);
                self.cursor = start;
            }
            Delete if self.cursor < self.query.len() => {
                self.query.remove(self.cursor);
            }
            Left => self.cursor = self.previous(),
            Right => self.cursor = self.next(),
            Home => self.cursor = 0,
            End => self.cursor = self.query.len(),
            Char('a') if ctrl => self.cursor = 0,
            Char('e') if ctrl => self.cursor = self.query.len(),
            Char(c) if !ctrl && !c.is_control() => {
                if replace {
                    self.query.clear();
                    self.cursor = 0;
                }
                self.query.insert(self.cursor, c);
                self.cursor += c.len_utf8();
            }
            _ => (),
        }
        if self.query != previous {
            self.search()?;
        }
        Ok(true)
    }
}
