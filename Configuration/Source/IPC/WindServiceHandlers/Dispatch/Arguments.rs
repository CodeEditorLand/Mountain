//! # LibraryMountain::IPC::WindServiceHandlers::Dispatch::Arguments: shared channel-argument helpers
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

pub mod Text;

pub mod Id_Of;

pub mod Name_Of;

#[cfg(test)]
mod Test {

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

	use serde_json::json;

	use super::{
	Text::Fn as Text,
	Id_Of::Fn as Id_Of,
	Name_Of::Fn as Name_Of,
};
}

pub use Text::Fn as Text;

pub use Id_Of::Fn as Id_Of;

pub use Name_Of::Fn as Name_Of;
