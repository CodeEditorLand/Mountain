//! # LibraryMountain::RPC::Cocoon::CocoonService::GenericRequest::Parameters::Field: scalar readers
//!
//! ## Contract
//!
//! - Declares the three object-field or positional-array scalar readers: `At`,
//!   `Text` and `Flag`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own each reader.

/// Reads the value at an object field or positional array index.
pub mod At;

/// Reads the string at an object field or positional index.
pub mod Text;

/// Reads the boolean at an object field or positional index.
pub mod Flag;
