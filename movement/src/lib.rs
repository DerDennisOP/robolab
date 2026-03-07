use robolab_bot_base::movement::BotMovement;

#[cfg(test)]
mod tests;

pub mod motor;
pub mod movement_impl;
pub mod sensors;

pub fn create_movement() -> Box<dyn BotMovement> {
    let mut movement = movement_impl::Movement::new();
    // movement.fw();
    Box::new(movement)
}
