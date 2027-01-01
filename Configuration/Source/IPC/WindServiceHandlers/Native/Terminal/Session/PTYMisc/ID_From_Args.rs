//! # LibraryMountain::IPC::WindServiceHandlers::Native::Terminal::Session::PTYMisc::ID_From_Args::Fn: ID_From_Args

/// The terminal id named by argument 0.
pub(super) fn Fn(Arguments:&[Value]) -> u64 {

	Arguments.first().and_then(Value::as_u64).unwrap_or(0)
}

use std::sync::Arc;

use serde_json::{Value, json};

use crate::RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime;
