//! Prusti model of `cuda_host`. `cuda_module` comes from `sylar-macros`.
use prusti_contracts::*;
use std::marker::PhantomData;

/// Generic over the buffer so this shim need not depend on the cuda_core model.
pub struct RowWidth<B>(PhantomData<B>);
impl<B> RowWidth<B> {
    #[trusted]
    pub fn new(_buf: B, _width: u32) -> Self { unimplemented!() }
}
