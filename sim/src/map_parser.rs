use movement::movement_impl::Color;
use robolab_bot_base::planet::{Direction, Node};
use serde::{Deserialize, Serialize};
use std::fs;

pub type Edge = (Node, Color);
pub type Spline = Vec<Node>;

#[derive(Serialize, Deserialize, Debug)]
struct MapDump {
    start: (Node, Direction),
    nodes: Vec<Edge>,
    edges: Vec<Spline>,
}

pub fn parse_map(filepath: &str) -> MapDump {
    let json_data = fs::read_to_string(filepath).unwrap();
    let map_dump: MapDump = serde_json::from_str(&json_data).unwrap();

    map_dump
}
