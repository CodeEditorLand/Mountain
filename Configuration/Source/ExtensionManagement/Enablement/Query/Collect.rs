//! # LibraryMountain::ExtensionManagement::Enablement::Query::Collect: read ids from a JSON string, array of `{id}` or array of strings

/// Read ids from a JSON string, array of `{id}` or array of strings.
pub(in crate::ExtensionManagement::Enablement) fn Fn(
	Value: &Value,

	Out: &mut Vec<String>,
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
				match M!(Item |> Key("id") |> Texted) {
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
	Environment::Requires::EnvironmentRequires as _,
	Storage,
	Storage::Provider::StorageProviderTrait as _,
};
use serde_json::{Value, json};

use crate::{Environment::MountainEnvironment::MountainEnvironment, dev_log};
