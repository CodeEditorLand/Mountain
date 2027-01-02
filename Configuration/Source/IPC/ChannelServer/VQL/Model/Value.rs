//! # LibraryMountain::IPC::ChannelServer::VQL::Model::Value: one VQL value

/// One VQL value.
#[derive(Clone, Debug, PartialEq)]
pub enum ModelValueEnum {
	/// DataType 0.
	Undefined,

	/// DataType 1: UTF-8 string.
	String(String),

	/// DataType 2: native byte buffer.
	Buffer(Vec<u8>),

	/// DataType 3: `VSBuffer`.
	VSBuffer(Vec<u8>),

	/// DataType 4: ordered list.
	Array(Vec<Value>),

	/// DataType 5: JSON text (`JSON.stringify` payload).
	Object(serde_json::Value),

	/// DataType 6: unsigned VQL integer.
	Int(i64),
}

use crate::IPC::ChannelServer::VQL::Model::Value::ModelValueEnum as Value;
