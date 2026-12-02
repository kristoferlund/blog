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
    let [no, yes] = layout::paint(buf, panel, text);
    ui.render_into(buf, panel, focus, theme, |ctx| {
        ctx.component(
            "no",
            Button::new("No").secondary().on_press(|| Msg::Keep),
            no,
        );
        ctx.component("yes", Button::new("Yes").on_press(|| Msg::Discard), yes);
    });
}
