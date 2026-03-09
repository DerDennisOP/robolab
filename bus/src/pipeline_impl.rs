use std::marker::PhantomData;
use crate::bus_impl::{BusIntent, BusState};

pub struct Pipeline<M, D> {
    pub _m: PhantomData<M>,
    pub data: D,
}

impl Pipeline<(), BusIntent> {
    pub fn start() -> Self {
        Self {
            _m: PhantomData,
            data: BusIntent::default(),
        }
    }
}

impl<M, D> Pipeline<M, D> {
    pub fn process<S>(self, step: S) -> Pipeline<S::OutM, D>
    where
        S: PipeStep<M, D>,
    {
        step.transform(self)
    }
}

pub trait PipeStep<M, D> {
    type OutM;
    fn transform(self, p: Pipeline<M, D>) -> Pipeline<Self::OutM, D>;
}
