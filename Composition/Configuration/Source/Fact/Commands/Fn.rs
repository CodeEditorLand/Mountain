//! # MountainComposition::Fact::Commands::Fn: Render the command registry from the store table.
//!
//! ## Contract
//!
//! - `Fn(At:&Path) -> Result<String, String>`: reads the `Command` rows from
//!   the `Knowledge.redb` store at `At` through
//!   `Store::Contract::Command::Read`, drops rows with an empty `ID` (the store
//!   contract refuses a command without an id), and renders through
//!   `Store::Build::Emit::Command_Registry::Fn`, which sorts and deduplicates
//!   by `(ID, Side)` and emits `DIGEST`, `COUNT`, `ALL`, `Known` and the `ID`
//!   constants for every current command id.
//! - `MUST` emit every current command id the fact carries: the row list is the
//!   typed store table, never a hand-written subset.
//! - Refuses an unreadable store table with a message naming the store.
//!
//! ## Limits
//!
//! - Does not write the file; `EmitCommands` owns the path and write.
//! - Rows with an empty id are not commands and are dropped.

/// Render the command registry from the store's typed command table.
///
/// # Errors
///
/// Returns a message naming the store when its table cannot be read, or the
/// renderer's refusal.
pub fn Fn(At: &Path) -> Result<String, String> {
	let mut Rows: Vec<Store::Contract::Command::Type> =
		Store::Contract::Command::Read(At)
			.map_err(|Why| format!("{}: {Why}", At.display()))?;

	Rows.retain(|Each| !Each.ID.is_empty());

	Store::Build::Emit::Command_Registry::Fn(&Rows)
		.map_err(|Why| format!("{}: {Why}", At.display()))
}

use std::path::Path;
