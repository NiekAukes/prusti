//! Facade over the CUDA crates (see the workspace README for the layout).
//!
//! The shim crates keep the extern names `cuda_core`, `cuda_device` and `cuda_host`,
//! because `cuda-macros` expands to hardcoded `::cuda_*::` paths. Kernel crates must
//! depend on the three `sylar-cuda-*` shims directly (not only on `sylar`), or those
//! paths do not resolve.
pub use cuda_core;
pub use cuda_device;
pub use cuda_host;
