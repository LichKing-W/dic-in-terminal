use crate::{app::App, theme::Palette, ui::View};
use ratatui::DefaultTerminal;
use ratatui::crossterm::event::{self, Event, KeyEventKind};
use std::io;

pub fn run(terminal: &mut DefaultTerminal, app: &mut App) -> io::Result<()> {
    let mut view = View::new(Palette::detect());
    loop {
        terminal.draw(|frame| view.draw(frame, app))?;
        if let Event::Key(key) = event::read()?
            && key.kind != KeyEventKind::Release
            && !app.handle(key).map_err(io::Error::other)?
        {
            return Ok(());
        }
    }
}
