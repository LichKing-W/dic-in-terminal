use super::*;

impl Canvas<'_> {
    pub(super) fn standby(&mut self, header: usize, footer: usize, idle: bool) {
        let tape = idle && self.size >= 46 && footer - header >= 13;
        let mut y = header + (footer - header - if tape { 12 } else { 1 }) / 2;
        if tape {
            self.cassette(y, (self.size - 44) / 2);
            y += 11;
        }
        let mut tip = if idle {
            "试试  apple  /  run  /  look up"
        } else {
            "没有匹配词条，请检查拼写。"
        };
        if tip.width() > self.size {
            tip = if idle {
                "试试 apple 或 run"
            } else {
                "没有匹配词条"
            };
        }
        self.put(y, (self.size - tip.width()) / 2, tip, Quiet);
    }

    fn cassette(&mut self, y: usize, x: usize) {
        let shell = [
            "╭──────────────────────────────────────────╮",
            "│ ⊕                                      ⊕ │",
            "│                                          │",
            "│                                          │",
            "│                                          │",
            "│                                          │",
            "│                                          │",
            "│        ╱────────────────────────╲        │",
            "│ ⊕     ╱                          ╲     ⊕ │",
            "╰──────╱────●─────■──────■─────●────╲──────╯",
        ];
        for (i, line) in shell.iter().enumerate() {
            self.put(y + i, x, line, Quiet);
        }
        self.put(y + 1, x + 5, " A    ENGLISH   /   中文     C-60 ", Label);
        for (i, tone) in STRIPES.into_iter().enumerate() {
            self.put(
                y + 2,
                x + 5 + i * 9,
                if i < 3 { "         " } else { "       " },
                Badge(tone),
            );
        }
        self.put(y + 3, x + 5, "     ╭──────────────────────╮     ", Label);
        self.put(y + 4, x + 5, "     │                      │     ", Label);
        self.put(y + 4, x + 11, " (✳)  ▓▓│╵╵╵╵│▓▓  (✳) ", Input);
        self.put(y + 5, x + 5, "     ╰──────────────────────╯     ", Label);
        self.put(y + 6, x + 5, "  TYPE I   ━━━━━━━━━━━   STEREO   ", Label);
    }
}
