use crossterm::event::{KeyCode, KeyEvent, KeyEventKind, KeyModifiers, MouseEvent};
use ratatui::{prelude::*, widgets::*, Frame};
use tokio::sync::mpsc::UnboundedSender;

use crate::state_store::ServerConnectionStatus;
use crate::state_store::{action::Action, State};

use crate::ui_management::components::{input_box, button};
use crate::ui_management::components::{input_box::InputBox, Component, ComponentRender, button::Button};

struct Props {
    error_message: Option<String>,
}

impl From<&State> for Props {
    fn from(state: &State) -> Self {
        Props {
            error_message: if let ServerConnectionStatus::Errored { err } =
                &state.server_connection_status
            {
                Some(err.to_string())
            } else {
                None
            },
        }
    }
}

/// ConnectPage handles the connection to the server
pub struct ConnectPage {
    /// Action sender
    pub action_tx: UnboundedSender<Action>,
    // Mapped Props from State
    props: Props,
    // Internal Components
    input_boxes: Vec<InputBox>,
    active_input: u8,
    host_button: Button,
}

impl ConnectPage {
    fn connect_to_server(&mut self) {
        if self.input_boxes.len() < 3 || self.input_boxes.iter().any(|x| x.is_empty()) {
            return;
        }

        let _ = self.action_tx.send(Action::ConnectToServerRequest {
            user: self.input_boxes[0].text().to_string(),
            ip: self.input_boxes[1].text().to_string(),
            pw: self.input_boxes[2].text().to_string(),
        });
    }

    fn use_host(&mut self) {
        let _ = self.action_tx.send(Action::UseHostRequest);
    }
}

const DEFAULT_USER: &str = "tian";
const DEFAULT_IP: &str = "192.168.0.25";
const HOST_BTN_TEXT: &str = "Use Host as Target";

impl Component for ConnectPage {
    fn new(state: &State, action_tx: UnboundedSender<Action>) -> Self
    where
        Self: Sized,
    {
        let mut user_box = InputBox::new(state, action_tx.clone());
        user_box.set_text(DEFAULT_USER);

        let mut ip_box = InputBox::new(state, action_tx.clone());
        ip_box.set_text(DEFAULT_IP);

        let mut pw_box = InputBox::new(state, action_tx.clone());

        let mut button = Button::new(state, action_tx.clone());
        button.set_text(HOST_BTN_TEXT);

        ConnectPage {
            action_tx: action_tx.clone(),
            //
            props: Props::from(state),
            //
            input_boxes: vec![user_box, ip_box, pw_box],
            active_input: 0,
            host_button: button,
        }
        .move_with_state(state)
    }

    fn move_with_state(self, state: &State) -> Self
    where
        Self: Sized,
    {
        ConnectPage {
            props: Props::from(state),
            ..self
        }
    }

    fn name(&self) -> &str {
        "Connect Page"
    }

    fn handle_key_event(&mut self, key: KeyEvent) {
        match key.code {
            KeyCode::Tab => {
                self.active_input = (self.active_input + 1) % self.input_boxes.len() as u8;
                return;
            }
            KeyCode::BackTab => {
                self.active_input = (self.active_input - 1).rem_euclid(self.input_boxes.len() as u8);
                return;
            }
            _ => {}
        }
        let i = self.active_input.clamp( 0, self.input_boxes.len() as u8) as usize;

        self.input_boxes[i].handle_key_event(key);

        if key.kind != KeyEventKind::Press {
            return;
        }

        match key.code {
            KeyCode::Enter => {
                self.connect_to_server();
            }
            KeyCode::Char('q') => {
                let _ = self.action_tx.send(Action::Exit);
            }
            KeyCode::Char('c') if key.modifiers.contains(KeyModifiers::CONTROL) => {
                let _ = self.action_tx.send(Action::Exit);
            }
            _ => {}
        }
    }

    fn handle_mouse_event(&mut self, mouse: MouseEvent)
    {
        // This should probably happen only once elsewhere but I didn't wanna figure that out rn...
        self.host_button.set_on_clicked(self.use_host);
        self.host_button.handle_mouse_event(mouse);
    }
}

impl ComponentRender<()> for ConnectPage {
    fn render<B: Backend>(&self, frame: &mut Frame<B>, _props: ()) {
        let [vertical_top, vertical_centered, _] = *Layout::default()
            .direction(Direction::Vertical)
            .constraints(
                [
                    Constraint::Ratio(1, 3),
                    Constraint::Min(1),
                    Constraint::Ratio(1, 3),
                ]
                .as_ref(),
            )
            .split(frame.size())
        else {
            panic!("The main layout should have 3 chunks")
        };

        self.host_button.set_area(vertical_top);
        self.host_button.render(
            frame,
            button::RenderProps {},
        );

        let [_, both_centered, _] = *Layout::default()
            .direction(Direction::Horizontal)
            .constraints(
                [
                    Constraint::Ratio(1, 3),
                    Constraint::Min(1),
                    Constraint::Ratio(1, 3),
                ]
                .as_ref(),
            )
            .split(vertical_centered)
        else {
            panic!("The horizontal layout should have 3 chunks")
        };

        let [container_user_input, container_ip_input, container_pw_input, container_help_text, container_error_message] =
            *Layout::default()
                .direction(Direction::Vertical)
                .constraints(
                    [
                        Constraint::Length(3),
                        Constraint::Length(3),
                        Constraint::Length(3),
                        Constraint::Length(3),
                        Constraint::Min(1),
                    ]
                    .as_ref(),
                )
                .split(both_centered)
        else {
            panic!("The left layout should have 5 chunks")
        };

        // Todo deduplicate
        self.input_boxes[0].render(
            frame,
            input_box::RenderProps {
                title: "Username".into(),
                area: container_user_input,
                border_color: Color::Yellow,
                show_cursor: self.active_input == 0,
            },
        );
        self.input_boxes[1].render(
            frame,
            input_box::RenderProps {
                title: "Target IP".into(),
                area: container_ip_input,
                border_color: Color::Yellow,
                show_cursor: self.active_input == 1,
            },
        );
        self.input_boxes[2].render(
            frame,
            input_box::RenderProps {
                title: "Password".into(),
                area: container_pw_input,
                border_color: Color::Yellow,
                show_cursor: self.active_input == 2,
            },
        );

        let help_text = Paragraph::new(Text::from(Line::from(vec![
            "Press ".into(),
            "<Enter>".bold(),
            " to connect".into(),
        ])));
        frame.render_widget(help_text, container_help_text);

        let error_message = Paragraph::new(if let Some(err) = self.props.error_message.as_ref() {
            Text::from(format!("Error: {}", err.as_str()))
        } else {
            Text::from("")
        })
        .wrap(Wrap { trim: true })
        .style(
            Style::default()
                .fg(Color::Red)
                .add_modifier(Modifier::SLOW_BLINK | Modifier::ITALIC),
        );

        frame.render_widget(error_message, container_error_message);
    }
}
