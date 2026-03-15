use crate::mock_impl::Mock;
use crate::mockmap_impl::MockMap;
use brain::brain_impl::Brain;

use rstest::*;
use std::path::PathBuf;

fn setup_mock(planet_name: &str) -> Mock {
    let mut map = MockMap::new();
    let planet_path = format!("../data/planets/json/{}.json", planet_name);

    map.parse(planet_name, Some(planet_path.as_str()));

    let bot = Brain::new();
    Mock::new(map, bot)
}

fn check_mock(mock: &mut Mock) {
    loop {
        mock.simulate(false);

        if mock.check_crashed() {
            break;
        }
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
