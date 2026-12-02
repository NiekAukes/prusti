//! Shim for `cuda-core`. Extern name is `cuda_core` on purpose (see Cargo.toml).

#[cfg(not(prusti))]
pub use real::*;

#[cfg(prusti)]
mod model;
#[cfg(prusti)]
pub use model::*;
