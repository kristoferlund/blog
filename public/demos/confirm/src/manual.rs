use ratatui::{
    buffer::Buffer,
    layout::{Position, Rect},
    style::{Modifier, Style},
    widgets::{Paragraph, Widget},
};
use ratcn::runtime::{Event, KeyCode, MouseButton, MouseKind};

use crate::{Msg, layout};

#[derive(Clone, Copy, Default, PartialEq)]
enum Action {
    #[default]
    Cancel,
    Paste,
}

impl Action {
    fn message(self) -> Msg {
        match self {
            Self::Cancel => Msg::Cancel,
            Self::Paste => Msg::Paste,
        }
    }
}

#[derive(Default)]
pub struct Manual {
    focus: Action,
    pressed: Option<Action>,
    targets: [Rect; 2],
}

impl Manual {
    pub fn draw(&mut self, buf: &mut Buffer, panel: Rect, text: &str) {
        self.targets = layout::paint(buf, panel, text);
        for ((action, label), rect) in
            [(Action::Cancel, "[ Cancel ]"), (Action::Paste, "[ Paste ]")]
                .into_iter()
                .zip(self.targets)
        {
            let mut style = Style::default();
            if self.focus == action {
                style = style.add_modifier(Modifier::REVERSED);
            }
            Paragraph::new(label)
                .style(style)
                .centered()
                .render(rect, buf);
        }
    }

    pub fn handle(&mut self, event: Event) -> Option<Msg> {
        match event {
            Event::Key(key) if key.traversal_step().is_some() => {
                self.focus = match self.focus {
                    Action::Cancel => Action::Paste,
                    Action::Paste => Action::Cancel,
                };
            }
            Event::Key(key) if key.code == KeyCode::Enter => return Some(self.focus.message()),
            Event::Mouse(mouse) => {
                let cell = Position::new(mouse.column, mouse.row);
                let hit = self
                    .targets
                    .iter()
                    .zip([Action::Cancel, Action::Paste])
                    .find(|(rect, _)| rect.contains(cell))
                    .map(|(_, action)| action);
                match mouse.kind {
                    MouseKind::Down(MouseButton::Left) => {
                        self.pressed = hit;
                        if let Some(action) = hit {
                            self.focus = action;
                        }
                    }
                    MouseKind::Up(MouseButton::Left) => {
                        if self.pressed.take() == hit {
                            return hit.map(Action::message);
                        }
                    }
                    MouseKind::Exited => self.pressed = None,
                    _ => {}
                }
            }
            _ => {}
        }
        None
    }
}
