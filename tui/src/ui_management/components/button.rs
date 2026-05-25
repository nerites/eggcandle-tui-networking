
use crossterm::event::{
    self, DisableMouseCapture, EnableMouseCapture, Event, KeyCode, KeyEvent, MouseButton,
    MouseEvent, MouseEventKind,
};
use ratatui::{
    style::{Style, Stylize},
    Frame,
    prelude::{Backend, Layout, Position, Rect},
    widgets::{Block, Paragraph, Borders},
};
use tokio::sync::mpsc::UnboundedSender;

use crate::state_store::{action::Action, State};
use super::{Component, ComponentRender};

#[derive(Debug, Clone)]
pub struct Button {
    text: String,
    highlighted: bool,
    area: Rect,
    on_clicked: fn(),
}


/// A button with a label that can be themed.
impl Button {
    pub fn text(&self) -> &str {
        &self.text
    }

    pub fn set_text(&mut self, text: &str) {
        self.text = String::from(text);
    }

    pub fn set_area(&mut self, area: Rect) {
        self.area = area;
    }

    pub const fn highlight(mut self, state: bool) -> Self {
        self.highlighted = state;
        self
    }

    pub fn set_on_clicked(&mut self, on_clicked: fn())
    {
        self.on_clicked = on_clicked;
    }

    fn default_on_clicked() {}

}

impl Component for Button {
    fn new(_state: &State, _action_tx: UnboundedSender<Action>) -> Self {
        Self {
            //
            text: String::new(),
            highlighted: false,
            area: Rect::default(),
            on_clicked: Button::default_on_clicked,
        }
    }

    fn handle_mouse_event(&mut self, mouse: MouseEvent)
    {
        match mouse.kind {
            MouseEventKind::Moved => {
                let highlight = self.area.contains(Position::new(mouse.column, mouse.row));
                self.highlight(highlight);
            }
            MouseEventKind::Up(_) => {
                if self.highlighted {
                    (self.on_clicked)();
                }
            }
            _ => {}
        }
    }

    fn move_with_state(self, _state: &State) -> Self
    where
        Self: Sized,
    {
        Self { ..self }
    }

    fn handle_key_event(&mut self, key: KeyEvent) {}


    fn name(&self) -> &str {
        "Clickable Button"
    }

}

pub struct RenderProps {}

impl ComponentRender<RenderProps> for Button {
    fn render<B: Backend>(&self, frame: &mut Frame<B>, props: RenderProps) {
        let text = Paragraph::new(self.text.as_str())
        .style(Style::default().bold())
        .block(
            Block::default()
            .borders(Borders::ALL)
        );
        frame.render_widget(text, self.area);
    }
}