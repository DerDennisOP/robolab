use robolab_bot_base::planet::BotPlanet;

#[cfg(test)]
mod tests;

mod planet_impl;

// DO NOT EDIT function signature, only edit the function body
pub fn create_planet() -> Box<dyn BotPlanet> {
    let planet = planet_impl::Planet::new();
    Box::new(planet)
}
