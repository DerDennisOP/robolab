use robolab_bot_base::movement::BotMovement;

#[cfg(test)]
mod tests;

pub mod movement_impl;
pub mod motor;

pub fn create_movement() -> Box<dyn BotMovement> {
    let movement = movement_impl::Movement::new();
    Box::new(movement)
}
