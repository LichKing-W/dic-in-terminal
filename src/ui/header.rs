use super::*;

impl Canvas<'_> {
    pub(super) fn label(&mut self, wide: bool, selected: usize, count: usize) {
        let y = usize::from(self.b.area.height >= 18);
        let size = self.size;
        self.put(y, 0, " D I C ", Badge(Red));
        self.put(y, 7, &" ".repeat(size - 7), Label);
        self.put(y, 7, "  英汉词典", Label);
        let stripe = if wide {
            3
        } else if size >= 29 {
            2
        } else {
            1
        };
        let end = if wide { size - 18 } else { size };
        if end >= 29 + 4 * stripe {
            self.put(y, 20, "EN → ZH", Label);
        }
        if wide {
            let tick = if count == 0 {
                5
            } else {
                (11.0 * selected as f32 / (count - 1).max(1) as f32).round_ties_even() as usize
            };
            self.put(y, size - 18, " ◉ ──────────── ◉ ", Input);
            self.put(y, size - 15 + tick, "◆", Pointer);
        }
        for (i, tone) in STRIPES.into_iter().enumerate() {
            self.put(y, end - (4 - i) * stripe, &" ".repeat(stripe), Badge(tone));
        }
    }

    pub(super) fn query(&mut self, y: usize, app: &App) -> usize {
        let count = app.results.len();
        let status = if count == 0 {
            if app.query.trim().is_empty() {
                "READY".to_owned()
            } else {
                "NO MATCH".to_owned()
            }
        } else {
            let prefix = if self.size < 54 {
                ""
            } else if app.results[app.selected].to_lowercase()
                == normalize(&app.query).to_lowercase()
            {
                "匹配  "
            } else {
                "预览  "
            };
            format!("{prefix}{:02} / {count:02}", app.selected + 1)
        };
        let badge = if self.size >= 38 {
            format!(" {status} ")
        } else {
            String::new()
        };
        self.put(y, 0, " ▶ ", Badge(if count > 0 { Gold } else { Mint }));
        self.put(y, 3, &" ".repeat(self.size - 3), Input);
        self.put(y, self.size - badge.width(), &badge, Hint);
        let room = self.size - 5 - badge.width();
        let mut start = app.cursor;
        let mut offset = 0;
        for (i, c) in app.query[..app.cursor].char_indices().rev() {
            let w = c.width().unwrap_or_default();
            if offset + w >= room {
                break;
            }
            start = i;
            offset += w;
        }
        if app.query.is_empty() {
            self.clipped(y, 4, "输入英文单词或短语", Hint, room);
        } else {
            self.put(y, 4, fit(&app.query[start..], room), Input);
        }
        4 + offset
    }

    pub(super) fn tracks(&mut self, header: usize, body: usize, bottom: usize, app: &App) -> usize {
        let split = (self.size * 28 / 100).clamp(18, 30);
        self.put(header, 0, "候选词  /  TRACKS", Quiet);
        for y in header..bottom {
            self.put(y, split, "│", Quiet);
        }
        let page = bottom - body;
        let first = (app.selected + 1).saturating_sub(page);
        for (i, word) in app.results.iter().enumerate().skip(first).take(page) {
            let y = body + i - first;
            let active = i == app.selected;
            if active {
                self.put(y, 0, &" ".repeat(split - 1), Badge(Gold));
            }
            let marker = if active { "▶" } else { " " };
            self.put(
                y,
                0,
                &format!("{marker}{:02}", i + 1),
                if active { Badge(Gold) } else { Quiet },
            );
            self.clipped(
                y,
                4,
                word,
                if active { Badge(Gold) } else { Base },
                split - 6,
            );
        }
        split + 3
    }
}
