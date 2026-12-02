//! Shim for `cuda-device`. Extern name is `cuda_device` on purpose (see Cargo.toml).

#[cfg(not(prusti))]
pub use real::*;
#[cfg(prusti)]
mod model;
#[cfg(prusti)]
pub use model::*;
#[cfg(prusti)]
pub use sylar_macros::{
    cluster_launch, constant, convergent, cooperative_launch, cuda_module, device, kernel,
    launch_bounds, launch_contract, readonly, tile_export,
};
