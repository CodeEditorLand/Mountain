use crate::IPC::ChannelServer::VQL::Model::Value::Enum as Value;


/// Convenience constructor for a VQL string.
pub fn Fn(Text:&str) -> Value { Value::String(Text.to_string()) }
