/// Convenience constructor for a VQL string.
pub fn Fn(Text: &str) -> Value { Value::String(Text.to_string()) }

use crate::IPC::ChannelServer::VQL::Model::Value::ModelValueEnum as Value;
