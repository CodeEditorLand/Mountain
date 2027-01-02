//! # LibraryMountain::IPC::ChannelServer::VQL::Convert::ToJSON: maps a VQL value to JSON (`Undefined` becomes `null`, buffers become a number array, `Object` returns the decoded JSON)

/// Maps a VQL value to JSON (`Undefined` becomes `null`, buffers become a
/// number array, `Object` returns the decoded JSON).
pub fn Fn(Vql: &Value) -> serde_json::Value {
	match Vql {
		Value::Undefined => serde_json::Value::Null,

		Value::String(Text) => serde_json::Value::String(Text.clone()),

		Value::Buffer(Bytes) | Value::VSBuffer(Bytes) => {
			serde_json::Value::Array(
				Bytes
					.iter()
					.map(|Byte| serde_json::Value::from(*Byte))
					.collect(),
			)
		},

		Value::Array(Items) => {
			serde_json::Value::Array(Items.iter().map(To_JSON).collect())
		},

		Value::Object(JSON) => JSON.clone(),

		Value::Int(Number) => serde_json::Value::from(*Number),
	}
}

use crate::IPC::ChannelServer::VQL::{
	Convert::ToJSON::Fn as To_JSON,
	Model::Value::ModelValueEnum as Value,
};
