//! # LibraryMountain::Vine::Server::Notification::TerminalEnvironmentCollection: applies one `terminal.envCollection.*` operation to the global registry
//!
//! ## Contract
//!
//! - `Fn(<Service>, <MethodName>, <Parameter>) -> ()`: strips the
//!   `terminal.envCollection.` prefix and applies `replace`, `append`,
//!   `prepend`, `delete`, `clear`, `setPersistent` or `setDescription` to the
//!   process-global `Environment::TerminalEnvironmentCollection` registry that
//!   later terminal environments read.
//! - `MUST` drop per-variable operations when `extensionId` is empty and return
//!   without mutating state.
//! - `MUST` log and ignore an unknown suffix (mechanism: `match` arm `Other`).
//!
//! ## Limits
//!
//! - Returns `()` and reports failures only through `dev_log!`; the caller gets
//!   no error for a dropped or unknown operation.
//! - `clear`, `setPersistent` and `setDescription` are allowed with an empty
//!   `extensionId`; they operate on the global bucket.
//! - Relies on `Environment::TerminalEnvironmentCollection::Apply::ParsePayload::Fn` for
//!   field extraction; missing fields become empty strings.

/// Applies one `terminal.envCollection.*` operation to the global registry.
///
/// Per-variable operations without an `extensionId` are logged and dropped;
/// unknown suffixes are logged and ignored.
pub async fn Fn(
	_Service: &MountainVinegRPCService,

	MethodName: &str,

	Parameter: &Value,
) {
	let Suffix = MethodName
		.strip_prefix("terminal.envCollection.")
		.unwrap_or(MethodName);

	let (ExtensionID, Variable, ValueStr) =
		TerminalEnvironmentCollection::Apply::ParsePayload::Fn(Parameter);

	if ExtensionID.is_empty()
		&& Suffix != "clear"
		&& Suffix != "setPersistent"
		&& Suffix != "setDescription"
	{
		// Extension id is mandatory for every per-variable op. Without
		// it we'd land mutations in a global "" bucket that no
		// extension can ever clear; refuse rather than corrupt state.
		dev_log!(
			"terminal",
			"warn: [EnvCollection] {} called without extensionId - dropped",
			Suffix
		);

		return;
	}

	match Suffix {
		"replace" => {
			TerminalEnvironmentCollection::Mutations::Replace::Fn(
				&ExtensionID,
				Variable,
				ValueStr,
			)
		},

		"append" => {
			TerminalEnvironmentCollection::Mutations::Append::Fn(
				&ExtensionID,
				Variable,
				ValueStr,
			)
		},

		"prepend" => {
			TerminalEnvironmentCollection::Mutations::Prepend::Fn(
				&ExtensionID,
				Variable,
				ValueStr,
			)
		},

		"delete" => {
			TerminalEnvironmentCollection::Mutations::Delete::Fn(
				&ExtensionID,
				&Variable,
			)
		},

		"clear" => {
			TerminalEnvironmentCollection::Mutations::Clear::Fn(&ExtensionID)
		},

		"setPersistent" => {
			TerminalEnvironmentCollection::Mutations::SetPersistent::Fn(
				&ExtensionID,
				M!(Parameter |> Key("persistent") |> Flagged |> Or(false)),
			);
		},

		"setDescription" => {
			TerminalEnvironmentCollection::Mutations::SetDescription::Fn(
				&ExtensionID,
				M!(Parameter
				|> Key("description")
				|> Texted
				|> Map(|S| S.to_string())),
			);
		},

		Other => {
			dev_log!(
				"terminal",
				"warn: [EnvCollection] unknown op '{}'",
				Other
			);
		},
	}
}

use serde_json::Value;

use crate::{
	Environment::TerminalEnvironmentCollection,
	Vine::Server::MountainVinegRPCService::MountainVinegRPCService::MountainVinegRPCServiceMountainVinegRPCService as MountainVinegRPCService,
	dev_log,
};
