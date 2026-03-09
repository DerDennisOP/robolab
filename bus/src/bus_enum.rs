use robolab_bot_base::planet::Direction;

#[derive(PartialEq, PartialOrd, Clone, Copy, Default)]
pub enum BusPriority {
    #[default]
    Low,
    Medium,
    High,
    Critical,
}

#[derive(PartialEq, Default, Clone, Copy)]
pub enum BotMovementStatus {
    #[default]
    Idle,
    PathFollow {
        direction: Direction,
    },
    ScanningNode,
}

#[derive(Default, Clone, Copy)]
pub struct MessagePath {
    pub start: (i32, i32),
    pub start_direction: i32,
    pub end: (i32, i32),
    pub end_direction: i32,
    pub path_status: i32,
}

#[derive(Default, Clone, Copy)]
pub struct MessagePathSelect {
    pub start: (i32, i32),
    pub start_direction: i32,
}

#[derive(Default, Clone, Copy)]
pub struct BotCommunicationStatuses {
    pub send_ready: bool,
    pub send_path: Option<MessagePath>,
    pub send_path_select: Option<MessagePathSelect>,
}
