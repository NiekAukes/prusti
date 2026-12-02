//! Shim for `cuda-host`. Extern name is `cuda_host` on purpose (see Cargo.toml).

#[cfg(not(prusti))]
pub use real::*;

#[cfg(prusti)]
mod model;
#[cfg(prusti)]
pub use model::*;

#[cfg(prusti)]
pub use sylar_macros::cuda_module;
