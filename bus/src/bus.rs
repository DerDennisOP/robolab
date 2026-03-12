use robolab_bot_base::planet::Direction;

type NodeDirection = ((i32, i32), Direction);

#[derive(PartialEq, PartialOrd, Clone, Copy, Default, Debug)]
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
    PathFollowDone,
    ScanningNode,
    MaybeScanningNode,
    ScanningNodeDone,
    TurnAround,
    TurnAroundDone,
}

#[derive(Copy, Clone)]
pub struct MessagePlanet {
    pub name: [u8; 32],
    pub start: NodeDirection,
}

impl Default for MessagePlanet {
    fn default() -> Self {
        Self {
            name: [0; 32],
            start: ((0, 0), Direction::North),
        }
    }
}

#[derive(Copy, Clone)]
pub struct MessagePath {
    pub start: NodeDirection,
    pub end: NodeDirection,
    pub is_blocked: bool,
}

#[derive(Clone, Copy)]
pub struct MessagePathReceived {
    pub start: NodeDirection,
    pub end: NodeDirection,
    pub weight: i32,
}

impl Default for MessagePathReceived {
    fn default() -> Self {
        Self {
            start: ((0, 0), Direction::North),
            end: ((0, 0), Direction::North),
            weight: 0,
        }
    }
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
    pub receive_path_unveiled: [Option<MessagePathReceived>; 16],
    pub receive_path_select: Option<MessagePathSelect>,
    pub receive_target_message: [Option<(i32, i32)>; 32],
    pub receive_done: bool,

    pub subscribe_planet: bool,
}

#[derive(Clone, Copy)]
pub struct BusState {
    pub init: MessagePlanet,
    pub movement_status: BotMovementStatus,
    pub communication_status: BotCommunicationStatuses,
    pub position: NodeDirection,
    pub current_node: (bool, bool, bool, bool),
    pub obstacle_found: bool,
}

impl Default for BusState {
    fn default() -> Self {
        Self {
            init: MessagePlanet::default(),
            movement_status: BotMovementStatus::default(),
            communication_status: BotCommunicationStatuses::default(),
            position: ((0, 0), Direction::North),
            current_node: (false, false, false, false),
            obstacle_found: false,
        }
    }
}

impl BusState {
    pub fn new() -> Self {
        Self::default()
    }
}

#[derive(Clone, Copy, Default, Debug)]
pub struct Intent<T: Clone + Copy> {
    value: T,
    priority: BusPriority,
}

impl<T: Clone + Copy + Default> Intent<T> {
    pub fn set(&mut self, priority: BusPriority, value: T) {
        if priority < self.priority {
            return;
        }

        self.value = value;
        self.priority = priority;
    }

    pub fn get(&self) -> T {
        self.value
    }

    pub fn get_priority(&self) -> BusPriority {
        self.priority
    }

    pub fn reset(&mut self) {
        self.value = T::default();
        self.priority = BusPriority::Low;
    }
}

#[derive(Clone, Copy, Default, Debug)]
pub struct DirectionIntent {
    pub north: Intent<bool>,
    pub east: Intent<bool>,
    pub south: Intent<bool>,
    pub west: Intent<bool>,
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
