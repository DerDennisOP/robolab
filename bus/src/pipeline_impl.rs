use crate::bus_enum::*;
use std::marker::PhantomData;

pub struct Pipeline<M, D> {
    pub _m: PhantomData<M>,
    pub data: D,
}

#[derive(Clone, Copy, Default)]
pub struct BotIntent {
    direction: f32,
    speed: f32,
    priority: Priority,
}

impl Pipeline<(), BotIntent> {
    pub fn setup() -> Self {
        Self {
            _m: PhantomData,
            data: BotIntent::default(),
        }
    }
}
