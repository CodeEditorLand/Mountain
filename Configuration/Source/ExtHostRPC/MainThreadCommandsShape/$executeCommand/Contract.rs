//! # ExtHostRPC::MainThreadCommandsShape::executeCommand::Contract: tile constants
//!
//! ## Contract
//!
//! - Declares the tile constants: `TILE`, `SURFACE`, `MATCH`, `SHAPE`, `METHOD`
//!   and `EVIDENCE`.
//!
//! ## Limits
//!
//! - Declaration file; each child owns one constant.

#[path = "Contract/EVIDENCE.rs"]
pub mod EVIDENCE;

#[path = "Contract/MATCH.rs"]
pub mod MATCH;

#[path = "Contract/METHOD.rs"]
pub mod METHOD;

#[path = "Contract/SHAPE.rs"]
pub mod SHAPE;

#[path = "Contract/SURFACE.rs"]
pub mod SURFACE;

#[path = "Contract/TILE.rs"]
pub mod TILE;
