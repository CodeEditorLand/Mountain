//! # GenericRequest::FileSystem::Provider::ProviderForward::Flag: boolean flag reader

/// Reads a boolean flag from the top-level object or from `options`/`opts`.
pub fn Fn(Params:&Value, Key:&str, Default:bool) -> bool {

	let Direct = Params.get(Key).and_then(Value::as_bool);

	Direct
		.or(Params
			.get("options")
			.or_else(|| Params.get("opts"))
			.and_then(|Options| Options.get(Key))
			.and_then(Value::as_bool))
		.unwrap_or(Default)
}

#[cfg(test)]
mod Test {
	/// Reads direct, `options` and `opts` flags, with the direct field winning.
	#[test]
	fn Reads_Top_Level_Options_And_Opts_With_Defaults() {
		assert!(super::Fn(&json!({}), "overwrite", true));

		assert!(!super::Fn(&json!({ "overwrite": false }), "overwrite", true));

		assert!(!super::Fn(
			&json!({ "options": { "overwrite": false } }),

			"overwrite",

			true
		));

		assert!(!super::Fn(
			&json!({ "opts": { "overwrite": false } }),

			"overwrite",

			true
		));

		assert!(!super::Fn(
			&json!({ "options": { "create": false } }),

			"create",

			true
		));

		assert!(super::Fn(
			&json!({
				"recursive": false,
				"options": { "recursive": true }
			}),

			"recursive",

			true
		));

		assert!(!super::Fn(&json!({}), "useTrash", false));

		assert!(super::Fn(&json!({ "useTrash": true }), "useTrash", false));
	}

	use serde_json::json;
}

use serde_json::Value;
