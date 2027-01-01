//! # Providers::AsExternalURI::AllowTunneling: `allowTunneling` option reader
//!
//! ## Contract
//!
//! - `Fn(&Value) -> bool`: reads the `allowTunneling` boolean from the ext-host
//!   `$asExternalUri(uri, options)` positional options object (second array
//!   element), from a wrapper `{ uri, options }` object, or from a top-level `{
//!   allowTunneling }` object. Both `allowTunneling` and the PascalCase
//!   `AllowTunneling` spelling are accepted.
//! - Defaults to `true` when the options are absent, are not an object, or do
//!   not carry a boolean `false` (the upstream `allowTunneling` default).
//!
//! ## Limits
//!
//! - Only a literal JSON `false` disables tunneling; a string `"false"` or a
//!   numeric `0` keeps the default `true`.
//! - Nested options are not searched beyond one level (`options.allowTunneling`
//!   and top-level `allowTunneling` only).

/// Whether the request options allow opening or reusing a tunnel.
pub(crate) fn Fn(Params:&Value) -> bool {

	let Options = match Params {
		Value::Array(Items) => Items.get(1),

		Value::Object(Map) => {
			Map.get("options").or_else(|| {
				if Map.contains_key("allowTunneling")

					|| Map.contains_key("AllowTunneling")

				{
					Some(Params)
				} else {
					None
				}
			})
		},

		_ => None,
	};

	!matches!(
		Options.and_then(|Options| {
			match Options {
				Value::Object(Map) => {
					Map.get("allowTunneling")
						.or_else(|| Map.get("AllowTunneling"))
				},

				_ => None,
			}
		}),

		Some(Value::Bool(false))
	)
}

#[cfg(test)]
mod Test {
	/// The option defaults to true and only a literal false disables tunneling.
	#[test]
	fn Reads_Positional_And_Object_Options() {
		assert!(super::Fn(&json!(["http://127.0.0.1:8080"])));

		assert!(!super::Fn(&json!([
			"http://127.0.0.1:8080",

			{ "allowTunneling": false }
		])));

		assert!(super::Fn(&json!([
			"http://127.0.0.1:8080",

			{ "allowTunneling": true }
		])));

		assert!(!super::Fn(&json!({
			"uri": "http://127.0.0.1:8080",
			"options": { "allowTunneling": false }
		})));

		assert!(!super::Fn(&json!({
			"uri": "http://127.0.0.1:8080",
			"allowTunneling": false
		})));

		assert!(super::Fn(&json!({
			"uri": "http://127.0.0.1:8080",
			"allowTunneling": "false"
		})));

		assert!(super::Fn(&json!(null)));
	}

	use serde_json::json;
}

use serde_json::Value;
