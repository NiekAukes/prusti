//! Prusti model of `cuda_device`: only what the vecadd kernel uses.
//!
//! Unlike the real crate, the types carry no lifetimes (`DisjointSlice<'a, T, ..>`,
//! `ThreadIndex<'kernel, ..>`). Kernels that only write `DisjointSlice<f32>` are
//! unaffected; code that names a lifetime there does not compile in Prusti mode.
use prusti_contracts::*;
use std::marker::PhantomData;

/// The thread's share of a slice. `I` is the index space; `()` is 1-D.
pub struct DisjointSlice<T, I = ()>(PhantomData<(T, I)>);

impl<T, I> DisjointSlice<T, I> {
    #[pure]
    #[trusted]
    pub fn len(&self) -> usize {
        unimplemented!()
    }
}

impl<T> DisjointSlice<T> {
    // Permissions to the element come with the encoding (step 3).
    #[trusted]
    #[ensures(matches!(result, Some(_)) ==> _idx.get() < old(self.len()))]
    pub fn get_mut(&mut self, _idx: thread::ThreadIndex) -> Option<&mut T> {
        unimplemented!()
    }
}

pub mod thread {
    use prusti_contracts::*;

    #[derive(Clone, Copy)]
    pub struct ThreadIndex(usize);

    impl ThreadIndex {
        #[pure]
        pub fn get(&self) -> usize {
            self.0
        }
    }

    /// The global thread id; becomes `@gpu_id("gtid")`. Pure, so two calls in one
    /// thread are provably equal.
    #[pure]
    #[trusted]
    #[prusti::gpu_id = "gtid"]
    pub fn gtid() -> usize {
        unimplemented!()
    }

    #[pure]
    pub fn index_1d() -> ThreadIndex {
        ThreadIndex(gtid())
    }

    pub struct Runtime2DIndex;
}
