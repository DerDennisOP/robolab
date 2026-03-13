use bus::bus::{
    BotMovementStatus, BotPossiblePath, BotPossiblePaths, BusPriority, MessagePath,
    MessagePathSelect,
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
    unfinshed: HashMap<Node, (BotPossiblePaths, bool)>,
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

    path.reverse();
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

    pub fn update<M, I>(&mut self, mut p: Pipeline<M>) -> Pipeline<(MapUpdate, M)>
    where
        M: NotIn<MapUpdate> + Contains<CommReceiveMessage, I>,
    {
        for msg_path in p
            .state
            .communication_status
            .receive_path_unveiled
            .into_iter()
            .flatten()
        {
            self.add_path(msg_path.start, msg_path.end, msg_path.weight);
        }

        p.state
            .communication_status
            .receive_path_unveiled
            .fill(None);

        if p.state.movement_status == BotMovementStatus::PathFollowDone
            && !p.state.communication_status.receive_message
        {
            println!();

            if !p.state.has_send_ready {
                p.state.communication_status.send_ready = true;
                p.state.communication_status.send_test_planet = true;
                p.state.has_send_ready = true;

                return Pipeline::resolve(p);
            }

            if p.state.obstacle_found {
                p.state.obstacle_found = false;
                p.state.communication_status.send_path = Some(MessagePath {
                    start: p.state.last_node,
                    end: p.state.last_node,
                    is_blocked: true,
                });

                return Pipeline::resolve(p);
            }

            p.state.communication_status.send_path = Some(MessagePath {
                start: p.state.last_node,
                end: (
                    p.state.position.0,
                    Self::reverse_direction(p.state.position.1),
                ),
                is_blocked: false,
            });

            return Pipeline::resolve(p);
        }

        if p.state.movement_status == BotMovementStatus::MaybeScanningNode
            && let Some(receive_path) = p.state.communication_status.receive_path
        {
            p.state.position.0 = receive_path.end.0;
            p.state.position.1 = Self::reverse_direction(receive_path.end.1);

            match receive_path.end.1 {
                Direction::North => {
                    p.state.current_node.0 = BotPossiblePath::Explored;
                    p.intent.direction.north.set(BusPriority::Medium, false);
                }
                Direction::East => {
                    p.state.current_node.1 = BotPossiblePath::Explored;
                    p.intent.direction.east.set(BusPriority::Medium, false);
                }
                Direction::South => {
                    p.state.current_node.2 = BotPossiblePath::Explored;
                    p.intent.direction.south.set(BusPriority::Medium, false);
                }
                Direction::West => {
                    p.state.current_node.3 = BotPossiblePath::Explored;
                    p.intent.direction.west.set(BusPriority::Medium, false);
                }
            }

            p.state.movement_status = BotMovementStatus::ScanningNode;

            self.add_path(receive_path.start, receive_path.end, receive_path.weight);
            // if true read intention form map

            p.state.movement_status = if let Some(n) = self.unfinshed.get(&p.state.position.0)
                && n.1
            {
                BotMovementStatus::ScanningNodeDone
            } else {
                BotMovementStatus::ScanningNode
            };

            return Pipeline::resolve(p);
        }

        if p.state.movement_status == BotMovementStatus::ScanningNodeDone {
            if p.state.communication_status.receive_path_select {
                p.state.communication_status.receive_path_select = false;
                p.state.upcomming_direction = p.intent.direction.decide(p.state.position.1);
                p.intent.direction.reset();

                p.state.movement_status = BotMovementStatus::PathFollowStart;

                return Pipeline::resolve(p);
            }

            self.unfinshed
                .insert(p.state.position.0, (p.state.current_node, true));
            p.state.current_node = Default::default();

            p.state.upcomming_direction = p.intent.direction.decide(p.state.position.1);
            p.state.communication_status.send_path_select = Some(MessagePathSelect {
                start: (p.state.position.0, p.state.upcomming_direction),
            });

            return Pipeline::resolve(p);
        }

        if p.state.movement_status == BotMovementStatus::TurnAroundDone {
            p.state.movement_status = BotMovementStatus::PathFollow;
        }

        // if p.state.movement_status == BotMovementStatus::Idle {
        //     p.state.movement_status = BotMovementStatus::PathFollow;
        // }

        Pipeline::resolve(p)
    }
}
