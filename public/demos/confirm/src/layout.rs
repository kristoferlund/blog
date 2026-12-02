use ratatui::{
    buffer::Buffer,
    layout::{Constraint, Layout, Rect},
    widgets::{Block, Borders, Paragraph, Widget},
};

/// Paint the question; return the exact cells available for its two actions.
pub fn paint(buf: &mut Buffer, panel: Rect, text: &str) -> [Rect; 2] {
    let border = Block::default()
        .borders(Borders::ALL)
        .title(" Discard unsaved changes? ");
    let inner = border.inner(panel);
    border.render(panel, buf);
    let [body, footer] = Layout::vertical([Constraint::Fill(1), Constraint::Length(1)])
        .margin(1)
        .areas(inner);
    Paragraph::new(text).render(body, buf);
    Layout::horizontal([Constraint::Length(8), Constraint::Length(11)])
        .spacing(1)
        .areas(footer)
}
