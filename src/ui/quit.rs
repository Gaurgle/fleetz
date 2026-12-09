use ratatui::Frame;
use ratatui::layout::{Constraint, Flex, Layout, Rect};
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, Clear, Paragraph};

use crate::ui::colors;

/// Render the quit prompt centered on screen.
pub fn render(frame: &mut Frame, area: Rect) {
    let popup = centered_fixed(24, 3, area);
    frame.render_widget(Clear, popup);
    let key = Style::default()
        .fg(colors::LAVENDER)
        .add_modifier(Modifier::BOLD);
    let text = Style::default().fg(colors::TEXT);
    let line = Line::from(vec![
        Span::styled(" Quit fleetz? ", text),
        Span::styled("y", key),
        Span::styled("/", text),
        Span::styled("n", key),
    ]);
    let block = Block::default()
        .borders(Borders::ALL)
        .border_style(Style::default().fg(colors::LAVENDER));
    frame.render_widget(Paragraph::new(line).block(block), popup);
}

/// Return a centered Rect of fixed `width` x `height` within `area`.
fn centered_fixed(width: u16, height: u16, area: Rect) -> Rect {
    let vertical = Layout::vertical([Constraint::Length(height)])
        .flex(Flex::Center)
        .split(area);
    Layout::horizontal([Constraint::Length(width)])
        .flex(Flex::Center)
        .split(vertical[0])[0]
}
