use crate::map_impl::Map;
use crate::mock_impl::Mock;
use brain::brain_impl::Brain;

use rstest::*;
use std::path::PathBuf;

fn setup_mock(planet_name: &str) -> Mock {
    let mut map = Map::new();
    let planet_path = format!("../data/planets/json/{}.json", planet_name);

    map.parse(&planet_path);

    let bot = Brain::new();
    Mock::new(map, bot)
}

fn check_mock(mock: &mut Mock) {
    loop {
        mock.simulate();

        if mock.check_crashed() {
            break;
        }

        mock.invalidate();
    }
}

#[rstest]
fn test_planet_map(#[files("../data/planets/json/*.json")] path: PathBuf) {
    let planet_name = path.file_stem().unwrap().to_str().unwrap();

    let mut mock = setup_mock(planet_name);
    check_mock(&mut mock);

    assert!(
        !mock.check_crashed(),
        "Bot crashed on Planet: \"{}\"",
        planet_name
    );
}
