//! Prusti model of `cuda_core`: only what host code touches. Every body is trusted.
use prusti_contracts::*;
use std::marker::PhantomData;

#[derive(Debug)]
pub struct DriverError;
impl std::fmt::Display for DriverError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { f.write_str("driver error") }
}
impl std::error::Error for DriverError {}

// The real crate exports these at the root too (`use cuda_core::{CudaContext, ..}`).
pub use simt::{CudaContext, DeviceBuffer, Stream};

pub mod simt {
    use super::*;

    pub struct CudaContext;
    pub struct Stream;
    pub struct DeviceBuffer<T>(PhantomData<T>);

    #[derive(Clone, Copy)]
    pub struct LaunchConfig {
        pub grid_dim: (u32, u32, u32),
        pub block_dim: (u32, u32, u32),
        pub shared_mem_bytes: u32,
    }

    impl LaunchConfig {
        #[trusted]
        pub fn for_num_elems(_n: u32) -> Self { unimplemented!() }
        /// Total threads of the launch: the `n` the launch stub receives.
        #[pure]
        #[trusted]
        pub fn num_threads(&self) -> u32 { unimplemented!() }
    }
    impl CudaContext {
        #[trusted]
        pub fn new(_ordinal: usize) -> Result<Self, DriverError> { unimplemented!() }
        #[trusted]
        pub fn default_stream(&self) -> Stream { unimplemented!() }
    }
    impl Stream {
        #[trusted]
        pub fn synchronize(&self) -> Result<(), DriverError> { unimplemented!() }
    }
    impl<T: Copy> DeviceBuffer<T> {
        #[trusted]
        pub fn from_host(_s: &Stream, _data: &[T]) -> Result<Self, DriverError> { unimplemented!() }
        #[trusted]
        pub fn zeroed(_s: &Stream, _len: usize) -> Result<Self, DriverError> { unimplemented!() }
        #[trusted]
        pub fn to_host_vec(&self, _s: &Stream) -> Result<Vec<T>, DriverError> { unimplemented!() }
    }
}
