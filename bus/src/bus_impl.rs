use crate::bus_enum::*;
use robolab_bot_base::planet::Direction;
use std::collections::HashSet;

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

#[derive(Clone, Copy, Default, Debug)]
pub struct DirectionIntent {
    pub north: bool,
    pub east: bool,
    pub south: bool,
    pub west: bool,
}

#[derive(Clone, Copy, Default)]
pub struct BusIntent {
    pub direction: DirectionIntent,
}

impl BusIntent {
    pub fn new() -> Self {
        Self::default()
    }
}
