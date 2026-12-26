//! # LibraryMountain::ExtensionManagement::Enablement::Query::Collect: collect

/// Read ids from a JSON string, array of `{id}` or array of strings.
pub(in crate::ExtensionManagement::Enablement) fn Fn(
	Value:&Value,

	Out:&mut Vec<String>,
) {

	match Value {
		Value::String(Text) => {
			match serde_json::from_str::<Value>(Text) {
				Ok(Parsed) => super::Collect::Fn(&Parsed, Out),

				Err(_) => {},
			}
		},

		Value::Array(Items) => {
			for Item in Items {
				match Item.get("id").and_then(|Each| Each.as_str()) {
					Some(ID) => Out.push(ID.to_lowercase()),

					None => {
						match Item.as_str() {
							Some(ID) => Out.push(ID.to_lowercase()),

							None => {},
						}
					},
				}
			}
		},

		_ => {},
	}
}

use std::sync::Mutex;

use Common::{
	Environment::Requires::Trait as _,
	Storage,
	Storage::Provider::Trait as _,
};

use serde_json::{Value, json};

use crate::{Environment::MountainEnvironment::MountainEnvironment, dev_log};
