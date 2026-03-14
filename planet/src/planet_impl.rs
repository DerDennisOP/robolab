use bus::bus::{
    BotMovementStatus, BotPossiblePath, BotPossiblePaths, BusPriority, MessagePath,
    MessagePathSelect, TargetMessageType,
};
use bus::cmp::*;
use bus::markers::{CommReceiveMessage, MapUpdate};
use bus::pipeline_impl::Pipeline;
use robolab_bot_base::planet::{BotPlanet, Direction};
use std::cmp::Ordering;
use std::collections::{BinaryHeap, HashMap};

type Node = (i32, i32);
type Weight = i32;
type OutgoingPaths = HashMap<Direction, (Node, Direction, Weight)>;
type ShortestPath = Vec<(Node, Direction)>;

#[derive(Copy, Clone, Eq, PartialEq, Debug)]
struct DijkstraNode {
    pub position: Node,
    pub current_cost: Weight,
}

impl Ord for DijkstraNode {
    fn cmp(&self, other: &Self) -> Ordering {
        other
            .current_cost
            .cmp(&self.current_cost)
            .then_with(|| self.position.cmp(&other.position))
    }
}

impl PartialOrd for DijkstraNode {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

#[derive(Default, Debug, Clone)]
pub struct Planet {
    paths: HashMap<Node, OutgoingPaths>,
    nodes: HashMap<Node, (BotPossiblePaths, bool)>,
    cache_path: Option<ShortestPath>,
    next_direction: Option<Direction>,
}

impl BotPlanet for Planet {
    fn add_path(
        &mut self,
        start: ((i64, i64), Direction),
        target: ((i64, i64), Direction),
        weight: i64,
    ) {
        let convert_to_i32 = |v: ((i64, i64), Direction)| -> (Node, Direction) {
            ((v.0.0 as i32, v.0.1 as i32), v.1)
        };
        self.add_path(convert_to_i32(start), convert_to_i32(target), weight as i32)
    }

    fn get_paths(&self) -> HashMap<(i64, i64), robolab_bot_base::planet::OutgoingPaths> {
        let convert_from_i32 = |v: (Node, Direction, Weight)| -> ((i64, i64), Direction, i64) {
            ((v.0.0 as i64, v.0.1 as i64), v.1, v.2 as i64)
        };
        let paths = self.get_paths();

        let mut out_paths: HashMap<(i64, i64), robolab_bot_base::planet::OutgoingPaths> =
            HashMap::new();
        for k in paths.keys() {
            let p = paths.get(k).unwrap();

            let mut out_paths2: robolab_bot_base::planet::OutgoingPaths = HashMap::new();
            for k2 in p.keys() {
                let p2 = p.get(k2).unwrap();
                out_paths2.insert(*k2, convert_from_i32(*p2));
            }

            out_paths.insert((k.0 as i64, k.1 as i64), out_paths2);
        }

        out_paths
    }

    fn shortest_path(
        &self,
        start: (i64, i64),
        target: (i64, i64),
    ) -> Option<robolab_bot_base::planet::ShortestPath> {
        let spaths = self.shortest_path(
            (start.0 as i32, start.1 as i32),
            (target.0 as i32, target.1 as i32),
        );

        if let Some(paths) = spaths {
            let mut out_paths: robolab_bot_base::planet::ShortestPath = Vec::new();

            for p in paths {
                out_paths.push(((p.0.0 as i64, p.0.1 as i64), p.1))
            }

            return Some(out_paths);
        }

        None
    }
}

fn reconstruct_path(
    came_from: HashMap<Node, (Node, Direction)>,
    target_node: Node,
) -> ShortestPath {
    let mut path = Vec::new();
    let mut current_node = target_node;

    while let Some(&(prev_node, direction)) = came_from.get(&current_node) {
        path.push((prev_node, direction));
        current_node = prev_node;
    }

    path
}

impl Planet {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add_path(
        &mut self,
        start: (Node, Direction),
        target: (Node, Direction),
        weight: Weight,
    ) {
        let mut add_path_directional =
            |from: (Node, Direction), to: (Node, Direction), w: Weight| {
                self.paths
                    .entry(from.0)
                    .or_default()
                    .insert(from.1, (to.0, to.1, w));
            };

        add_path_directional(start, target, weight);
        add_path_directional(target, start, weight);
    }

