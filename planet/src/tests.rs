//! This module (and possible submodules) should contain
//! your tests for your BotPlanet implementation.
//!
//! Our tests use the builtin `#[test]` attribute macro.
//! You MUST NOT change the functions signatures of our tests!
//!
//! You may use `rstest` **for your own tests** and make use of fixtures.
//! See the [rstest documentation](https://docs.rs/rstest) for more info.
//! However, DO NOT change the attribute macro on the provided test functions.

use super::create_planet;
use robolab_bot_base::planet::{BotPlanet, Direction, Node, OutgoingPaths, ShortestPath, Weight};

/// Instantiates the planet data structure and fills it with paths
///
/// ```
/// +--+
/// |  |
/// +-0,3------+
///    |       |
///   0,2-----2,2 (target)
///    |      /
/// +-0,1    /
/// |  |    /
/// +-0,0-1,0
///    |
/// (start)
/// ```
///
fn setup_test_planet() -> Box<dyn BotPlanet> {
    // Initialize your data structure here
    let mut planet = create_planet();
    planet.add_path(((0, 0), Direction::North), ((0, 1), Direction::South), 1);
    planet.add_path(((0, 1), Direction::West), ((0, 0), Direction::South), 1);
    // ...
    planet
}

/// This test should check that the shortest-path algorithm does not get stuck in a loop between two points while
/// searching for a target not reachable nearby
///
/// Result: Target is not reachable
#[test]
#[ignore = "Example test, should not count in final test results"]
fn example_test_target_not_reachable_with_loop() {
    let planet = setup_test_planet();
    assert_eq!(planet.shortest_path((0, 0), (1, 2)), None)
}

/// This test should check that the dictionary returned by "planet.get_paths()" matches the expected structure
#[test]
fn test_integrity() {
    unimplemented!()
}

/// This test should check that an empty planet really is empty
#[test]
fn test_empty_planet() {
    unimplemented!()
}

/// This test should check that the shortest-path algorithm implemented works.
///
/// Requirement: Minimum distance is three nodes (two paths in list returned)
#[test]
fn test_target() {
    unimplemented!()
}

/// This test should check that a target outside the map or at an unexplored node is not reachable
#[test]
fn test_target_not_reachable() {
    unimplemented!()
}

/// This test should check that the shortest-path algorithm implemented returns a shortest path even if there
/// are multiple shortest paths with the same length.
///
/// Requirement: Minimum of two paths with same cost exists, only one is returned by the logic implemented
#[test]
fn test_same_length() {
    unimplemented!()
}

/// This test should check that the shortest-path algorithm does not get stuck in a loop between two points while
/// searching for a target nearby
///
/// Result: Target is reachable
#[test]
fn test_target_with_loop() {
    unimplemented!()
}

/// This test should check that the shortest-path algorithm does not get stuck in a loop between two points while
/// searching for a target not reachable nearby
///
/// Result: Target is not reachable
#[test]
fn test_target_not_reachable_with_loop() {
    unimplemented!()
}
