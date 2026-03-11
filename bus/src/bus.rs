use robolab_bot_base::planet::{Node, Direction};

type NodeDirection = (Node, Direction);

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

#[derive(Copy, Clone)]
pub struct MessagePlanet {
    pub name: [u8; 32],
    pub start: NodeDirection,
}

#[derive(Copy, Clone)]
pub struct MessagePath {
    pub start: NodeDirection,
    pub end: NodeDirection,
    pub weight: i32,
}

#[derive(Clone, Copy)]
pub struct MessagePathReceived {
    pub start: NodeDirection,
    pub end: NodeDirection,
    pub weight: i32,
}

#[derive(Clone, Copy)]
pub struct MessagePathSelect {
    pub start: NodeDirection,
}

#[derive(Clone, Copy)]
pub enum TargetMessageType {
    TargetReached,
    ExplorationCompleted,
}

#[derive(Clone, Copy)]
pub struct MessageTarget {
    pub message_type: TargetMessageType,
    pub text: [u8; 64],
}

#[derive(Default, Clone, Copy)]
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

#[derive(Default, Clone, Copy)]
pub struct BusState {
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