    pub fn get_paths(&self) -> HashMap<Node, OutgoingPaths> {
        self.paths.clone()
    }

    pub fn shortest_path(&self, start: Node, target: Node) -> Option<ShortestPath> {
        self.dijkstra(start, target)
    }

    fn dijkstra(&self, start: Node, target: Node) -> Option<ShortestPath> {
        let mut open_set = BinaryHeap::new();
        let mut came_from: HashMap<Node, (Node, Direction)> = HashMap::new();
        let mut current_costs: HashMap<Node, Weight> = HashMap::new();

        open_set.push(DijkstraNode {
            position: start,
            current_cost: 0,
        });

        current_costs.insert(start, 0);

        while let Some(DijkstraNode {
            position,
            current_cost,
        }) = open_set.pop()
        {
            if position == target {
                return Some(reconstruct_path(came_from, target));
            }

            if current_cost > *current_costs.get(&position).unwrap_or(&Weight::MAX) {
                continue;
            }

            for (neighbor_pos, weight, direction) in self.get_neighbors(position) {
                if weight == -1 {
                    continue;
                }

                let tentative_cost = current_cost + weight;
                let best_neighbor_cost = *current_costs.get(&neighbor_pos).unwrap_or(&Weight::MAX);

                if tentative_cost < best_neighbor_cost {
                    came_from.insert(neighbor_pos, (position, direction));
                    current_costs.insert(neighbor_pos, tentative_cost);
                    open_set.push(DijkstraNode {
                        position: neighbor_pos,
                        current_cost: tentative_cost,
                    });
                }
            }
        }
        None
    }

    fn calculate_path_cost(&self, path: &ShortestPath) -> Weight {
        let mut cost = 0;

        for (node, dir) in path {
            if let Some((_, _, weight)) = self.paths.get(node).and_then(|p| p.get(dir)) {
                cost += weight;
            }
        }

        cost
    }

    fn get_shortest_path_to_unexplored(&self, start: Node) -> Option<ShortestPath> {
        let mut best_path: Option<ShortestPath> = None;
        let mut best_cost = Weight::MAX;

        for (node, paths) in &self.nodes {
            let has_unexplored = !paths.1
                || paths.0.0 == BotPossiblePath::Unexplored
                || paths.0.1 == BotPossiblePath::Unexplored
                || paths.0.2 == BotPossiblePath::Unexplored
                || paths.0.3 == BotPossiblePath::Unexplored;

            if !has_unexplored || *node == start {
                continue;
            }

            if let Some(path) = self.shortest_path(start, *node) {
                let cost = self.calculate_path_cost(&path);

                if cost < best_cost {
                    best_cost = cost;
                    best_path = Some(path);
                }
            }
        }

        best_path
    }

    fn get_neighbors(&self, node: Node) -> Vec<(Node, Weight, Direction)> {
        self.paths
            .get(&node)
            .map(|out_paths| {
                out_paths
                    .iter()
                    .map(|(&dir, &(target_node, _, weight))| (target_node, weight, dir))
                    .collect()
            })
            .unwrap_or_default()
    }

    fn reverse_direction(direction: Direction) -> Direction {
        match direction {
            Direction::North => Direction::South,
            Direction::East => Direction::West,
            Direction::South => Direction::North,
            Direction::West => Direction::East,
        }
    }

    //Update Functions

