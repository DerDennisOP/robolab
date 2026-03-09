#![deny(clippy::float_arithmetic)]
#![deny(clippy::float_cmp)]

extern crate bus;

use robolab_bot_base::planet::BotPlanet;

#[cfg(test)]
mod tests;

pub mod planet_impl;

pub fn create_planet() -> Box<dyn BotPlanet> {
    let planet = planet_impl::Planet::new();
    Box::new(planet)
}
