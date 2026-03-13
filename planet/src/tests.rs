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
use robolab_bot_base::planet::{BotPlanet, Direction};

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
    let mut planet = create_planet();

    planet.add_path(((0, 0), Direction::North), ((0, 1), Direction::South), 1);
    planet.add_path(((0, 1), Direction::West), ((0, 0), Direction::South), 1);
    planet.add_path(((0, 0), Direction::East), ((1, 0), Direction::West), 1);
    planet.add_path(((1, 0), Direction::North), ((2, 2), Direction::South), 1);
    planet.add_path(((0, 1), Direction::North), ((0, 2), Direction::South), 1);
    planet.add_path(((0, 2), Direction::North), ((0, 3), Direction::South), 1);
    planet.add_path(((0, 2), Direction::East), ((2, 2), Direction::West), 1);
    planet.add_path(((0, 3), Direction::East), ((2, 2), Direction::North), 1);
    planet.add_path(((0, 3), Direction::West), ((0, 3), Direction::North), 1);

    planet
}

/// This test should check that the dictionary returned by "planet.get_paths()" matches the expected structure
#[test]
fn test_integrity() {
    let mut planet = setup_test_planet();
    let paths = planet.get_paths();

    let mut expected_paths = vec![
        (((0, 0), Direction::North), ((0, 1), Direction::South)),
        (((0, 1), Direction::West), ((0, 0), Direction::South)),
        (((0, 0), Direction::East), ((1, 0), Direction::West)),
        (((1, 0), Direction::North), ((2, 2), Direction::South)),
        (((0, 1), Direction::North), ((0, 2), Direction::South)),
        (((0, 2), Direction::North), ((0, 3), Direction::South)),
        (((0, 2), Direction::East), ((2, 2), Direction::West)),
        (((0, 3), Direction::East), ((2, 2), Direction::North)),
        (((0, 3), Direction::West), ((0, 3), Direction::North)),
    ];

    expected_paths.append(&mut expected_paths.iter().map(|v| (v.1, v.0)).collect());

    for (k, v) in expected_paths {
        let result = paths.get(&k.0).unwrap().get(&k.1).unwrap();
        assert!(result.0 == v.0, "unexpected Node!");
        assert!(result.1 == v.1, "unexpected Direction!");
    }

    planet.add_path(((0, 3), Direction::West), ((0, 3), Direction::North), -1);
    assert!(
        planet
            .get_paths()
            .get(&(0, 3))
            .unwrap()
            .get(&Direction::West)
            .unwrap()
            .2
            == -1,
        "expected weight -1"
    );

    planet.add_path(((0, 3), Direction::West), ((0, 3), Direction::North), 1);
    assert!(
        planet
            .get_paths()
            .get(&(0, 3))
            .unwrap()
            .get(&Direction::West)
            .unwrap()
            .2
            == 1,
        "expected weight 1"
    );
}

/// This test should check that an empty planet really is empty
#[test]
fn test_empty_planet() {
    let planet = create_planet();
    assert!(
        planet.get_paths().keys().len() == 0,
        "EmptyPlanet not empty"
    )
}

/// This test should check that the shortest-path algorithm implemented works.
///
/// Requirement: Minimum distance is three nodes (two paths in list returned)
#[test]
fn test_target() {
    let mut planet = setup_test_planet();
    planet.add_path(((0, 1), Direction::East), ((2, 2), Direction::East), -1);

    let start_node = (0, 0);
    let target_node = (2, 2);

    let mut shortest_path = planet.shortest_path(start_node, target_node).unwrap();

    assert!(shortest_path.len() == 2, "shortest path should be 2 nodes");
    assert!(
        shortest_path.pop().unwrap() == ((0, 0), Direction::East),
        "shortest path should be going via (0, 0)"
    );
    assert!(
        shortest_path.pop().unwrap() == ((1, 0), Direction::North),
        "shortest path should be going via (1, 0)"
    );
}

/// This test should check that a target outside the map or at an unexplored node is not reachable
#[test]
fn test_target_not_reachable() {
    let mut planet = setup_test_planet();
    planet.add_path(((2, 3), Direction::East), ((2, 3), Direction::West), 1);

    let start_node = (0, 0);
    let target_node = (2, 3);

    let shortest_path = planet.shortest_path(start_node, target_node);

    assert!(shortest_path.is_none(), "shortest path should be None");
}

/// This test should check that the shortest-path algorithm implemented returns a shortest path even if there
/// are multiple shortest paths with the same length.
///
/// Requirement: Minimum of two paths with same cost exists, only one is returned by the logic implemented
#[test]
fn test_same_length() {
    let mut planet = setup_test_planet();
    planet.add_path(((2, 2), Direction::East), ((0, 1), Direction::East), 1);

    let start_node = (0, 0);
    let target_node = (2, 2);

    let mut shortest_path = planet.shortest_path(start_node, target_node).unwrap();

    let node_a = shortest_path.pop().unwrap();
    let node_b = shortest_path.pop().unwrap();

    let correct_route1 =
        (node_a == ((0, 0), Direction::East)) && (node_b == ((1, 0), Direction::North));
    let correct_route2 =
        (node_a == ((0, 0), Direction::North)) && (node_b == ((0, 1), Direction::East));
    let correct_route = correct_route1 || correct_route2;

    assert!(correct_route, "shortest path not found")
}

/// This test should check that the shortest-path algorithm does not get stuck in a loop between two points while
/// searching for a target nearby
///
/// Result: Target is reachable
#[test]
fn test_target_with_loop() {
    let mut planet = create_planet();
    planet.add_path(((0, 0), Direction::North), ((0, 1), Direction::South), 2);
    planet.add_path(((0, 1), Direction::East), ((0, 1), Direction::West), 1);
    planet.add_path(((0, 1), Direction::North), ((0, 2), Direction::South), 2);

    let start_node = (0, 0);
    let target_node = (0, 2);

    let shortest_path = planet.shortest_path(start_node, target_node).unwrap();
    assert!(shortest_path.len() == 2, "shortest path should be 2 nodes");
}

/// This test should check that the shortest-path algorithm does not get stuck in a loop between two points while
/// searching for a target not reachable nearby
///
/// Result: Target is not reachable
#[test]
fn test_target_not_reachable_with_loop() {
    let mut planet = create_planet();
    planet.add_path(((0, 0), Direction::North), ((0, 1), Direction::South), 2);
    planet.add_path(((0, 1), Direction::East), ((0, 1), Direction::West), 1);
    planet.add_path(((0, 2), Direction::North), ((0, 2), Direction::South), 2);

    let start_node = (0, 0);
    let target_node = (0, 2);

    let shortest_path = planet.shortest_path(start_node, target_node);
    assert!(shortest_path.is_none(), "shortest path should be None");
}
