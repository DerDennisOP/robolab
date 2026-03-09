use std::marker::PhantomData;

pub struct Here;
pub struct There<T>(PhantomData<T>);

pub trait Contains<Target, Index> {}

impl<Target, Tail> Contains<Target, Here> for (Target, Tail) {}
impl<Target, Head, Tail, Index> Contains<Target, There<Index>> for (Head, Tail)
where
    Tail: Contains<Target, Index>,
{}


pub trait NotIn<T> {}
impl<T> NotIn<T> for () {}
impl<T, H, Tail> NotIn<T> for (H, Tail) where Tail: NotIn<T> {}

pub trait IsNot<T> {}
impl<A, B> IsNot<A> for B {}
