use super::*;
use crate::dictionary::Entry;
use crate::theme::Tone;

impl Canvas<'_> {
    fn heading(&mut self, y: usize, x: usize, e: &Entry, tone: Tone, index: usize, count: usize) {
        let columns = self.size - x;
        self.put(y, x, " A ", Badge(tone));
        self.put(y, x + 3, &" ".repeat(columns - 3), Hint);
        let mut end = self.size - 1;
        let counter = format!("义项 {:02}/{count:02}", index + 1);
        if count > 1 && 8 + e.word.width() + counter.width() <= columns {
            end -= counter.width();
            self.put(y, end, &counter, Hint);
            end -= 1;
        }
        self.clipped(y, x + 5, &e.word, Input, end - x - 5);
        let phon_x = x + 7 + e.word.width();
        if !e.phonetic.is_empty() && phon_x + e.phonetic.width() + 2 <= end {
            self.put(y, phon_x, &format!("/{}/", e.phonetic), Hint);
        }
    }

    pub(super) fn entry(
        &mut self,
        header: usize,
        body: usize,
        x: usize,
        e: &Entry,
        layout: &Layout,
        reader: &mut Reader,
    ) {
        let count = layout.targets.len();
        if count == 0 {
            return;
        }
        reader.focus = reader.focus.rem_euclid(count as isize);
        let index = reader.focus as usize;
        let (tone, target) = layout.targets[index];
        self.heading(header, x, e, tone, index, count);
        let page = reader.page;
        let last = layout.rows.len().saturating_sub(page);
        match reader.jump.take() {
            Some(Jump::Examples) => {
                let dest = last.min(layout.examples_start);
                reader.scroll = if reader.scroll == dest { 0 } else { dest };
            }
            Some(Jump::Sense)
                if index == 0 || !(reader.scroll..reader.scroll + page).contains(&target) =>
            {
                reader.scroll = target.saturating_sub(1);
            }
            _ => (),
        }
        reader.scroll = reader.scroll.min(last);
        for (i, row) in layout
            .rows
            .iter()
            .skip(reader.scroll)
            .take(page)
            .enumerate()
        {
            let mut col = x;
            for part in row {
                let (s, paint) = match part {
                    Piece::Text(s, paint) => (s, *paint),
                    Piece::Sense(s, id) => (s, if *id == index { Highlight(tone) } else { Base }),
                };
                self.put(body + i, col, s, paint);
                col += s.width();
            }
        }
        if last > 0 {
            for i in 0..page {
                self.put(body + i, self.size - 1, "│", Rule);
            }
            let marker =
                (reader.scroll as f64 * (page - 1) as f64 / last as f64).round_ties_even() as usize;
            self.put(body + marker, self.size - 1, "┃", Teal);
        }
    }
}
