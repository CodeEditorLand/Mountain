//! # Mountain::Vine::Server::Notification::TerminalEnvironmentCollection
//!
//! ## Contract
//!
//! - `TerminalEnvironmentCollectionDispatch(<Service>, <MethodName>,
//!   <Parameter>) -> ()`: strips the `terminal.envCollection.` prefix and
//!   applies `replace`, `append`, `prepend`, `delete`, `clear`, `setPersistent`
//!   or `setDescription` to the process-global
//!   `Environment::TerminalEnvironmentCollection` registry that later terminal
//!   environments read.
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
//! - Relies on `Environment::TerminalEnvironmentCollection::ParsePayload` for
//!   field extraction; missing fields become empty strings.

use serde_json::Value;

use crate::{
	Environment::TerminalEnvironmentCollection,
	Vine::Server::MountainVinegRPCService::MountainVinegRPCService,
	dev_log,
};

/// Applies one `terminal.envCollection.*` operation to the global registry.
///
/// Per-variable operations without an `extensionId` are logged and dropped;
/// unknown suffixes are logged and ignored.
pub async fn TerminalEnvironmentCollectionDispatch(
	_Service:&MountainVinegRPCService,

	MethodName:&str,

	Parameter:&Value,
) {
	let Suffix = MethodName
		.strip_prefix("terminal.envCollection.")
		.unwrap_or(MethodName);

	let (ExtensionID, Variable, ValueStr) =
		TerminalEnvironmentCollection::ParsePayload(Parameter);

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
			TerminalEnvironmentCollection::Replace(
				&ExtensionID,
				Variable,
				ValueStr,
			)
		},

		"append" => {
			TerminalEnvironmentCollection::Append(
				&ExtensionID,
				Variable,
				ValueStr,
			)
		},

		"prepend" => {
			TerminalEnvironmentCollection::Prepend(
				&ExtensionID,
				Variable,
				ValueStr,
			)
		},

		"delete" => {
			TerminalEnvironmentCollection::Delete(&ExtensionID, &Variable)
		},

		"clear" => TerminalEnvironmentCollection::Clear(&ExtensionID),

		"setPersistent" => {
			let Persistent =
				M!(Parameter |> Key("persistent") |> Flagged |> Or(false));

			TerminalEnvironmentCollection::SetPersistent(
				&ExtensionID,
				Persistent,
			);
		},

		"setDescription" => {
			let Description = M!(Parameter
				|> Key("description")
				|> Texted
				|> Map(|S| S.to_string()));

			TerminalEnvironmentCollection::SetDescription(
				&ExtensionID,
				Description,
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
