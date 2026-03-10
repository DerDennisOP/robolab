#![deny(clippy::float_arithmetic)]
#![deny(clippy::float_cmp)]

extern crate bus;

use robolab_bot_base::movement::BotMovement;

#[cfg(test)]
mod tests;

pub mod motor;
pub mod movement_impl;
pub mod sensors;

pub fn create_movement() -> Box<dyn BotMovement> {
    let mut movement = movement_impl::Movement::new();
    //movement.write();
    Box::new(movement)
}
