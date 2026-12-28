//! # LibraryMountain::IPC::WindServiceHandlers::Shared::Utilities::Path::EnvironmentDescriptor::Test: host environment descriptor tests
//!
//! ## Contract
//!
//! - `SerializesTypedWireKeys`: the typed descriptor serializes the exact
//!   `Schema::Fields` wire keys with `camelCase` spelling and `devLog` as
//!   `null` when unset, and `Some` text when set.
//! - `RendersCheckedInTypeScriptProjection`: `Project::Fn()` is byte-identical
//!   to the one checked-in Common projection.
//! - `MUST` fail on any drift; no silent skip.

/// The typed descriptor serializes the exact wire keys with `devLog`
/// nullability.
#[test]
fn SerializesTypedWireKeys() {

	let Descriptor = super::Schema::Struct {
		schema:super::Schema::Const.to_string(),

		user_data_dir:"/ud".to_string(),

		logs_path:"/ud/logs/session".to_string(),

		home_dir:"/home/tester".to_string(),

		tmp_dir:"/tmp".to_string(),

		builtin_extensions_path:"/app/extensions".to_string(),

		extensions_path:"/lodge/extensions".to_string(),

		dev_log:None,
	};

	let Serialized =
		serde_json::to_value(&Descriptor).expect("descriptor serializes");

	let Object =
		Serialized.as_object().expect("descriptor serializes as an object");

	let mut WireKeys:Vec<&str> = Object.keys().map(String::as_str).collect();

	WireKeys.sort_unstable();

	let mut Expected:Vec<&str> =
		super::Schema::Fields.iter().map(|(Name, _)| *Name).collect();

	Expected.sort_unstable();

	assert_eq!(WireKeys, Expected);

	assert_eq!(
		Object.get("schema"),

		Some(&serde_json::json!("Land.EnvironmentDescriptor/1"))
	);

	assert_eq!(Object.get("userDataDir"), Some(&serde_json::json!("/ud")));

	assert_eq!(
		Object.get("logsPath"),

		Some(&serde_json::json!("/ud/logs/session"))
	);

	assert_eq!(Object.get("homeDir"), Some(&serde_json::json!("/home/tester")));

	assert_eq!(Object.get("tmpDir"), Some(&serde_json::json!("/tmp")));

	assert_eq!(
		Object.get("builtinExtensionsPath"),

		Some(&serde_json::json!("/app/extensions"))
	);

	assert_eq!(
		Object.get("extensionsPath"),

		Some(&serde_json::json!("/lodge/extensions"))
	);

	assert_eq!(Object.get("devLog"), Some(&serde_json::Value::Null));

	let WithTrace =
		super::Schema::Struct { dev_log:Some("ipc".to_string()), ..Descriptor };

	let TraceValue =
		serde_json::to_value(&WithTrace).expect("descriptor serializes");

	assert_eq!(TraceValue.get("devLog"), Some(&serde_json::json!("ipc")));
}

/// The rendered TypeScript projection matches the one checked-in Common
/// projection.
#[test]
fn RendersCheckedInTypeScriptProjection() {

	let Rendered = super::Project::Fn();

	assert_eq!(
		Rendered,

		include_str!(
			"../../../../../../../../../Common/TypeScript/Generated/EnvironmentDescriptor.ts"
		)
	);
}
