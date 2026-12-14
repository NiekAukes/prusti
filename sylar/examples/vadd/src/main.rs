//! The kernel is cuda-oxide's `examples/vecadd` unchanged, plus a contract.
//! The host side is cut down to the launch sequence; the real example's printing
//! and result check are left out.
//!
//! Verify with `cargo-prusti` from this directory (see GPU_ENCODING.md).
use cuda_core::simt::LaunchConfig;
use cuda_core::{CudaContext, DeviceBuffer, DriverError};
use cuda_device::{DisjointSlice, cuda_module, kernel, thread};
use prusti_contracts::*;

#[cuda_module]
mod kernels {
    use super::*;

    #[requires(a.len() == c.len() && b.len() == c.len())]
    #[kernel]
    pub fn vecadd(a: &[f32], b: &[f32], mut c: DisjointSlice<f32>) {
        let idx = thread::index_1d();
        let idx_raw = idx.get();
        if let Some(c_elem) = c.get_mut(idx) {
            *c_elem = a[idx_raw] + b[idx_raw];
        }
    }
}

fn run(a_host: &[f32], b_host: &[f32]) -> Result<(), DriverError> {
    let ctx = CudaContext::new(0)?;
    let stream = ctx.default_stream();
    let a_dev = DeviceBuffer::from_host(&stream, a_host)?;
    let b_dev = DeviceBuffer::from_host(&stream, b_host)?;
    let mut c_dev = DeviceBuffer::<f32>::zeroed(&stream, a_host.len())?;
    let module = kernels::load(&ctx)?;
    // SAFETY: launch shape/resources match the kernel; buffers cover its accesses.
    unsafe {
        module.vecadd(
            &stream,
            LaunchConfig::for_num_elems(a_host.len() as u32),
            &a_dev,
            &b_dev,
            &mut c_dev,
        )
    }
}

fn main() {
    let _ = run(&[1.0, 2.0], &[3.0, 4.0]);
}