    fn handle_path_follow_done<M, I>(&mut self, p: &mut Pipeline<M>) -> bool
    where
        M: NotIn<MapUpdate> + Contains<CommReceiveMessage, I>,
    {
        if !p.state.has_send_ready {
            p.state.communication_status.send_ready = true;
            p.state.communication_status.send_test_planet = true;
            return true;
        }

        if p.state.obstacle_found {
            p.state.obstacle_found = false;

            p.state.communication_status.send_path = Some(MessagePath {
                start: p.state.last_node,
                end: p.state.last_node,
                is_blocked: true,
            });

            return true;
        }

        p.state.communication_status.send_path = Some(MessagePath {
            start: p.state.last_node,
            end: (
                p.state.position.0,
                Self::reverse_direction(p.state.position.1),
            ),
            is_blocked: false,
        });

        true
    }

    fn handle_maybe_scanning_node<M, I>(&mut self, p: &mut Pipeline<M>) -> bool
    where
        M: NotIn<MapUpdate> + Contains<CommReceiveMessage, I>,
    {
        if let Some(receive_path) = p.state.communication_status.receive_path {
            p.state.position.0 = receive_path.end.0;
            p.state.position.1 = Self::reverse_direction(receive_path.end.1);

            let mut current_node = if let Some(node) = self.nodes.get(&p.state.position.0) {
                *node
            } else {
                Default::default()
            };

            match receive_path.end.1 {
                Direction::North => {
                    current_node.0.0 = BotPossiblePath::Explored;
                    p.intent.direction.north.set(BusPriority::Medium, false);
                }
                Direction::East => {
                    current_node.0.1 = BotPossiblePath::Explored;
                    p.intent.direction.east.set(BusPriority::Medium, false);
                }
                Direction::South => {
                    current_node.0.2 = BotPossiblePath::Explored;
                    p.intent.direction.south.set(BusPriority::Medium, false);
                }
                Direction::West => {
                    current_node.0.3 = BotPossiblePath::Explored;
                    p.intent.direction.west.set(BusPriority::Medium, false);
                }
            }

            self.nodes.insert(p.state.position.0, current_node);

            self.add_path(receive_path.start, receive_path.end, receive_path.weight);

            p.state.movement_status = if let Some(n) = self.nodes.get(&p.state.position.0)
                && n.1
            {
                BotMovementStatus::ScanningNodeDone
            } else {
                BotMovementStatus::ScanningNode
            };

            return true;
        }

        false
    }

    fn handle_scanning_node_done<M, I>(&mut self, p: &mut Pipeline<M>) -> bool
    where
        M: NotIn<MapUpdate> + Contains<CommReceiveMessage, I>,
    {
        if p.state.communication_status.send_path_select.0 {
            p.state.communication_status.receive_message = true;
            return true;
        }

        if p.state.communication_status.receive_path_select {
            p.state.communication_status.receive_path_select = false;
            p.state.upcomming_direction = p.intent.direction.decide(p.state.position.1);

            if let Some(path) = &self.cache_path
                && let Some(next_direction) = self.next_direction
                && p.state.upcomming_direction != next_direction
            {
                let target = self
                    .paths
                    .get(&path.last().unwrap().0)
                    .unwrap()
                    .get(&path.last().unwrap().1)
                    .unwrap();

                p.state.target.0 = Some(target.0);
                self.cache_path = None;
            }

            p.intent.direction.reset();

            match p.state.upcomming_direction {
                Direction::North => {
                    self.nodes.get_mut(&p.state.position.0).unwrap().0.0 =
                        BotPossiblePath::Explored;
                }
                Direction::East => {
                    self.nodes.get_mut(&p.state.position.0).unwrap().0.1 =
                        BotPossiblePath::Explored;
                }
                Direction::South => {
                    self.nodes.get_mut(&p.state.position.0).unwrap().0.2 =
                        BotPossiblePath::Explored;
                }
                Direction::West => {
                    self.nodes.get_mut(&p.state.position.0).unwrap().0.3 =
                        BotPossiblePath::Explored;
                }
            }

            p.state.movement_status = BotMovementStatus::PathFollowStart;

            return true;
        }

        false
    }

    fn check_target<M>(&mut self, p: &mut Pipeline<M>) -> bool {
        if let Some(target) = p.state.target.0 {
            if p.state.target.1 && p.state.position.0 == target {
                p.state.communication_status.send_target_message =
                    Some(TargetMessageType::TargetReached);

                p.state.movement_status = BotMovementStatus::Idle;

                return true;
            }

            self.cache_path = self.shortest_path(p.state.position.0, target);
            p.state.target.0 = None;
        }

        false
    }

