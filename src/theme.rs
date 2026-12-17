use ratatui::style::{Color, Style};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tone {
    Red,
    Orange,
    Gold,
    Mint,
    Blue,
    Lilac,
}
use Tone::*;
pub const STRIPES: [Tone; 4] = [Red, Orange, Gold, Mint];

#[derive(Clone, Copy)]
pub enum Paint {
    Base,
    Quiet,
    White,
    Pointer,
    Teal,
    Input,
    Hint,
    Label,
    Rule,
    Badge(Tone),
    Highlight(Tone),
}

#[derive(Clone, Copy)]
pub enum Palette {
    Rich,
    Basic,
    Mono,
}

impl Palette {
    pub fn detect() -> Self {
        let term = std::env::var("TERM").unwrap_or_default();
        if std::env::var_os("NO_COLOR").is_some_and(|s| !s.is_empty()) || term == "dumb" {
            Self::Mono
        } else if term.contains("256color")
            || term.contains("ghostty")
            || term.contains("kitty")
            || std::env::var_os("COLORTERM").is_some()
        {
            Self::Rich
        } else {
            Self::Basic
        }
    }

    pub fn style(self, paint: Paint) -> Style {
        use Paint::*;
        let color = |rich, basic| {
            Color::Indexed(if matches!(self, Self::Rich) {
                rich
            } else {
                basic
            })
        };
        let ink = color(234, 0);
        let panel = color(236, 0);
        let paper = color(230, 7);
        let text = color(253, 7);
        let tone = |t| match t {
            Red => color(203, 1),
            Orange => color(209, 3),
            Gold => color(221, 3),
            Mint => color(79, 6),
            Blue => color(111, 6),
            Lilac => color(183, 5),
        };
        let (fg, bg, bold) = match paint {
            Base => (text, ink, false),
            Quiet => (color(248, 7), ink, false),
            White => (paper, ink, true),
            Pointer => (tone(Gold), panel, true),
            Teal => (tone(Mint), ink, true),
            Input => (paper, panel, true),
            Hint => (text, panel, false),
            Label => (ink, paper, true),
            Rule => (color(241, 7), ink, false),
            Badge(t) => (ink, tone(t), true),
            Highlight(t) => (tone(t), ink, true),
        };
        let mut style = Style::reset();
        if bold {
            style = style.bold();
        }
        if matches!(self, Self::Mono) {
            if matches!(paint, Label | Badge(_)) {
                style = style.reversed();
            }
            if matches!(paint, Highlight(_)) {
                style = style.underlined();
            }
            style
        } else {
            style.fg(fg).bg(bg)
        }
    }
}
