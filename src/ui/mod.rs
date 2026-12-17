mod definition;
mod footer;
mod header;
pub(crate) mod layout;
mod standby;

use crate::{
    app::{App, Jump, Reader},
    dictionary::normalize,
    theme::{
        Paint::{self, *},
        Palette, STRIPES,
        Tone::*,
    },
};
use layout::{Layout, Piece, fit};
use lru::LruCache;
use ratatui::{Frame, buffer::Buffer};
use unicode_width::{UnicodeWidthChar, UnicodeWidthStr};

pub struct View {
    palette: Palette,
    cache: LruCache<(String, usize, usize), Layout>,
}

// Horizontal coordinates are relative to the centered tape label.
struct Canvas<'a> {
    b: &'a mut Buffer,
    palette: Palette,
    left: usize,
    size: usize,
}

impl Canvas<'_> {
    fn put(&mut self, y: usize, x: usize, s: &str, paint: Paint) {
        if x >= self.size || y >= self.b.area.height as usize {
            return;
        }
        self.b.set_stringn(
            (self.left + x) as u16,
            y as u16,
            s,
            self.size - x,
            self.palette.style(paint),
        );
    }

    fn clipped(&mut self, y: usize, x: usize, s: &str, paint: Paint, width: usize) {
        if width == 0 {
            return;
        }
        if s.width() > width {
            self.put(y, x, &format!("{}…", fit(s, width - 1)), paint);
        } else {
            self.put(y, x, s, paint);
        }
    }
}

impl View {
    pub fn new(palette: Palette) -> Self {
        Self {
            palette,
            cache: LruCache::new(64.try_into().unwrap()),
        }
    }

    pub fn draw(&mut self, frame: &mut Frame, app: &mut App) {
        let r = frame.area();
        if r.is_empty() {
            return;
        }
        let (cols, height) = (r.width as usize, r.height as usize);
        let size = cols.saturating_sub(if cols >= 40 { 4 } else { 2 }).min(112);
        let left = (cols - size) / 2;
        let b = frame.buffer_mut();
        b.set_style(r, self.palette.style(Base));
        let mut c = Canvas {
            b,
            palette: self.palette,
            left,
            size,
        };
        if height < 8 || cols < 24 {
            c.put(0, 0, "请放大终端  Esc 退出", Base);
            app.reader.scroll = 0;
            app.reader.page = 1;
            return;
        }
        let wide = cols >= 58;
        let top = usize::from(height >= 18);
        let field = top + 1 + top;
        let header = field + 1 + top;
        let body = header + if height >= 13 { 2 } else { 1 };
        let footer = height - 1 - top;
        let bottom = footer - top;
        c.label(wide, app.selected, app.results.len());
        let cursor = c.query(field, app);
        let mut paged = false;
        let mut senses = false;
        let mut examples = false;
        if let Some(e) = &app.entry {
            let x = if wide {
                c.tracks(header, body, bottom, app)
            } else {
                0
            };
            let columns = size - x;
            let start = header + if bottom - header >= 9 { 2 } else { 1 };
            let page = bottom - start;
            let layout = self
                .cache
                .get_or_insert((e.word.clone(), columns - 1, page), || {
                    Layout::new(e, columns - 1, page)
                });
            examples = !e.examples.is_empty();
            senses = layout.targets.len() > 1;
            paged = layout.rows.len() > page;
            app.reader.page = page;
            c.entry(header, start, x, e, layout, &mut app.reader);
        } else {
            c.standby(header, footer, app.query.trim().is_empty());
            app.reader.page = bottom - body;
        }
        c.controls(footer, paged, senses, examples);
        frame.set_cursor_position(((left + cursor) as u16, field as u16));
    }
}
