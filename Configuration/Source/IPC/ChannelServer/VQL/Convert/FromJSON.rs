//! # LibraryMountain::IPC::ChannelServer::VQL::Convert::FromJSON: maps a JSON value to its VQL form the way JS `serialize` would encode it

/// Maps a JSON value to its VQL form the way JS `serialize` would encode it.
pub fn Fn(JSON: &serde_json::Value) -> Value {
	match JSON {
		serde_json::Value::String(Text) => Value::String(Text.clone()),

		serde_json::Value::Array(Items) => {
			Value::Array(Items.iter().map(From_JSON).collect())
		},

		serde_json::Value::Number(Number) => {
			if let Some(Integer) = Number.as_i64() {
				if Integer >= i32::MIN as i64 && Integer <= i32::MAX as i64 {
					return Value::Int(Integer);
				}
			}

			Value::Object(JSON.clone())
		},

		Other => Value::Object(Other.clone()),
	}
}

use crate::IPC::ChannelServer::VQL::{
	Convert::FromJSON::Fn as From_JSON,
	Model::Value::ModelValueEnum as Value,
};
