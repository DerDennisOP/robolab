use robolab_bot_base::planet::Direction;

type NodeDirection = ((i32, i32), Direction);

#[derive(PartialEq, PartialOrd, Clone, Copy, Default, Debug)]
pub enum BusPriority {
    #[default]
    None,
    Low,
    Medium,
    High,
    Critical,
}

#[derive(PartialEq, Default, Clone, Copy, Debug)]
pub enum BotMovementStatus {
    #[default]
    Idle,
    PathFollowStart,
    PathFollow,
    PathFollowCenter,
    PathFollowDone,
    ScanningNode,
    MaybeScanningNode,
    ScanningNodeDone,
    TurnAround,
    TurnAroundDone,
}

#[derive(Default, Debug, Clone, Copy, PartialEq)]
pub enum BotPossiblePath {
    #[default]
    NoPath,
    Explored,
    Unexplored,
}

pub type BotPossiblePaths = (
    BotPossiblePath,
    BotPossiblePath,
    BotPossiblePath,
    BotPossiblePath,
);

#[derive(Copy, Clone, Debug)]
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

#[derive(Copy, Clone, Debug)]
pub struct MessagePath {
    pub start: NodeDirection,
    pub end: NodeDirection,
    pub is_blocked: bool,
}

#[derive(Clone, Copy, Debug)]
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

#[derive(Clone, Copy, Debug)]
pub struct MessagePathSelect {
    pub start: NodeDirection,
}

#[derive(Clone, Copy, Debug)]
pub enum TargetMessageType {
    TargetReached,
    ExplorationCompleted,
}

#[derive(Clone, Copy, Debug)]
pub struct MessageTarget {
    pub message_type: TargetMessageType,
    pub text: [u8; 64],
}

#[derive(Default, Clone, Copy, Debug)]
pub struct BotCommunicationStatuses {
    pub send_ready: bool,
    pub send_path: Option<MessagePath>,
    pub send_path_select: Option<MessagePathSelect>,
    pub send_target_message: Option<MessageTarget>,
    pub send_test_planet: bool,
    pub receive_message: bool,

    pub receive_path: Option<MessagePathReceived>,
    pub receive_path_select: bool,
    pub receive_path_unveiled: [Option<MessagePathReceived>; 16],
    pub receive_target_message: [Option<(i32, i32)>; 32],
    pub receive_done: bool,

    pub subscribe_planet: bool,
}

#[derive(Clone, Copy, Debug)]
pub struct BusState {
    pub init: MessagePlanet,
    pub movement_status: BotMovementStatus,
    pub communication_status: BotCommunicationStatuses,
    pub position: NodeDirection,
    pub last_node: NodeDirection,
    pub current_node: BotPossiblePaths,
    pub has_send_ready: bool,
    pub obstacle_found: bool,
    pub upcomming_direction: Direction,
}

impl Default for BusState {
    fn default() -> Self {
        Self {
            init: MessagePlanet::default(),
            movement_status: BotMovementStatus::default(),
            communication_status: BotCommunicationStatuses::default(),
            position: ((0, 0), Direction::North),
            last_node: ((0, 0), Direction::North),
            current_node: (
                BotPossiblePath::NoPath,
                BotPossiblePath::NoPath,
                BotPossiblePath::NoPath,
                BotPossiblePath::NoPath,
            ),
            has_send_ready: false,
            obstacle_found: false,
            upcomming_direction: Direction::North,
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

impl DirectionIntent {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn dominate(&mut self, priority: BusPriority) {
        self.north.set(priority, false);
        self.east.set(priority, false);
        self.south.set(priority, false);
        self.west.set(priority, false);
    }

    pub fn decide(&mut self, current_direction: Direction) -> Direction {
        let mut best_direction = (Direction::North, BusPriority::None);

        if self.north.get()
            && (self.north.get_priority() > best_direction.1
                || (self.north.get_priority() == best_direction.1
                    && current_direction == Direction::North))
        {
            best_direction = (Direction::North, self.north.get_priority());
        }

        if self.east.get()
            && (self.east.get_priority() > best_direction.1
                || (self.east.get_priority() == best_direction.1
                    && current_direction == Direction::East))
        {
            best_direction = (Direction::East, self.east.get_priority());
        }

        if self.south.get()
            && (self.south.get_priority() > best_direction.1
                || (self.south.get_priority() == best_direction.1
                    && current_direction == Direction::South))
        {
            best_direction = (Direction::South, self.south.get_priority());
        }

        if self.west.get()
            && (self.west.get_priority() > best_direction.1
                || (self.west.get_priority() == best_direction.1
                    && current_direction == Direction::West))
        {
            best_direction = (Direction::West, self.west.get_priority());
        }

        best_direction.0
    }

    pub fn reset(&mut self) {
        self.north.reset();
        self.east.reset();
        self.south.reset();
        self.west.reset();
    }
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
