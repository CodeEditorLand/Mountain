//! # LibraryMountain::IPC::WindServiceHandlers::Workspace::ManagedSettings::Normalize::Encode::EncodeValue: encode one structured value

/// Encode one structured setting value, or `None` when its shape is refused.
pub(in crate::IPC::WindServiceHandlers::Workspace::ManagedSettings::Normalize) fn Fn(
	Value: &Value,

	Kind: Encode::ContractEncode,
) -> Option<Value> {
	match Kind {
		Encode::ContractEncode::Pass => Some(Value.clone()),

		Encode::ContractEncode::Array => {
			match Value.is_array() {
				true => Some(Value.clone()),

				false => None,
			}
		},

		Encode::ContractEncode::Object => {
			match Value.is_object() {
				true => Some(Value.clone()),

				false => None,
			}
		},

		Encode::ContractEncode::StringMap => {
			match Value.as_object() {
				Some(Map) => {
					let mut Out = Map::new();

					for (Key, Child) in Map {
						if matches!(
							Key.as_str(),
							"__proto__" | "constructor" | "prototype"
						) {
							continue;
						}

						match Child {
							Value::String(Text) => {
								Out.insert(
									Key.clone(),
									Value::String(Text.clone()),
								);
							},

							Value::Number(Number) => {
								Out.insert(
									Key.clone(),
									Value::String(Number.to_string()),
								);
							},

							Value::Bool(Flag) => {
								Out.insert(
									Key.clone(),
									Value::String(Flag.to_string()),
								);
							},

							_ => {},
						}
					}

					Some(Value::Object(Out))
				},

				None => None,
			}
		},

		Encode::ContractEncode::ExtraMarketplaces => {
			super::EncodeMarketplaces::Fn(Value)
		},
	}
}

use serde_json::{Map, Value};

use super::super::Contract::Encode;
