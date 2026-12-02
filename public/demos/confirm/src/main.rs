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
    Paste,
    Cancel,
    Focus(FocusState),
    MoveDialog(CellOffset),
}

fn shortcut(key: KeyEvent) -> Option<Msg> {
    if key.modifiers.ctrl || key.modifiers.alt {
        return None;
    }
    match key.code {
        KeyCode::Char('y' | 'Y') => Some(Msg::Paste),
        KeyCode::Char('n' | 'N') | KeyCode::Esc => Some(Msg::Cancel),
        _ => None,
    }
}

struct App {
    stage: Stage,
    manual: manual::Manual,
    focus: FocusState,
    dialog_offset: CellOffset,
    ui: Ratcn<FocusState, Msg>,
    pending: Option<&'static str>,
    pane: &'static str,
}

impl App {
    fn new(stage: Stage) -> Self {
        Self {
            stage,
            manual: manual::Manual::default(),
            focus: FocusState::default(),
            dialog_offset: CellOffset::default(),
            ui: Ratcn::new().focus(|focus| focus, Msg::Focus),
            pending: Some("git status"),
            pane: "",
        }
    }

    fn update(&mut self, msg: Msg) {
        match msg {
            Msg::Paste => {
                if let Some(text) = self.pending.take() {
                    self.pane = text;
                }
            }
            Msg::Cancel => self.pending = None,
            Msg::Focus(focus) => self.focus = focus,
            Msg::MoveDialog(offset) => self.dialog_offset = offset,
        }
    }
}

impl Demo for App {
    fn handle_event(&mut self, event: Event) -> bool {
        if self.pending.is_none() {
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
        if self.pending.is_some() {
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
        let panel = area.centered(Constraint::Length(38), Constraint::Length(7));
        let text = match self.pending {
            None if self.pane.is_empty() => "Paste cancelled.\n\n$ ",
            None => {
                Paragraph::new(format!("Pasted into the pane:\n\n$ {}", self.pane))
                    .render(panel, buf);
                return;
            }
            Some(text) => {
                match self.stage {
                    Stage::Manual => self.manual.draw(buf, panel, text),
                    Stage::Buttons => {
                        buttons::draw(&mut self.ui, &self.focus, buf, panel, text, theme)
                    }
                    Stage::Dialog => dialog::draw(
                        &mut self.ui,
                        &self.focus,
                        buf,
                        area,
                        text,
                        theme,
                        self.dialog_offset,
                    ),
                }
                return;
            }
        };
        Paragraph::new(text)
            .wrap(Wrap { trim: false })
            .render(panel, buf);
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
