//! # Track::Pipeline: derive, generate, emit and publish the model
//!
//! ## Contract
//!
//! - Declares the derivation pipeline: `Derive`, `Generate`, `Emit` and
//!   `Observation`.
//! - `MUST NOT` hold a definition of its own: this is a category index.

pub mod Derive;

pub mod Generate;

pub mod Emit;

pub mod Observation;
