use super::*;

impl Canvas<'_> {
    pub(super) fn controls(&mut self, y: usize, paged: bool, senses: bool, examples: bool) {
        let mut keys = vec![("Esc", "退出")];
        if paged {
            keys.insert(
                0,
                (
                    if self.size >= 34 {
                        "PgUp/Dn"
                    } else {
                        "Pg↑↓"
                    },
                    "翻页",
                ),
            );
        }
        if self.size >= 31 || !paged {
            keys.insert(0, ("↑↓", "选词"));
        }
        for (show, key, action) in [
            (senses, "F2", "换义"),
            (examples && paged, "F3", "例句"),
            (true, "Enter", "确认"),
            (true, "Tab", "补全"),
            (true, "Ctrl+U", "清空"),
        ] {
            let used: usize = keys.iter().map(|(s, _)| s.width() + 8).sum();
            if show && used + key.width() + 6 <= self.size {
                keys.insert(keys.len() - 1, (key, action));
            }
        }
        let mut x = 0;
        for (key, action) in keys {
            let paint = match key {
                "F2" => Badge(Gold),
                "F3" => Badge(Mint),
                _ => Input,
            };
            self.put(y, x, &format!(" {key} "), paint);
            self.put(y, x + key.width() + 2, action, Quiet);
            x += key.width() + 8;
        }
    }
}
