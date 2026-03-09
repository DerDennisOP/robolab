use crate::bus_enum::*;

#[derive(Default, Clone)]
pub struct BusState {
    pub planet_name: String,
    pub movement_status: BotMovementStatus,
    pub communication_status: BotCommunicationStatuses,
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
