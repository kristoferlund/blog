use crate::Msg;
use ratatui::{buffer::Buffer, layout::Rect};
use ratcn::{
    Button, Dialog, Theme,
    runtime::{CellOffset, FocusState, Ratcn},
};

pub fn draw(
    ui: &mut Ratcn<FocusState, Msg>,
    focus: &FocusState,
    buf: &mut Buffer,
    area: Rect,
    text: &str,
    theme: &Theme,
    offset: CellOffset,
) {
    ui.render_into(buf, area, focus, theme, |ctx| {
        let dialog = Dialog::new()
            .title("Paste into pane?")
            .description(text)
            .outer_width(38)
            .outer_height(7)
            .offset(offset)
            .on_offset_change(Msg::MoveDialog)
            .action(
                "cancel",
                Button::new("Cancel").secondary().on_press(|| Msg::Cancel),
            )
            .action("paste", Button::new("Paste").on_press(|| Msg::Paste));
        ctx.component("confirm", dialog, area);
    });
}
