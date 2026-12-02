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
            .title("Discard unsaved changes?")
            .description(text)
            .outer_width(38)
            .outer_height(8)
            .offset(offset)
            .on_offset_change(Msg::MoveDialog)
            .action(
                "keep",
                Button::new("Keep").secondary().on_press(|| Msg::Keep),
            )
            .action("discard", Button::new("Discard").on_press(|| Msg::Discard));
        ctx.component("confirm", dialog, area);
    });
}