    fn handle_exploration<M>(
        &mut self,
        p: &mut Pipeline<M>,
        current_node: (BotPossiblePaths, bool),
    ) -> bool {
        let is_explored = current_node.1
            && current_node.0.0 != BotPossiblePath::Unexplored
            && current_node.0.1 != BotPossiblePath::Unexplored
            && current_node.0.2 != BotPossiblePath::Unexplored
            && current_node.0.3 != BotPossiblePath::Unexplored;

        if is_explored {
            if let Some(path) = self.get_shortest_path_to_unexplored(p.state.position.0) {
                p.state.target.1 = false;
                self.cache_path = Some(path);
            }

            let has_unexplored = self.nodes.iter().any(|v| {
                !v.1.1
                    || v.1.0.0 == BotPossiblePath::Unexplored
                    || v.1.0.1 == BotPossiblePath::Unexplored
                    || v.1.0.2 == BotPossiblePath::Unexplored
                    || v.1.0.3 == BotPossiblePath::Unexplored
            });

            if !has_unexplored {
                p.state.communication_status.send_target_message =
                    Some(TargetMessageType::ExplorationCompleted);

                p.state.movement_status = BotMovementStatus::Idle;

                return true;
            }
        }

        false
    }

    fn follow_cached_path<M>(&mut self, p: &mut Pipeline<M>) -> bool {
        if let Some(path) = self.cache_path.as_mut() {
            if let Some(next_direction) = path.pop() {
                p.intent.direction.dominate(BusPriority::Medium);

                self.next_direction = Some(next_direction.1);

                match next_direction.1 {
                    Direction::North => {
                        p.intent.direction.north.set(BusPriority::Medium, true);
                    }
                    Direction::East => {
                        p.intent.direction.east.set(BusPriority::Medium, true);
                    }
                    Direction::South => {
                        p.intent.direction.south.set(BusPriority::Medium, true);
                    }
                    Direction::West => {
                        p.intent.direction.west.set(BusPriority::Medium, true);
                    }
                }
            } else {
                self.cache_path = None;

                if p.state.target.1 {
                    p.state.communication_status.send_target_message =
                        Some(TargetMessageType::TargetReached);

                    p.state.movement_status = BotMovementStatus::Idle;

                    return true;
                }
            }
        }

        false
    }

    fn send_path_select<M>(&mut self, p: &mut Pipeline<M>) {
        p.state.communication_status.send_path_select.1 = Some(MessagePathSelect {
            start: (
                p.state.position.0,
                p.intent.direction.decide(p.state.position.1),
            ),
        });
    }

    fn update_node_from_scan<M>(&mut self, p: &mut Pipeline<M>) -> (BotPossiblePaths, bool) {
        let mut current_node = if let Some(node) = self.nodes.get(&p.state.position.0) {
            *node
        } else {
            Default::default()
        };

        current_node.1 = true;

        if p.state.current_node.0 == BotPossiblePath::NoPath {
            current_node.0.0 = BotPossiblePath::NoPath;
        }

        if p.state.current_node.1 == BotPossiblePath::NoPath {
            current_node.0.1 = BotPossiblePath::NoPath;
        }

        if p.state.current_node.2 == BotPossiblePath::NoPath {
            current_node.0.2 = BotPossiblePath::NoPath;
        }

        if p.state.current_node.3 == BotPossiblePath::NoPath {
            current_node.0.3 = BotPossiblePath::NoPath;
        }

        if !p.state.has_send_ready {
            match Self::reverse_direction(p.state.init.start.1) {
                Direction::North => current_node.0.0 = BotPossiblePath::NoPath,
                Direction::East => current_node.0.1 = BotPossiblePath::NoPath,
                Direction::South => current_node.0.2 = BotPossiblePath::NoPath,
                Direction::West => current_node.0.3 = BotPossiblePath::NoPath,
            }

            p.state.has_send_ready = true;
        }

        self.nodes.insert(p.state.position.0, current_node);
        p.state.current_node = Default::default();

        current_node
    }

