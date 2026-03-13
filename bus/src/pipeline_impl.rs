use crate::bus::{BusIntent, BusState};
use std::marker::PhantomData;

pub struct Pipeline<M> {
    pub _m: PhantomData<M>,
    pub state: BusState,
    pub intent: BusIntent,
}

impl Pipeline<()> {
    pub fn start(state: BusState, intent: BusIntent) -> Self {
        Self {
            _m: PhantomData,
            state,
            intent,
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

    pub fn then<F, N>(self, f: F) -> N
    where
        F: FnOnce(Self) -> N,
    {
        f(self)
    }
}

impl<NextM> Pipeline<NextM> {
    pub fn resolve<M>(pipeline: Pipeline<M>) -> Self {
        Self {
            _m: PhantomData,
            state: pipeline.state,
            intent: pipeline.intent,
        }
    }
}

pub trait PipeStep<M> {
    type OutM;
    fn transform(self, p: Pipeline<M>) -> Pipeline<Self::OutM>;
}
