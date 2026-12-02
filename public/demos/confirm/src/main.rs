mod buttons;
mod dialog;
mod layout;
mod manual;

use demo_shared::Demo;
use ratatui::{
    buffer::Buffer,
    layout::{Constraint, Rect},
    style::Style,
    widgets::{Paragraph, Widget, Wrap},
};
use ratcn::{
    Theme,
    runtime::{CellOffset, Event, EventResult, FocusState, KeyCode, KeyEvent, PointerShape, Ratcn},
};

#[derive(Clone, Copy, PartialEq)]
enum Stage {
    Manual,
    Buttons,
    Dialog,
}

#[derive(Clone)]
enum Msg {
    Discard,
    Keep,
    Focus(FocusState),
    MoveDialog(CellOffset),
}

fn shortcut(key: KeyEvent) -> Option<Msg> {
    if key.modifiers.ctrl || key.modifiers.alt {
        return None;
    }
    match key.code {
        KeyCode::Char('y' | 'Y') => Some(Msg::Discard),
        KeyCode::Char('n' | 'N') | KeyCode::Esc => Some(Msg::Keep),
        _ => None,
    }
}

struct App {
    stage: Stage,
    manual: manual::Manual,
    focus: FocusState,
    dialog_offset: CellOffset,
    ui: Ratcn<FocusState, Msg>,
    confirming: bool,
    title: &'static str,
}

impl App {
    const SAVED_TITLE: &'static str = "Trip notes";

    fn new(stage: Stage) -> Self {
        Self {
            stage,
            manual: manual::Manual::default(),
            focus: FocusState::default(),
            dialog_offset: CellOffset::default(),
            ui: Ratcn::new().focus(|focus| focus, Msg::Focus),
            confirming: true,
            title: "Summer in Stockholm",
        }
    }

    fn update(&mut self, msg: Msg) {
        match msg {
            Msg::Discard => {
                self.title = Self::SAVED_TITLE;
                self.confirming = false;
            }
            Msg::Keep => self.confirming = false,
            Msg::Focus(focus) => self.focus = focus,
            Msg::MoveDialog(offset) => self.dialog_offset = offset,
        }
    }
}

impl Demo for App {
    fn handle_event(&mut self, event: Event) -> bool {
        if !self.confirming {
            return false;
        }
        if let Event::Key(key) = &event
            && let Some(msg) = shortcut(*key)
        {
            self.update(msg);
            return true;
        }
        if self.stage == Stage::Manual {
            if let Some(msg) = self.manual.handle(event) {
                self.update(msg);
            }
            return true;
        }
        match self.ui.handle_event(event, &self.focus) {
            EventResult::Emit(msg) => self.update(msg),
            EventResult::Consumed => {}
            EventResult::Ignored => return false,
        }
        true
    }

    fn pointer_shape(&self) -> PointerShape {
        if self.confirming {
            self.ui.pointer_shape()
        } else {
            PointerShape::Default
        }
    }

    fn draw(&mut self, buf: &mut Buffer, area: Rect, theme: &Theme) {
        let theme = match self.stage {
            Stage::Dialog => &Theme::nord(),
            _ => theme,
        };
        buf.set_style(
            area,
            Style::default().bg(theme.background).fg(theme.foreground),
        );
        let panel = area.centered(Constraint::Length(38), Constraint::Length(8));
        if !self.confirming {
            let result = if self.title == Self::SAVED_TITLE {
                "Changes discarded"
            } else {
                "Draft kept"
            };
            Paragraph::new(format!("{result}\n\nTitle: {}", self.title))
                .wrap(Wrap { trim: false })
                .render(panel, buf);
            return;
        }
        let text = format!("Saved: {}\nDraft: {}", Self::SAVED_TITLE, self.title);
        match self.stage {
            Stage::Manual => self.manual.draw(buf, panel, &text),
            Stage::Buttons => buttons::draw(&mut self.ui, &self.focus, buf, panel, &text, theme),
            Stage::Dialog => dialog::draw(
                &mut self.ui,
                &self.focus,
                buf,
                area,
                &text,
                theme,
                self.dialog_offset,
            ),
        }
    }
}

fn main() -> std::io::Result<()> {
    #[cfg(target_arch = "wasm32")]
    let mode = web_sys::window()
        .and_then(|w| w.location().search().ok())
        .unwrap_or_default();
    #[cfg(not(target_arch = "wasm32"))]
    let mode = std::env::args().nth(1).unwrap_or_default();
    let stage = match mode.trim_start_matches("?stage=") {
        "manual" => Stage::Manual,
        "buttons" => Stage::Buttons,
        _ => Stage::Dialog,
    };
    demo_shared::run(App::new(stage))
}
