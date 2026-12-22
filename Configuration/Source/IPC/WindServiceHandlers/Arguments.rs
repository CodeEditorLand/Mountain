//! # LibraryMountain::IPC::WindServiceHandlers::Arguments: shared channel-argument helpers
//!
//! ## Contract
//!
//! - `Text(Arguments, Index, Method) -> Result<String, String>`: the string at
//!   `Index`, or `Err("<Method>: argument <Index> must be a string")`.
//! - `Id_Of(Value) -> Option<String>`: non-empty string, or object `id`/`name`.
//! - `Name_Of(Value) -> Option<String>`: non-empty string, or object `name`.
//!
//! ## Limits
//!
//! - Does not coerce numbers or booleans to strings and does not trim values.
//! - Does not validate empty strings for `Id_Of`/`Name_Of` beyond rejecting
//!   them (`Some` always carries a non-empty value).

use serde_json::Value;

/// Reads a required string argument or returns an error naming the method.
pub fn Text(
	Arguments:&[Value],

	Index:usize,

	Method:&str,
) -> Result<String, String> {

	Arguments.get(Index).and_then(Value::as_str).map(str::to_string).ok_or_else(
		|| format!("{}: argument {} must be a string", Method, Index),
	)
}

/// Extracts an identifier from a string or `{ id | name }` object.
pub fn Id_Of(Value:&Value) -> Option<String> {

	match Value {
		Value::String(ID) if !ID.is_empty() => Some(ID.clone()),

		Value::Object(Object) => {
			Object
				.get("id")
				.or_else(|| Object.get("name"))
				.and_then(Value::as_str)
				.filter(|ID| !ID.is_empty())
				.map(str::to_string)
		},

		_ => None,
	}
}

/// Extracts a display name from a string or `{ name }` object.
pub fn Name_Of(Value:&Value) -> Option<String> {

	match Value {
		Value::String(Name) if !Name.is_empty() => Some(Name.clone()),

		Value::Object(Object) => {
			Object
				.get("name")
				.and_then(Value::as_str)
				.filter(|Name| !Name.is_empty())
				.map(str::to_string)
		},

		_ => None,
	}
}

#[cfg(test)]
mod Test {
	use serde_json::json;

	use super::*;

	#[test]
	fn Text_Id_And_Name_Extract_Arguments() {
		assert_eq!(Text(&[json!("a")], 0, "m"), Ok("a".to_string()));

		assert!(Text(&[json!(1)], 0, "m").is_err());

		assert!(Text(&[], 0, "m").is_err());

		assert_eq!(Id_Of(&json!("id-1")), Some("id-1".to_string()));

		assert_eq!(
			Id_Of(&json!({ "name": "filesystem" })),

			Some("filesystem".to_string())
		);

		assert_eq!(
			Id_Of(&json!({ "id": "a", "name": "b" })),

			Some("a".to_string())
		);

		assert_eq!(Id_Of(&json!("")), None);

		assert_eq!(
			Name_Of(&json!({ "id": "a", "name": "b" })),

			Some("b".to_string())
		);

		assert_eq!(Name_Of(&json!({ "id": "a" })), None);
	}
}
