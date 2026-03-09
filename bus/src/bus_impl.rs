use crate::bus_enum::*;

pub struct Bus {
    movement_status: BotMovementStatus,
}

impl Default for Bus {
    fn default() -> Self {
        Self {
            movement_status: BotMovementStatus::Idle,
        }
    }
}

impl Bus {
    pub fn new() -> Self {
        Self::default()
    }
}
