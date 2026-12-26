//! # LibraryMountain::Environment::Runtime::DiagnosticProvider::History: bounded diagnostic history
//!
//! ## Contract
//!
//! - `Entry`: one recorded post-update snapshot for an owner/resource pair:
//!   `sequence` (monotonic, starts at 1), `timestampMillis`, `owner`, `uri`,
//!   `markers` (the full marker DTOs after the update, empty for a clear),
//!   `truncated` and `kind` (`"set"` or `"clear"`). Serialized camelCase.
//! - `State`: bounded FIFO history: `Capacity` entries in total (default 256)
//!   and `PerOwnerCapacity` entries per owner (default 64; `0` disables the
//!   per-owner bound). Recording past either bound evicts the oldest entries
//!   first.
//! - `Record(&mut State, Owner, Uri, Markers, Truncated, Kind, TimestampMillis)
//!   -> u64`: appends one entry, enforces both bounds and returns the assigned
//!   sequence.
//! - `Query(&State, Owners, Uri, SinceSequence, Limit) -> Vec<Entry>`: returns
//!   matching entries newest-first, at most `Limit` (`0` yields none).
//! - `StoreRecord` / `StoreQuery` / `StoreClear`: process-wide history used by
//!   the provider. `SetDiagnostics` records every changed URI,
//!   `ClearDiagnostics` records every cleared URI with its prior markers and
//!   `DisposeDiagnosticCollection` records the disposed owner's prior URIs.
//! - History is read back through the `GetAllDiagnostics` filter key `history`
//!   (`true` or `{ limit?, sinceSequence? }`), scoped by the same `owner` and
//!   `uri` filter keys; the response is `{ count, history: [Entry...] }`.
//!
//! ## Limits
//!
//! - In-memory only: history resets when the process exits and is not persisted
//!   to disk or synchronized across remote hosts.
//! - There is no dedicated `Common::Diagnostic::Manager::Trait` method for
//!   history yet; the filter key is the local read surface until the contract
//!   grows one.
//! - Every `SetDiagnostics` entry is recorded, including clears of URIs that
//!   held no markers; the bounds above cap the noise.

/// One recorded diagnostic snapshot for an owner/resource pair.
#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Entry {
	/// Monotonic sequence number assigned when the snapshot was recorded.
	pub Sequence:u64,

	/// Wall-clock time of the record in milliseconds since the Unix epoch.
	pub TimestampMillis:u64,

	/// Owner that reported the update.
	pub Owner:String,

	/// Resource URI whose markers changed.
	pub Uri:String,

	/// Post-update markers for the resource (empty for a clear).
	pub Markers:Vec<MarkerDataDTO>,

	/// Whether the reporting batch marked the resource as truncated.
	pub Truncated:bool,

	/// `"set"` for a non-empty snapshot, `"clear"` for an empty one.
	pub Kind:String,
}

/// Bounded in-memory history state.
#[derive(Debug, Clone)]
pub(crate) struct State {
	/// Recorded entries ordered oldest-first.
	pub(crate) Entries:Vec<Entry>,

	/// Maximum number of entries kept in total.
	pub(crate) Capacity:usize,

	/// Maximum number of entries kept per owner (`0` disables the bound).
	pub(crate) PerOwnerCapacity:usize,

	/// Sequence number that will be assigned to the next recorded entry.
	pub(crate) NextSequence:u64,
}

impl Default for State {
	fn default() -> Self {
		Self {
			Entries:Vec::new(),

			Capacity:256,

			PerOwnerCapacity:64,

			NextSequence:1,
		}
	}
}

/// Appends one snapshot to `History`, enforcing the per-owner and total
/// bounds, and returns its sequence number.
pub(crate) fn Record(
	History:&mut State,

	Owner:&str,

	Uri:&str,

	Markers:Vec<MarkerDataDTO>,

	Truncated:bool,

	Kind:&str,

	TimestampMillis:u64,
) -> u64 {
	let Sequence = History.NextSequence;

	History.NextSequence = History.NextSequence.wrapping_add(1);

	History.Entries.push(Entry {
		Sequence,

		TimestampMillis,

		Owner:Owner.to_string(),

		Uri:Uri.to_string(),

		Markers,

		Truncated,

		Kind:Kind.to_string(),
	});

	if History.PerOwnerCapacity > 0 {
		let mut Owned = History
			.Entries
			.iter()
			.filter(|Each| Each.Owner.as_str() == Owner)
			.count();

		let mut Index = 0;

		while Owned > History.PerOwnerCapacity && Index < History.Entries.len()
		{
			if History.Entries[Index].Owner.as_str() == Owner {
				History.Entries.remove(Index);

				Owned -= 1;
			} else {
				Index += 1;
			}
		}
	}

	while History.Entries.len() > History.Capacity {
		History.Entries.remove(0);
	}

	Sequence
}

/// Returns matching history entries newest-first, at most `Limit`.
pub(crate) fn Query(
	History:&State,

	Owners:Option<&[String]>,

	Uri:Option<&str>,

	SinceSequence:Option<u64>,

	Limit:usize,
) -> Vec<Entry> {
	if Limit == 0 {
		return Vec::new();
	}

	let mut Matched = Vec::new();

	for Each in History.Entries.iter().rev() {
		if let Some(Owners) = Owners {
			if !Owners.iter().any(|Owner| Owner.as_str() == Each.Owner.as_str())
			{
				continue;
			}
		}

		if let Some(Uri) = Uri {
			if Each.Uri.as_str() != Uri {
				continue;
			}
		}

		if let Some(Since) = SinceSequence {
			if Each.Sequence < Since {
				continue;
			}
		}

		Matched.push(Each.clone());

		if Matched.len() >= Limit {
			break;
		}
	}

	Matched
}

fn Shared() -> &'static Mutex<State> {
	static SharedHistory:OnceLock<Mutex<State>> = OnceLock::new();

	SharedHistory.get_or_init(|| Mutex::new(State::default()))
}

fn NowMillis() -> u64 {
	std::time::SystemTime::now()
		.duration_since(std::time::UNIX_EPOCH)
		.map(|Duration| Duration.as_millis() as u64)
		.unwrap_or(0)
}

/// Records one provider-driven snapshot in the process-wide history.
pub(crate) fn StoreRecord(
	Owner:&str,

	Uri:&str,

	Markers:Vec<MarkerDataDTO>,

	Truncated:bool,

	Kind:&str,
) -> u64 {
	let mut Guard =
		Shared().lock().unwrap_or_else(|Poisoned| Poisoned.into_inner());

	Record(&mut Guard, Owner, Uri, Markers, Truncated, Kind, NowMillis())
}

/// Reads the process-wide history.
pub(crate) fn StoreQuery(
	Owners:Option<&[String]>,

	Uri:Option<&str>,

	SinceSequence:Option<u64>,

	Limit:usize,
) -> Vec<Entry> {
	let Guard =
		Shared().lock().unwrap_or_else(|Poisoned| Poisoned.into_inner());

	Query(&Guard, Owners, Uri, SinceSequence, Limit)
}

/// Clears the process-wide history and resets its sequence counter.
#[allow(dead_code)]
pub(crate) fn StoreClear() {
	let mut Guard =
		Shared().lock().unwrap_or_else(|Poisoned| Poisoned.into_inner());

	Guard.Entries.clear();

	Guard.NextSequence = 1;
}

use std::sync::{Mutex, OnceLock};

use serde::{Deserialize, Serialize};

use crate::ApplicationState::DTO::Marker::MarkerDataDTO::Struct as MarkerDataDTO;
