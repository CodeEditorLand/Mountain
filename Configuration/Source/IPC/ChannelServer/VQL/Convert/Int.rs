//! # LibraryMountain::IPC::ChannelServer::VQL::Convert::Int: convenience constructor for a VQL int

/// Convenience constructor for a VQL int.
pub fn Fn(Number: i64) -> Value { Value::Int(Number) }

use crate::IPC::ChannelServer::VQL::Model::Value::ModelValueEnum as Value;
