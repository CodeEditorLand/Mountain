//! # LibraryMountain::Environment::Runtime::TerminalEnvironmentCollection::Apply::ParsePayload: parses the wire payload `{ extensionId, variable, value }` into `(ExtensionID, Variable, Value)`

/// Parses the wire payload `{ extensionId, variable, value }` into
/// `(ExtensionID, Variable, Value)`. Missing fields surface as empty strings;
/// the dispatcher discards calls whose ExtensionID is empty.
pub fn Fn(Payload: &Value) -> (String, String, String) {
	(
		M!(Payload |> Key("extensionId") |> Texted |> Or("") |> Genic),
		M!(Payload |> Key("variable") |> Texted |> Or("") |> Genic),
		M!(Payload |> Key("value") |> Texted |> Or("") |> Genic),
	)
}

use std::sync::OnceLock;

use serde_json::{Value, json};
