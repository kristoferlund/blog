use crate::Msg;
use ratatui::{buffer::Buffer, layout::Rect};
use ratcn::{
    Button, Dialog, Theme,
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
    ui.render_into(buf, panel, focus, theme, |ctx| {
        let dialog = Dialog::new()
            .title("Paste into pane?")
            .description(text)
            .outer_width(panel.width)
            .outer_height(panel.height)
            .action(
                "cancel",
                Button::new("Cancel").secondary().on_press(|| Msg::Cancel),
            )
            .action("paste", Button::new("Paste").on_press(|| Msg::Paste));
        ctx.component("confirm", dialog, panel);
    });
}