    fn handle_new_paths<M>(&mut self, p: &mut Pipeline<M>) {
        for msg_path in p
            .state
            .communication_status
            .receive_path_unveiled
            .into_iter()
            .flatten()
        {
            self.add_path(msg_path.start, msg_path.end, msg_path.weight);

            if self.nodes.contains_key(&msg_path.start.0) {
                self.nodes.insert(msg_path.start.0, Default::default());
            }

            let mut start_node: (BotPossiblePaths, bool) =
                if let Some(node) = self.nodes.get(&p.state.position.0) {
                    *node
                } else {
                    Default::default()
                };

            match msg_path.start.1 {
                Direction::North => start_node.0.0 = BotPossiblePath::Explored,
                Direction::East => start_node.0.1 = BotPossiblePath::Explored,
                Direction::South => start_node.0.2 = BotPossiblePath::Explored,
                Direction::West => start_node.0.3 = BotPossiblePath::Explored,
            }

            self.nodes.insert(msg_path.start.0, start_node);

            if msg_path.start.0.0 == msg_path.end.0.0
                && msg_path.start.0.1 == msg_path.end.0.1
                && msg_path.start.1 == msg_path.end.1
            {
                continue;
            }

            if self.nodes.contains_key(&msg_path.end.0) {
                self.nodes.insert(msg_path.end.0, Default::default());
            }

            let mut end_node: (BotPossiblePaths, bool) =
                if let Some(node) = self.nodes.get(&p.state.position.0) {
                    *node
                } else {
                    Default::default()
                };

            match msg_path.end.1 {
                Direction::North => end_node.0.0 = BotPossiblePath::Explored,
                Direction::East => end_node.0.1 = BotPossiblePath::Explored,
                Direction::South => end_node.0.2 = BotPossiblePath::Explored,
                Direction::West => end_node.0.3 = BotPossiblePath::Explored,
            }

            self.nodes.insert(msg_path.end.0, end_node);
        }

        p.state
            .communication_status
            .receive_path_unveiled
            .fill(None);
    }

    pub fn update<M, I>(&mut self, mut p: Pipeline<M>) -> Pipeline<(MapUpdate, M)>
    where
        M: NotIn<MapUpdate> + Contains<CommReceiveMessage, I>,
    {
        if p.state.movement_status == BotMovementStatus::PathFollow {
            return Pipeline::resolve(p);
        }

        self.handle_new_paths(&mut p);

        //PathFollowDone
        if p.state.movement_status == BotMovementStatus::PathFollowDone
            && !p.state.communication_status.receive_message
        {
            if self.handle_path_follow_done(&mut p) {
                return Pipeline::resolve(p);
            }
        }

        //MaybeScanningNode
        if p.state.movement_status == BotMovementStatus::MaybeScanningNode {
            if self.handle_maybe_scanning_node(&mut p) {
                return Pipeline::resolve(p);
            }
        }

        //ScanningNodeDone
        if p.state.movement_status == BotMovementStatus::ScanningNodeDone {
            if self.handle_scanning_node_done(&mut p) {
                return Pipeline::resolve(p);
            }

            let current_node = self.update_node_from_scan(&mut p);

            if self.check_target(&mut p) {
                return Pipeline::resolve(p);
            }

            if self.handle_exploration(&mut p, current_node) {
                return Pipeline::resolve(p);
            }

            if self.follow_cached_path(&mut p) {
                return Pipeline::resolve(p);
            }

            println!("{:?}", current_node);
            println!("{:?}", p.intent.direction);

            self.send_path_select(&mut p);

            return Pipeline::resolve(p);
        }

        //TurnAroundDone
        if p.state.movement_status == BotMovementStatus::TurnAroundDone {
            p.state.movement_status = BotMovementStatus::PathFollow;
        }

        Pipeline::resolve(p)
    }
}
