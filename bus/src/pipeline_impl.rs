use crate::bus_impl::{BusIntent, BusState};
use std::marker::PhantomData;

pub struct Pipeline<M> {
    pub _m: PhantomData<M>,
    pub intent: BusIntent,
    pub state: BusState,
}

impl Pipeline<()> {
    pub fn start(state: BusState) -> Self {
        Self {
            _m: PhantomData,
            intent: BusIntent::default(),
            state,
        }
    }
}

impl<M> Pipeline<M> {
    pub fn process<S>(self, step: S) -> Pipeline<S::OutM>
    where
        S: PipeStep<M>,
    {
        step.transform(self)
    }
}

impl<NextM> Pipeline<NextM> {
    pub fn resolve<M>(pipeline: Pipeline<M>) -> Self {
        Self {
            _m: PhantomData,
            intent: pipeline.intent,
            state: pipeline.state,
        }
    }
}

pub trait PipeStep<M> {
    type OutM;
    fn transform(self, p: Pipeline<M>) -> Pipeline<Self::OutM>;
}
