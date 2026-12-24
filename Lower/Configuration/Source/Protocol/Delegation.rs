//! # Protocol::Delegation: the Cocoon delegation surface
//!
//! ## Contract
//!
//! - Declares the delegation readers: `Delegate`, `Realization`, `Service` and
//!   `Stat`.
//! - `MUST NOT` hold a definition of its own: this is a category index.

pub mod Delegate;

pub mod Realization;

pub mod Service;

pub mod Stat;
