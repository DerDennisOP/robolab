#![deny(clippy::float_arithmetic)]
#![deny(clippy::float_cmp)]

extern crate bus;

use robolab_bot_base::movement::BotMovement;

#[cfg(test)]
mod tests;

pub mod motor;
pub mod movement_impl;
pub mod sensors;
mod config;

pub fn create_movement() -> Box<dyn BotMovement> {
    let movement = movement_impl::Movement::new();
    Box::new(movement)
}
