use serde::{Serialize, Deserialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum PlanState {
    Empty,
    WaitName,
    WaitCost { name: String },
    Completed,
}

#[derive(Debug, Clone)]
pub enum Event {
    Start,
    NameEntered(String),
    CostEntered(String),
}

#[derive(Debug, Clone)]
pub enum BotAction {
    SendMessage(String),
    Save {name: String, cost: String},
    None,
}

impl PlanState {
    pub fn on_event(self, event: Event) -> (Self, BotAction) {
        match (self, event) {
            (PlanState::Empty, Event::Start) => (
                PlanState::WaitName,
                BotAction::SendMessage("Введите, что планируете приобрести".into()),
            ),

            (PlanState::WaitName, Event::NameEntered(name)) => (
                PlanState::WaitCost {name},
                BotAction::SendMessage("Введите стоимость покупки".into()),
            ),

            (PlanState::WaitCost{name}, Event::CostEntered(cost)) => (
                PlanState::Completed,
                BotAction::Save { name, cost },
            ),

            (s, _) => (s, BotAction::None),
        }
    }
}