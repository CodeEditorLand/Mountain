//! # Track::Syntax: the dispatcher's own source, parsed
//!
//! ## Contract
//!
//! - Declares the syntax readers: `Read`, `Function`, `Find`, `Patterns` and
//!   `Order`.
//! - `MUST NOT` hold a definition of its own: this is a category index.

pub mod Read;

pub mod Function;

pub mod Find;

pub mod Patterns;

pub mod Order;
