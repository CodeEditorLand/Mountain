//! # LibraryMountain::IPC::WindServiceHandlers::GitHub::ReleaseClient: `github:releaseClient`

/// Drops one GitHub client lease (`github:releaseClient`).
pub fn Fn(Arguments: &[Value]) -> Result<Value, String> {
	let ClientID = ClientIDOf::Fn(Arguments, "github:releaseClient")?;

	let mut Guard = Locked::Fn();

	Guard.Leases.remove(&ClientID);

	Ok(Value::Null)
}

use serde_json::Value;

use super::Service::{Argument::ClientIDOf, Table::Locked};
