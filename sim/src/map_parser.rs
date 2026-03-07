use movement::movement_impl::Color;
use robolab_bot_base::planet::Node;
use serde::{Deserialize, Serialize};
use std::fs;

pub type MapNodeVec = (f32, f32);
pub type MapNode = (MapNodeVec, i64);
pub type MapNodeDump = (Vec<MapNodeVec>, i64);
pub type MapPolyline = Vec<MapNodeVec>;

#[derive(Serialize, Deserialize, Debug)]
pub(super) struct MapDump {
    start: (MapNodeVec, i64),
    gridsize: Node,
    nodes: Vec<MapNodeDump>,
    edges: Vec<MapPolyline>,
}

impl MapDump {
    pub fn new(filepath: &str) -> MapDump {
        let json_data = fs::read_to_string(filepath).unwrap();
        serde_json::from_str(&json_data).unwrap()
    }

    pub fn average(numbers: Vec<f32>) -> f32 {
        numbers.iter().sum::<f32>() / numbers.len() as f32
    }

    pub fn get_midpoint(points: Vec<MapNodeVec>) -> MapNodeVec {
        let mid_x = Self::average(points.iter().map(|v| v.0).collect());
        let mid_y = Self::average(points.iter().map(|v| v.1).collect());

        (mid_x, mid_y)
    }

    pub fn get_start(&self) -> MapNode {
        self.start
    }

    pub fn get_centered_nodes(&self) -> Vec<(MapNodeVec, Color)> {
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

    pub fn get_edges(&self) -> Vec<Vec<MapNodeVec>> {
        self.edges.clone()
    }

    pub fn get_gridsize(&self) -> Node {
        self.gridsize
    }
}
