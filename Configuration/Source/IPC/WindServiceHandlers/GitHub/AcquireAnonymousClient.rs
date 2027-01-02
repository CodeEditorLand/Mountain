//! # LibraryMountain::IPC::WindServiceHandlers::GitHub::AcquireAnonymousClient: `github:acquireAnonymousClient`

/// Registers one anonymous GitHub client lease for the caller's `clientId`
/// (`github:acquireAnonymousClient`).
pub fn Fn(Arguments: &[Value]) -> Result<Value, String> {
	let ClientID = ClientIDOf::Fn(Arguments, "github:acquireAnonymousClient")?;

	let mut Guard = Locked::Fn();

	if Guard.Leases.contains_key(&ClientID) {
		return Err(String::from("GitHub client lease already exists"));
	}

	Guard.Leases.insert(
		ClientID,
		Lease {
			Authorization: None,

			Token: String::new(),

			ApiBaseUri: String::from("https://api.github.com"),

			GraphQlUri: String::from("https://api.github.com/graphql"),

			RawBaseUri: Some(String::from("https://raw.githubusercontent.com")),
		},
	);

	Ok(Value::Null)
}

use serde_json::Value;

use super::Service::{
	Argument::ClientIDOf,
	Table::{Lease::Struct as Lease, Locked},
};
