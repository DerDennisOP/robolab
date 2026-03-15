#[derive(Clone, Copy, Debug, Hash, PartialEq, Eq)]
pub enum Direction {
    North = 0,
    East = 90,
    South = 180,
    West = 270,
}

impl Direction {
    pub fn index(self) -> usize {
        match self {
            Direction::North => 0,
            Direction::East => 1,
            Direction::South => 2,
            Direction::West => 3,
        }
    }

    pub fn match_orientation(orientation: i32) -> Direction {
        let ori = orientation.rem_euclid(360);

        match ori {
            _ if ori > 315 || ori <= 45 => Ok(Direction::North),
            _ if ori > 45 && ori <= 135 => Ok(Direction::West),
            _ if ori > 135 && ori <= 225 => Ok(Direction::South),
            _ if ori > 225 && ori <= 315 => Ok(Direction::East),
            _ => Err("Broken Values from Gyro"),
        }
        .map_err(|e| eprintln!("{}", e))
        .unwrap()
    }

    pub fn rotate(self, other: Direction) -> Direction {
        match (self as i32 + other as i32).rem_euclid(360) {
            0 => Direction::North,
            90 => Direction::East,
            180 => Direction::South,
            _ => Direction::West,
        }
    }

    pub fn reverse(self) -> Direction {
        match self {
            Direction::North => Direction::South,
            Direction::East => Direction::West,
            Direction::South => Direction::North,
            Direction::West => Direction::East,
        }
    }
}

impl std::ops::Add for Direction {
    type Output = Direction;
    fn add(self, other: Direction) -> Direction {
        self.rotate(other)
    }
}

impl std::ops::AddAssign for Direction {
    fn add_assign(&mut self, other: Direction) {
        *self = self.rotate(other);
    }
}

impl From<robolab_bot_base::planet::Direction> for Direction {
    fn from(d: robolab_bot_base::planet::Direction) -> Self {
        match d {
            robolab_bot_base::planet::Direction::North => Direction::North,
            robolab_bot_base::planet::Direction::East => Direction::East,
            robolab_bot_base::planet::Direction::South => Direction::South,
            robolab_bot_base::planet::Direction::West => Direction::West,
        }
    }
}

impl From<Direction> for robolab_bot_base::planet::Direction {
    fn from(d: Direction) -> Self {
        match d {
            Direction::North => robolab_bot_base::planet::Direction::North,
            Direction::East => robolab_bot_base::planet::Direction::East,
            Direction::South => robolab_bot_base::planet::Direction::South,
            Direction::West => robolab_bot_base::planet::Direction::West,
        }
    }
}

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
    NoPath,
    Explored,
    #[default]
    Unexplored,
}

pub type BotPossiblePaths = DirectionArray<BotPossiblePath>;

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

 #[derive(Default, Clone, Copy, Debug)]
pub enum SoundType {
    Node,
    Turn,
    Finished,
    #[default] None,
}





#[derive(Default, Clone, Copy, Debug)]
pub struct BotCommunicationStatuses {
    pub send_ready: bool,
    pub send_path: Option<MessagePath>,
    pub send_path_select: (bool, Option<MessagePathSelect>),
    pub send_target_message: Option<TargetMessageType>,
    pub send_test_planet: bool,
    pub receive_message: bool,

    pub receive_path: Option<MessagePathReceived>,
    pub receive_path_select: bool,
    pub receive_path_unveiled: [Option<MessagePathReceived>; 16],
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
    pub target: (Option<(i32, i32)>, bool),
    pub play_sound: SoundType,
}

impl Default for BusState {
    fn default() -> Self {
        Self {
            init: MessagePlanet::default(),
            movement_status: BotMovementStatus::PathFollow,
            communication_status: BotCommunicationStatuses::default(),
            position: ((0, 0), Direction::North),
            last_node: ((0, 0), Direction::North),
            current_node: Default::default(),
            has_send_ready: false,
            obstacle_found: false,
            upcomming_direction: Direction::North,
            target: (None, false),
            play_sound: SoundType::None,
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

pub const DIRECTIONS: [Direction; 4] = [
    Direction::North,
    Direction::East,
    Direction::South,
    Direction::West,
];

#[derive(Clone, Copy, Debug)]
pub struct DirectionArray<T>([T; 4]);

impl<T: Default + Copy> Default for DirectionArray<T> {
    fn default() -> Self {
        Self([T::default(); 4])
    }
}

impl<T> std::ops::Index<Direction> for DirectionArray<T> {
    type Output = T;
    fn index(&self, dir: Direction) -> &T {
        &self.0[dir.index()]
    }
}

impl<T> std::ops::IndexMut<Direction> for DirectionArray<T> {
    fn index_mut(&mut self, dir: Direction) -> &mut T {
        &mut self.0[dir.index()]
    }
}

impl<T> std::ops::Deref for DirectionArray<T> {
    type Target = [T; 4];
    fn deref(&self) -> &[T; 4] {
        &self.0
    }
}

#[derive(Clone, Copy, Default, Debug)]
pub struct DirectionIntent([Intent<bool>; 4]);

impl DirectionIntent {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn set(&mut self, dir: Direction, priority: BusPriority, value: bool) {
        self.0[dir.index()].set(priority, value);
    }

    pub fn get(&self, dir: Direction) -> bool {
        self.0[dir.index()].get()
    }

    pub fn dominate(&mut self, priority: BusPriority) {
        for intent in &mut self.0 {
            intent.set(priority, false);
        }
    }

    pub fn decide(&mut self, current_direction: Direction) -> Direction {
        let mut best = (Direction::North, BusPriority::None);

        for dir in DIRECTIONS {
            let intent = &self.0[dir.index()];
            if intent.get()
                && (intent.get_priority() > best.1
                    || (intent.get_priority() == best.1 && current_direction == dir))
            {
                best = (dir, intent.get_priority());
            }
        }

        best.0
    }

    pub fn reset(&mut self) {
        for intent in &mut self.0 {
            intent.reset();
        }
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

use crate::pipeline_impl::Pipeline;
impl SoundType{
    pub fn match_sound<M>(p: &mut Pipeline<M>) -> [(f32, i32, i32); 2] {
        match p.state.play_sound {
            SoundType::Turn => [(392.00, 350, 100) , (392.00, 350, 100)],
            SoundType::Node => [(392.00, 350, 100) , (392.00, 350, 100)],
            SoundType::Finished => [(392.00, 350, 100) , (392.00, 350, 100)],
            SoundType::None => [(0.0, 0, 0) , (0.0, 0, 0)],
        }
    }
}