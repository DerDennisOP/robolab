use crate::bus_enum::*;

pub struct BusState {
    movement_status: BotMovementStatus,
}

impl Default for BusState {
    fn default() -> Self {
        Self {
            movement_status: BotMovementStatus::Idle,
        }
    }
}

impl BusState {
    pub fn new() -> Self {
        Self::default()
    }
}

#[derive(Clone, Copy, Default)]
pub struct BusIntent {
    direction: f32,
    speed: f32,
    priority: BusPriority,
}

impl BusIntent {
    pub fn new() -> Self {
        Self::default()
    }
}
