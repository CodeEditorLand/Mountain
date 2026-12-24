//! # Lowering::Contract: the schema and context the lowering reads
//!
//! ## Contract
//!
//! - Declares `Schema` (the schema constant) and `Context` (the selected
//!   type's name, fields, known types and static-name collisions).

pub mod Schema;

pub mod Context;
