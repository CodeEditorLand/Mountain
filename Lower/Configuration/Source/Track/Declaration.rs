//! # Track::Declaration: the declarations the derivation reads
//!
//! ## Contract
//!
//! - Declares the table and declaration readers: `Table`, `Claims`, `Declines`
//!   and `Arms`.
//! - `MUST NOT` hold a definition of its own: this is a category index.

pub mod Table;

pub mod Claims;

pub mod Declines;

pub mod Arms;
