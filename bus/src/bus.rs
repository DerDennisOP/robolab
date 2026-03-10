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
    PathFollow,
    ScanningNode,
}

#[derive(Default, Clone)]
pub struct MessagePlanet {
    pub name: String,
    pub start: (i32, i32),
    pub orientation: i32,
}

#[derive(Default, Clone)]
pub struct MessagePath {
    pub start: (i32, i32),
    pub start_direction: i32,
    pub end: (i32, i32),
    pub end_direction: i32,
    pub path_status: String,
}

#[derive(Default, Clone)]
pub struct MessagePathReceived {
    pub start: (i32, i32),
    pub start_direction: i32,
    pub end: (i32, i32),
    pub end_direction: i32,
    pub path_status: String,
    pub weight: i32,
}

#[derive(Default, Clone, Copy)]
pub struct MessagePathSelect {
    pub start: (i32, i32),
    pub start_direction: i32,
}

#[derive(Clone)]
pub enum TargetMessageType {
    TargetReached,
    ExplorationCompleted,
}

#[derive(Clone)]
pub struct MessageTarget {
    pub message_type: TargetMessageType,
    pub text: String,
}

#[derive(Default, Clone)]
pub struct BotCommunicationStatuses {
    pub send_ready: bool,
    pub send_path: Option<MessagePath>,
    pub send_path_select: Option<MessagePathSelect>,
    pub send_target_message: Option<MessageTarget>,
    pub send_test_planet: bool,
    pub receive_message: bool,

    pub receive_path: Option<MessagePathReceived>,
    pub receive_path_unveiled: Option<MessagePathReceived>,
    pub receive_path_select: Option<MessagePathSelect>,
    pub receive_target_message: Option<(i32, i32)>,
    pub receive_planet: Option<MessagePlanet>,
    pub receive_done: bool,
}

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
