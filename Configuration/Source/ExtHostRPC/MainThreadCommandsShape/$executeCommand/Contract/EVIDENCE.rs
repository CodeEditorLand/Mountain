//! # ExtHostRPC::MainThreadCommandsShape::executeCommand::Contract::EVIDENCE: borrowed rows
//!
//! ## Contract
//!
//! - `Const`: the borrowed Mountain source rows (file, symbol, line).
//!
//! ## Limits
//!
//! - Static evidence only.

/// Borrowed Mountain source rows for this tile (file, symbol, line).
pub const Const: [&str; 2] = [
	"Configuration/Source/RPC/Generated/Dispatch/Resolve_Method.rs:8 Resolve_Method::Fn(Shape, Method) -> Outcome",
	"Configuration/Generated/Surface/RPC.rs:3078 DISPATCH_SURFACE column entry for dispatch row ExtHostRPC/MainThreadCommandsShape/$executeCommand",
];
