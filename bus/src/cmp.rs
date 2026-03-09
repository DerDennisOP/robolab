use std::marker::PhantomData;

pub trait Contains<T, Index> {}
pub struct Here;
pub struct There<I>(PhantomData<I>);

pub trait NotIn<T> {}
impl<T> NotIn<T> for () {}
impl<T, H, Tail> NotIn<T> for (H, Tail) where Tail: NotIn<T> {}

pub trait IsNot<T> {}
impl<A, B> IsNot<A> for B {}
