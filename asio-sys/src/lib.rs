#![allow(non_camel_case_types)]

#[cfg(target_os = "windows")]
#[macro_use]
extern crate num_derive;
#[cfg(target_os = "windows")]
extern crate num_traits;

#[cfg(target_os = "windows")]
pub mod bindings;
#[cfg(target_os = "windows")]
pub use bindings::errors::{AsioError, LoadDriverError};
#[cfg(target_os = "windows")]
pub use bindings::*;
