//! Shim for `cuda-host`. Extern name is `cuda_host` on purpose (see Cargo.toml).

#[cfg(all(feature = "real", feature = "prusti"))]
compile_error!("features `real` and `prusti` are mutually exclusive");
#[cfg(not(any(feature = "real", feature = "prusti")))]
compile_error!("enable exactly one of the features `real` or `prusti`");

#[cfg(feature = "real")]
pub use real::*;

#[cfg(feature = "prusti")]
mod model;
#[cfg(feature = "prusti")]
pub use model::*;

#[cfg(feature = "prusti")]
pub use sylar_macros::cuda_module;
