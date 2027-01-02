//! # LibraryMountain::IPC::ChannelServer::VQL::Convert::Header: convenience constructor for an array header of ints/strings

/// Convenience constructor for an array header of ints/strings.
pub fn Fn(Items: Vec<Value>) -> Value { Value::Array(Items) }

use crate::IPC::ChannelServer::VQL::Model::Value::ModelValueEnum as Value;
