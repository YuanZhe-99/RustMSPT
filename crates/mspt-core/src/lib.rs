#![forbid(unsafe_code)]

pub mod compute;
pub mod error;
pub mod rng;
pub mod types;
pub mod version;

pub use error::{Result, RustMsptError};
