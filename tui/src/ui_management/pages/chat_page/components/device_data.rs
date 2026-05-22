use crossterm::event::{KeyCode, KeyEvent, KeyEventKind};
use ratatui::{
    prelude::{Backend, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Paragraph},
    Frame,
};

use tokio::sync::mpsc::UnboundedSender;
use super::super::section::usage::{HasUsageInfo, UsageInfo, UsageInfoLine};
use crate::{
    state_store::{State, action::Action},
    ui_management::pages::chat_page::section::SectionActivation,
    ui_management::components::{Component, ComponentRender},
};

struct Props
{
    raw_data: String,
}

impl From<&State> for Props {
    fn from(state: &State) -> Self {
        let mut ddata = String::new();
        for v in state.device_data.values()
        {
            ddata = [ddata, v.clone()].concat();
        }

        Self {
            raw_data: ddata,
        }
    }
}

pub struct DeviceData {
    props: Props
}

impl Component for DeviceData {
    fn new(state: &State, action_tx: UnboundedSender<Action>) -> Self {
        Self {
            props: Props::from(state),
        }
    }

    fn move_with_state(self, state: &State) -> Self
    where
        Self: Sized,
    {
        Self {
            props: Props::from(state),
            ..self
        }
    }

    fn name(&self) -> &str {
        "Device Data"
    }

    fn handle_key_event(&mut self, key: KeyEvent) {}
}

impl SectionActivation for DeviceData {
    fn activate(&mut self) {
    }

    fn deactivate(&mut self) {
    }
}

pub struct RenderProps {
    pub border_color: Color,
    pub area: Rect,
}

impl ComponentRender<RenderProps> for DeviceData {
    fn render<B: Backend>(&self, frame: &mut Frame<B>, props: RenderProps) {
        let device_data_raw = Paragraph::new(self.props.raw_data.clone());
        frame.render_widget(device_data_raw, props.area);
    }
}

impl HasUsageInfo for DeviceData {
    fn usage_info(&self) -> UsageInfo {
        UsageInfo {
            description: Some("Info read back from device".into()),
            lines: vec![
                UsageInfoLine {
                    keys: vec!["Esc".into()],
                    description: "to cancel".into(),
                },
            ],
        }
    }
}
