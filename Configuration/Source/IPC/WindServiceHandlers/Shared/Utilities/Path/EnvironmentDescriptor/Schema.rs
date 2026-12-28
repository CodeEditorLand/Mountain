//! # LibraryMountain::IPC::WindServiceHandlers::Shared::Utilities::Path::EnvironmentDescriptor::Schema: the typed host environment descriptor
//!
//! ## Contract
//!
//! - `Const:&str`: the descriptor schema identifier
//!   `Land.EnvironmentDescriptor/1`.
//! - `Struct`: the one typed host environment descriptor serialized by
//!   `GetEnvironmentPaths` with `camelCase` wire keys and `devLog` as `string |
//!   null`.
//! - `Fields:&[(&str, &str)]`: wire field name paired with its TypeScript
//!   projection kind (`string` or `nullable-string`) in wire order; `Project`
//!   renders the TypeScript projection from this table.
//! - `MUST` serialize `None` `dev_log` as `null`, never omit it (mechanism:
//!   `Option<String>` without `skip_serializing_if`).

/// The descriptor schema identifier.
pub const Const:&str = "Land.EnvironmentDescriptor/1";

/// One typed host environment descriptor.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct Struct {

	/// Schema identifier (`Const`).
	pub schema:String,

	/// Resolved profile (user data) root.
	pub user_data_dir:String,

	/// Session log root `<userDataDir>/logs/<SessionTimestamp>`.
	pub logs_path:String,

	/// Native home directory.
	pub home_dir:String,

	/// Native temporary directory.
	pub tmp_dir:String,

	/// First existing non-user extension scan path, or the empty string.
	pub builtin_extensions_path:String,

	/// Effective user extension root (`--extensions-dir` > `Lodge` > default).
	pub extensions_path:String,

	/// `Trace` environment value, or `null` when unset or empty.
	pub dev_log:Option<String>,
}

/// Wire field names paired with their TypeScript projection kind.
pub const Fields:&[(&str, &str)] = &[
	("schema", "string"),

	("userDataDir", "string"),

	("logsPath", "string"),

	("homeDir", "string"),

	("tmpDir", "string"),

	("builtinExtensionsPath", "string"),

	("extensionsPath", "string"),

	("devLog", "nullable-string"),
];

use serde::{Deserialize, Serialize};
