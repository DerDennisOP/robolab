//! This module (and possible submodules) may contain
//! your tests for parsing MQTT Messages implementation.
//!
//! IMPORTANT: THOSE TESTS ARE NOT REQUIRED FOR THE EXAM AND USED ONLY FOR DEVELOPMENT
//!
//! You may use `rstest` **for your own tests** and make use of fixtures.
//! See the [rstest documentation](https://docs.rs/rstest) for more info.

use super::Message;
use super::create_communication;

#[test]
#[ignore = "This is an example test showing how you could test your message parsing"]
fn example_test_parse_explorer_planet() {
    let mut com = create_communication();
    let json_payload = r#"
      {
        "from": "server",
        "type": "planet",
        "payload": {
          "planetName": "Mebi",
          "startX": 0,
          "startY": 0,
          "startOrientation": 0
        }
      }
    "#;
    let message = com.parse_message("explorer/XXX", json_payload.as_bytes());
    let message = message.unwrap().unwrap();
    // ...
    //assert_eq!(message, Message)
}
