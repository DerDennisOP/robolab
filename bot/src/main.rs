use robolab_bot_base::communication::BotCommunication;
use robolab_bot_base::movement::BotMovement;
use robolab_bot_base::planet::BotPlanet;
use robolab_bot_base::setup;

extern crate communication;
extern crate movement;
extern crate planet;

pub fn main() {
    setup::init_logging();
    setup::write_pidfile();
    let mut _c = communication::create_communication();
    let _m = movement::create_movement();
    let _p = planet::create_planet();
    println!("Hello from bot!");
}
