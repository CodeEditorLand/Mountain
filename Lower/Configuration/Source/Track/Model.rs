//! # Track::Model: the derived model's records and analysis
//!
//! ## Contract
//!
//! - Declares the model types: `Domain`, `Finding`, `Provider`, `Record`,
//!   `Step` and `Reachability`.
//! - `MUST NOT` hold a definition of its own: this is a category index.

pub mod Domain;

pub mod Finding;

pub mod Provider;

pub mod Record;

pub mod Step;

pub mod Reachability;
