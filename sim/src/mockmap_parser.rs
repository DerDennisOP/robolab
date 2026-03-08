use movement::sensors::Color;
use robolab_bot_base::planet::Node;
use serde::{Deserialize, Serialize};
use std::fs;

pub type MockMapNodeVec = (f32, f32);
pub type MockMapNode = (MockMapNodeVec, i64);
pub type MockMapNodeDump = (Vec<MockMapNodeVec>, i64);
pub type MockMapPolyline = Vec<MockMapNodeVec>;

#[derive(Serialize, Deserialize, Debug)]
pub(super) struct MockMapDump {
    start: (MockMapNodeVec, i64),
    gridsize: Node,
    nodes: Vec<MockMapNodeDump>,
    edges: Vec<MockMapPolyline>,
    obstacles: Vec<MockMapPolyline>,
}

impl MockMapDump {
    pub fn new(filepath: &str) -> MockMapDump {
        let json_data = fs::read_to_string(filepath).unwrap();
        serde_json::from_str(&json_data).unwrap()
    }

    pub fn average(numbers: Vec<f32>) -> f32 {
        numbers.iter().sum::<f32>() / numbers.len() as f32
    }

    pub fn get_midpoint(points: Vec<MockMapNodeVec>) -> MockMapNodeVec {
        let mid_x = Self::average(points.iter().map(|v| v.0).collect());
        let mid_y = Self::average(points.iter().map(|v| v.1).collect());

        (mid_x, mid_y)
    }

    pub fn get_start(&self) -> MockMapNode {
        self.start
    }

    pub fn get_nodes(&self) -> Vec<(MockMapNodeVec, Color)> {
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

    pub fn get_obstacles(&self) -> Vec<MockMapNodeVec> {
        self.obstacles
            .iter()
            .map(|v| {
                Self::get_midpoint(v.clone())
            })
            .collect()
    }

    pub fn get_edges(&self) -> Vec<Vec<MockMapNodeVec>> {
        self.edges.clone()
    }

    pub fn get_gridsize(&self) -> Node {
        self.gridsize
    }
}
