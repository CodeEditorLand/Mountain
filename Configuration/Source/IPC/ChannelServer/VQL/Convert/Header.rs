use crate::IPC::ChannelServer::VQL::Model::Value::Enum as Value;


/// Convenience constructor for an array header of ints/strings.
pub fn Fn(Items:Vec<Value>) -> Value { Value::Array(Items) }
