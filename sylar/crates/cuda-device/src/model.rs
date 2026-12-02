//! Prusti model of `cuda_device`. Kernels are never generated in this mode, so these
//! are name-only placeholders that keep `use cuda_device::{DisjointSlice, thread}` valid.
use std::marker::PhantomData;

pub struct DisjointSlice<T, I = ()>(PhantomData<(T, I)>);

pub mod thread {
    pub struct Runtime2DIndex;
}
