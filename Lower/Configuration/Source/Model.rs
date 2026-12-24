//! # Model: the reading side of `Land.BehaviouralIR/0`
//!
//! ## Contract
//!
//! - Declares the projection records the lowering reads: `Shape` (types,
//!   fields, parameters, variants and services), `Operation` (members,
//!   kinds and instructions) and `Expression` (expressions and operators).
//! - `MUST NOT` hold a definition of its own: this is a category index.
//!
//! ## Limits
//!
//! - Mirrors `Element/Maintain/Source/Derive/Editor/Project.rs`. Only the
//!   fields the lowering actually reads are declared, because serde ignores
//!   the rest: a producer that adds a field the consumer does not need costs
//!   this module nothing.

pub mod Shape;

pub mod Operation;

pub mod Expression;
