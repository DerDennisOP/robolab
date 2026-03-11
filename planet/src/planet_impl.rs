use bus::cmp::*;
use bus::markers::{CommReceiveMessage, MapUpdate};
use bus::pipeline_impl::Pipeline;
use robolab_bot_base::RlPlanet;
use robolab_bot_base::planet::{BotPlanet, Direction, Node, OutgoingPaths, ShortestPath, Weight};
use std::cmp::Ordering;
use std::collections::{BinaryHeap, HashMap};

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

#[derive(Default, Debug, Clone, RlPlanet)]
pub struct Planet {
    paths: HashMap<Node, OutgoingPaths>,
}

impl BotPlanet for Planet {
    fn add_path(&mut self, start: (Node, Direction), target: (Node, Direction), weight: Weight) {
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

    fn get_paths(&self) -> HashMap<Node, OutgoingPaths> {
        self.paths.clone()
    }

    fn shortest_path(&self, start: Node, target: Node) -> Option<ShortestPath> {
        self.astar(start, target)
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

    fn astar(&self, start: Node, target: Node) -> Option<ShortestPath> {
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

    pub fn update<M, I>(&mut self, mut p: Pipeline<M>) -> Pipeline<(MapUpdate, M)>
    where
        M: NotIn<MapUpdate> + Contains<CommReceiveMessage, I>,
    {
        if let Some(msg_path) = p.state.communication_status.receive_path {
            self.add_path(msg_path.start, msg_path.end, msg_path.weight);

            p.state.communication_status.receive_path = None;
        }

        Pipeline::resolve(p)
    }
}
