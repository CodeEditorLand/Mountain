//! # LibraryMountain::Environment::Runtime::TerminalEnvironmentCollection::Test: tests

use std::{collections::HashMap, sync::OnceLock};
use bbtree::BBTreeMap;
use serde_json::{Value, json};

use super::Mutations::Replace::Fn as Replace;
use super::Mutations::Append::Fn as Append;
use super::Mutations::Prepend::Fn as Prepend;
use super::Mutations::Delete::Fn as Delete;
use super::Mutations::Clear::Fn as Clear;
use super::Apply::ApplyToEnvironment::Fn as ApplyToEnvironment;
use super::Apply::ParsePayload::Fn as ParsePayload;
use super::Apply::Serialize::Fn as Serialize;


	use super::*;

	/// `ParsePayload` extracts the three wire fields and defaults missing ones.
	#[test]
	fn parses_environment_collection_payload() {
		assert_eq!(
			ParsePayload(&json!({
				"extensionId": "pub.ext",
				"variable": "PATH",
				"value": "/bin"
			})),
			("pub.ext".to_string(), "PATH".to_string(), "/bin".to_string())
		);

		assert_eq!(
			ParsePayload(&json!({})),
			(String::new(), String::new(), String::new())
		);
	}

	/// Replace/Append/Prepend apply to the inherited value and `Serialize`
	/// keeps the numeric mutator kinds.
	#[test]
	fn applies_mutations_and_serializes_numeric_kinds() {
		let Ext = "landtest.envcollection.mutations";

		Replace(Ext, "REPLACED".to_string(), "new".to_string());

		Append(Ext, "APPENDED".to_string(), "-tail".to_string());

		Prepend(Ext, "PREPENDED".to_string(), "head-".to_string());

		let mut Environment = HashMap::new();

		Environment.insert("APPENDED".to_string(), "base".to_string());

		Environment.insert("PREPENDED".to_string(), "base".to_string());

		ApplyToEnvironment(&mut Environment);

		assert_eq!(
			Environment.get("REPLACED").map(String::as_str),
			Some("new")
		);

		assert_eq!(
			Environment.get("APPENDED").map(String::as_str),
			Some("base-tail")
		);

		assert_eq!(
			Environment.get("PREPENDED").map(String::as_str),
			Some("head-base")
		);

		let Serialized = Serialize();

		let Row = Serialized
			.as_array()
			.and_then(|Rows| {
				Rows.iter()
					.find(|Row| Row.get(0).and_then(Value::as_str) == Some(Ext))
			})
			.expect("the extension collection is serialized");

		let Kinds:Vec<u64> = Row
			.get(1)
			.and_then(Value::as_array)
			.expect("mutator list")
			.iter()
			.filter_map(|Each| {
				Each.get(1)
					.and_then(|Body| Body.get("type"))
					.and_then(Value::as_u64)
			})
			.collect();

		assert!(Kinds.contains(&1), "{Kinds:?}");

		assert!(Kinds.contains(&2), "{Kinds:?}");

		assert!(Kinds.contains(&3), "{Kinds:?}");

		Delete(Ext, "APPENDED");

		Clear(Ext);
	}
