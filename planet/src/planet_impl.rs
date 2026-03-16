use bus::bus::{
    BotMovementStatus, BotPossiblePath, BotPossiblePaths, BusPriority, MessagePath,
    MessagePathSelect, TargetMessageType,
};
use bus::bus::{DIRECTIONS, Direction};
use bus::cmp::*;
use bus::markers::{CommReceiveMessage, MapUpdate};
use bus::pipeline_impl::Pipeline;
use robolab_bot_base::planet::{BotPlanet, Direction as BotPlanetDirection};
use std::cmp::Ordering;
use std::collections::{BinaryHeap, HashMap, HashSet};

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
        start: ((i64, i64), BotPlanetDirection),
        target: ((i64, i64), BotPlanetDirection),
        weight: i64,
    ) {
        let convert_to_i32 = |v: ((i64, i64), BotPlanetDirection)| -> (Node, Direction) {
            ((v.0.0 as i32, v.0.1 as i32), v.1.into())
        };
        self.add_path(convert_to_i32(start), convert_to_i32(target), weight as i32)
    }

    fn get_paths(&self) -> HashMap<(i64, i64), robolab_bot_base::planet::OutgoingPaths> {
        let convert_from_i32 =
            |v: (Node, Direction, Weight)| -> ((i64, i64), BotPlanetDirection, i64) {
                ((v.0.0 as i64, v.0.1 as i64), v.1.into(), v.2 as i64)
            };
        let paths = self.get_paths();

        paths
            .iter()
            .map(|(k, p)| {
                let inner: robolab_bot_base::planet::OutgoingPaths = p
                    .iter()
                    .map(|(k2, &p2)| ((*k2).into(), convert_from_i32(p2)))
                    .collect();
                ((k.0 as i64, k.1 as i64), inner)
            })
            .collect()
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

        spaths.map(|paths| {
            paths
                .into_iter()
                .map(|p| ((p.0.0 as i64, p.0.1 as i64), p.1.into()))
                .collect()
        })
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
        self.dijkstra(start, &[target])
    }

    fn dijkstra(&self, start: Node, targets: &[Node]) -> Option<ShortestPath> {
        let target_set: HashSet<Node> = targets.iter().copied().collect();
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
            if target_set.contains(&position) {
                return Some(reconstruct_path(came_from, position));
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
        let targets: Vec<Node> = self
            .nodes
            .iter()
            .filter(|&(&node, paths)| {
                let has_unexplored = !paths.1
                    || DIRECTIONS
                        .iter()
                        .any(|&d| paths.0[d] == BotPossiblePath::Unexplored);
                has_unexplored && node != start
            })
            .map(|(&node, _)| node)
            .collect();

        self.dijkstra(start, &targets)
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
            end: (p.state.position.0, p.state.position.1.reverse()),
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
            p.state.position.1 = receive_path.end.1.reverse();

            let mut current_node = self
                .nodes
                .get(&p.state.position.0)
                .copied()
                .unwrap_or_default();

            let dir = receive_path.end.1;
            current_node.0[dir] = BotPossiblePath::Explored;
            p.intent.direction.set(dir, BusPriority::Medium, false);

            self.nodes.insert(p.state.position.0, current_node);

            self.add_path(receive_path.start, receive_path.end, receive_path.weight);

            p.state.movement_status = if let Some(n) = self.nodes.get(&p.state.position.0)
                && n.1
            {
                for dir in DIRECTIONS {
                    if current_node.0[dir] == BotPossiblePath::Unexplored {
                        p.intent.direction.set(dir, BusPriority::Medium, true);
                    }
                }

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
                if let Some((last_node, last_dir)) = path.last() {
                    let target = self.paths[last_node][last_dir].0;

                    println!("SETTING TARGET -> {:?}", target);

                    p.state.target.0 = Some(target);
                }

                self.cache_path = None;
            }

            p.intent.direction.reset();

            let node = self.nodes.entry(p.state.position.0).or_default();
            node.0[p.state.upcomming_direction] = BotPossiblePath::Explored;

            p.state.movement_status = BotMovementStatus::PathFollowStart;

            return true;
        }

        false
    }

    fn check_target<M>(&mut self, p: &mut Pipeline<M>) -> bool {
        if let Some(target) = p.state.target.0 {

            println!(
                "CHECK TARGET -> current: {:?}, target: {:?}",
                p.state.position.0, target
            );



            if p.state.target.1 && p.state.position.0 == target {
                p.state.communication_status.send_target_message =
                    Some(TargetMessageType::TargetReached);

                p.state.movement_status = BotMovementStatus::Idle;

                p.state.target.0 = None;
                self.cache_path = None;

                return true;
            }
            if self.cache_path.is_none() {
                if let Some(path) = self.shortest_path(p.state.position.0, target) {
                    if !path.is_empty() {
                        println!("PATH TO TARGET FOUND");
                        self.next_direction = Some(path[0].1);
                        p.intent.direction.set(path[0].1, BusPriority::High, true);
                        self.cache_path = Some(path);

                        return true;
                    }
                } else {
                    //println!("NO PATH TO TARGET YET");
                }
            }
        }

        false
    }

    fn handle_exploration<M>(
        &mut self,
        p: &mut Pipeline<M>,
        current_node: (BotPossiblePaths, bool),
    ) -> bool {
        let is_explored = current_node.1
            && DIRECTIONS
                .iter()
                .all(|&d| current_node.0[d] != BotPossiblePath::Unexplored);


        if is_explored {
            if let Some(path) = self.get_shortest_path_to_unexplored(p.state.position.0) {

                println!(
                    "GLOBAL EXPLORATION -> path to unexplored node found: {:?}",
                    path
                );

                p.state.target.1 = false;
                self.cache_path = Some(path);
                //self.cache_path = Some(path.into_iter().rev().collect());

                return self.follow_cached_path(p);
            }

            let has_unexplored = self.nodes.iter().any(|v| {
                !v.1.1
                    || DIRECTIONS
                        .iter()
                        .any(|&d| v.1.0[d] == BotPossiblePath::Unexplored)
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

                println!(
                    "FOLLOWING PATH -> next step: {:?}, remaining: {:?}",
                    next_direction,
                    path
                );

                p.intent.direction.dominate(BusPriority::Medium);

                self.next_direction = Some(next_direction.1);

                p.intent
                    .direction
                    .set(next_direction.1, BusPriority::Medium, true);
            } else {
                self.cache_path = None;
                self.next_direction = None;

                if let Some(target) = p.state.target.0 {
                    if p.state.position.0 == target && p.state.target.1 {
                        p.state.communication_status.send_target_message =
                            Some(TargetMessageType::TargetReached);
                        p.state.movement_status = BotMovementStatus::Idle;
                        p.state.target.0 = None;
                        return true;
                    } else if let Some(new_path) = self.shortest_path(p.state.position.0, target) {
                        self.cache_path = Some(new_path.into_iter().rev().collect());
                        return true;
                    }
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
        let mut current_node = self
            .nodes
            .get(&p.state.position.0)
            .copied()
            .unwrap_or_default();

        current_node.1 = true;

        for dir in DIRECTIONS {
            if p.state.current_node[dir] == BotPossiblePath::NoPath {
                current_node.0[dir] = BotPossiblePath::NoPath;
            }
        }

        if !p.state.has_send_ready {
            current_node.0[p.state.position.1.reverse()] = BotPossiblePath::NoPath;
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

            self.nodes.entry(msg_path.start.0).or_default().0[msg_path.start.1] =
                BotPossiblePath::Explored;

            if msg_path.start == msg_path.end {
                continue;
            }

            self.nodes.entry(msg_path.end.0).or_default().0[msg_path.end.1] =
                BotPossiblePath::Explored;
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
            && self.handle_path_follow_done(&mut p)
        {
            return Pipeline::resolve(p);
        }

        //MaybeScanningNode
        if p.state.movement_status == BotMovementStatus::MaybeScanningNode
            && self.handle_maybe_scanning_node(&mut p)
        {
            return Pipeline::resolve(p);
        }

        //ScanningNodeDone
        if p.state.movement_status == BotMovementStatus::ScanningNodeDone {
            if self.handle_scanning_node_done(&mut p) {
                return Pipeline::resolve(p);
            }

            let current_node = self.update_node_from_scan(&mut p);

            /*
            if let Some(path) = &self.cache_path {
                println!("FOLLOWING cached path, next step: {:?}", path.last());
            } else if let Some(target) = p.state.target.0 {
                println!("SEARCHING path to target {:?}", target);
            } else {
                println!("Idle / waiting for new targets");
            }



            if self.check_target(&mut p)
                || self.follow_cached_path(&mut p)
                || self.handle_exploration(&mut p, current_node)
            {
                return Pipeline::resolve(p);
            }

            println!("{:?}", self.nodes);

            let node_data = self.nodes.get(&p.state.position.0).unwrap();

            // Finde die erste Unexplored-Richtung
            let chosen_unexplored = DIRECTIONS
                .iter()
                .copied()
                .find(|&dir| node_data.0[dir] == BotPossiblePath::Unexplored);

            if let Some(dir) = chosen_unexplored {
                // Nur lokale unexplored aktivieren
                for d in DIRECTIONS {
                    p.intent.direction.set(d, BusPriority::Medium, d == dir);
                }

                let decided_dir = p.intent.direction.decide(p.state.position.1);
                println!(
                    "DEBUG: decided direction before send_path_select: {:?}",
                    decided_dir
                );

                self.send_path_select(&mut p);
                return Pipeline::resolve(p);
            }

            self.send_path_select(&mut p);

            return Pipeline::resolve(p);

             */

            // 1 TARGET
            if self.check_target(&mut p) {
                return Pipeline::resolve(p);
            }

            // 2 GLOBAL PATH WEITERFOLGEN
            if self.follow_cached_path(&mut p) {
                return Pipeline::resolve(p);
            }

            println!("{:?}", self.nodes);

            let node_data = self.nodes.get(&p.state.position.0).unwrap();

            // 3 LOKALE EXPLORATION
            let chosen_unexplored = DIRECTIONS
                .iter()
                .copied()
                .find(|&dir| node_data.0[dir] == BotPossiblePath::Unexplored);

            if let Some(dir) = chosen_unexplored {
                for d in DIRECTIONS {
                    p.intent.direction.set(d, BusPriority::Medium, d == dir);
                }

                self.send_path_select(&mut p);
                return Pipeline::resolve(p);
            }

            // 4 GLOBALE EXPLORATION
            if self.handle_exploration(&mut p, current_node) {
                return Pipeline::resolve(p);
            }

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
