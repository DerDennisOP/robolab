use robolab_bot_base::setup;

extern crate communication;
extern crate movement;
extern crate planet;

pub fn main() {
    setup::init_logging();
    setup::write_pidfile();
    // From here on you can change whatever you want
    //let mut _c = communication::create_communication();
    let mut _m = movement::create_movement();
    let mut _p = planet::create_planet();
    println!("Hello from bot!");
    //m.follow_line();
}
