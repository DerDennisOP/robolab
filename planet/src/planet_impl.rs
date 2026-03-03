use std::collections::HashMap;

use robolab_bot_base::RlPlanet;
use robolab_bot_base::planet::{BotPlanet, Direction, Node, OutgoingPaths, ShortestPath, Weight};
#[allow(unused_imports)]
use tracing::{debug, error, info, trace, warn};

/// Contains the representation of the map and provides certain functions to manipulate or extend
/// it according to the specifications
#[derive(Debug, Clone, RlPlanet)]
pub(super) struct Planet {
    // paths: _,
}

impl BotPlanet for Planet {
    // WARN: DO NOT EDIT FUNCTION SIGNATURE.
    // You can edit the body of this function however you want but the function signature MUST NOT be changed.
    fn add_path(&mut self, start: (Node, Direction), target: (Node, Direction), weight: Weight) {
        unimplemented!("Planet::add_path(start={start:?}, target={target:?}, weight={weight:?})")
    }

    // WARN: DO NOT EDIT FUNCTION SIGNATURE.
    // You can edit the body of this function however you want but the function signature MUST NOT be changed.
    fn get_paths(&self) -> HashMap<Node, OutgoingPaths> {
        unimplemented!("Planet::get_paths()")
    }

    // WARN: DO NOT EDIT FUNCTION SIGNATURE.
    // You can edit the body of this function however you want but the function signature MUST NOT be changed.
    fn shortest_path(&self, start: Node, target: Node) -> Option<ShortestPath> {
        unimplemented!("Planet::shortest_path(start={start:?}, target={target:?})")
    }
}

impl Planet {
    pub(crate) fn new() -> Self {
        Self {}
    }
}
