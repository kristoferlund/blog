use crate::{Msg, layout};
use ratatui::{buffer::Buffer, layout::Rect};
use ratcn::{
    Button, Theme,
    runtime::{FocusState, Ratcn},
};

pub fn draw(
    ui: &mut Ratcn<FocusState, Msg>,
    focus: &FocusState,
    buf: &mut Buffer,
    panel: Rect,
    text: &str,
    theme: &Theme,
) {
    let [keep, discard] = layout::paint(buf, panel, text);
    ui.render_into(buf, panel, focus, theme, |ctx| {
        ctx.component(
            "keep",
            Button::new("Keep").secondary().on_press(|| Msg::Keep),
            keep,
        );
        ctx.component(
            "discard",
            Button::new("Discard").on_press(|| Msg::Discard),
            discard,
        );
    });
}
