use robolab_bot_base::planet::Direction;

#[derive(PartialEq, PartialOrd, Clone, Copy, Default)]
pub enum Priority {
    #[default]
    Low,
    Medium,
    High,
    Critical,
}

#[derive(PartialEq, Clone, Copy)]
pub enum BotMovementStatus {
    Idle,
    PathFollow { direction: Direction },
    ScanningNode,
}
