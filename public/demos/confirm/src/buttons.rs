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
    let [cancel, paste] = layout::paint(buf, panel, text);
    ui.render_into(buf, panel, focus, theme, |ctx| {
        ctx.component(
            "cancel",
            Button::new("Cancel").secondary().on_press(|| Msg::Cancel),
            cancel,
        );
        ctx.component("paste", Button::new("Paste").on_press(|| Msg::Paste), paste);
    });
}
