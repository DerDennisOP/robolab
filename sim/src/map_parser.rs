use movement::movement_impl::Color;
use robolab_bot_base::planet::Node;
use serde::{Deserialize, Serialize};
use std::fs;

type NodeDump = (f32, f32);
type MapNodeDump = (Vec<NodeDump>, u64);
type MapPolylineDump = Vec<NodeDump>;

#[derive(Serialize, Deserialize, Debug)]
pub(super) struct MapDump {
    start: (NodeDump, u64),
    gridsize: Node,
    nodes: Vec<MapNodeDump>,
    edges: Vec<MapPolylineDump>,
}

impl MapDump {
    pub fn new(filepath: &str) -> MapDump {
        let json_data = fs::read_to_string(filepath).unwrap();
        serde_json::from_str(&json_data).unwrap()
    }

    pub fn average(numbers: Vec<f32>) -> i64 {
        (numbers.iter().sum::<f32>() / numbers.len() as f32).round() as i64
    }

    pub fn get_midpoint(points: Vec<NodeDump>) -> Node {
        let mid_x = Self::average(points.iter().map(|v| v.0).collect());
        let mid_y = Self::average(points.iter().map(|v| v.1).collect());

        (mid_x, mid_y)
    }

    pub fn get_start(&self) -> (Node, u64) {
        let v = self.start;
        ((v.0.0.round() as i64, v.0.1.round() as i64), v.1)
    }

    pub fn get_centered_nodes(&self) -> Vec<(Node, Color)> {
        self.nodes
            .iter()
            .map(|v| {
                let color = match v.1 {
                    0 => Ok(Color::Red),
                    1 => Ok(Color::Blue),
                    _ => Err(()),
                }
                .unwrap();

                (Self::get_midpoint(v.0.clone()), color)
            })
            .collect()
    }

    pub fn get_edges(&self) -> Vec<Vec<Node>> {
        self.edges
            .iter()
            .map(|node| {
                node.iter()
                    .map(|v| (v.0.round() as i64, v.1.round() as i64))
                    .collect()
            })
            .collect()
    }

    pub fn get_gridsize(&self) -> Node {
        self.gridsize
    }
}
