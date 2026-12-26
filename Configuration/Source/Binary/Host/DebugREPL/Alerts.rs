//! # LibraryMountain::Binary::Host::DebugREPL::Alerts: bounded alert ledger
//!
//! ## Contract
//!
//! - `Begin(<Message>, <Title>, <Kind>) -> u64`: appends a `pending` record
//!   (dropping the oldest beyond `Capacity::Const` = 64) and returns its id.
//! - `Finish(<Id>, Result<Value, String>)`: records the dialog outcome on the
//!   matching record: `Ok({response})` -> `answered` with the button index,
//!   `Err` -> `failed` with the error text, then wakes waiters.
//! - `Wait(<Id>, <Millis>) -> Option<Record>`: blocks until the record leaves
//!   `pending` or the timeout elapses; returns the latest record.
//! - `List() -> Vec<Record>` / `Last() -> Option<Record>` / `Find(<Id>) ->
//!   Option<Record>`: point-in-time snapshots for the reply forms.
//! - `Record::Json() -> Value`: `{id, message, title, type, status, response,
//!   error, opened_at_ms}`.
//!
//! ## Limits
//!
//! - In-memory only; bounded to 64 records; a record whose dialog outlives the
//!   ring is dropped without error.
//! - No persistence: lost on process exit.

/// One recorded alert and its dialog outcome.
#[derive(Clone)]
pub struct Record {

	/// Monotonic alert id (starts at 1).
	pub Id:u64,

	/// Effective message shown (or the handler's fallback when empty).
	pub Message:String,

	/// Effective title shown (or the handler's fallback when empty).
	pub Title:String,

	/// Dialog kind: `info`, `warning` or `error`.
	pub Kind:String,

	/// `pending`, `answered` or `failed`.
	pub Status:&'static str,

	/// Zero-based button index returned by `ShowMessageBox`.
	pub Response:Option<i64>,

	/// Dialog failure text when `Status` is `failed`.
	pub Error:Option<String>,

	/// Milliseconds since the REPL boot clock when the dialog was requested.
	pub OpenedAt:u64,
}

impl Record {

	/// Renders the record as the JSON object used by every alert reply.
	pub fn Json(&self) -> Value {
		json!({
			"error": self.Error,
			"id": self.Id,
			"message": self.Message,
			"opened_at_ms": self.OpenedAt,
			"response": self.Response,
			"status": self.Status,
			"title": self.Title,
			"type": self.Kind,
		})
	}
}

/// How many alert records the ledger keeps.
pub(in super::super) const Capacity:usize = 64;

/// Appends a pending alert record and returns its id.
pub fn Begin(Message:String, Title:String, Kind:String) -> u64 {

	static Next:AtomicU64 = AtomicU64::new(1);

	let Id = Next.fetch_add(1, Ordering::Relaxed);

	let (Lock, _) = Store();

	let mut Guard = Lock.lock().unwrap_or_else(|Each| Each.into_inner());

	if Guard.len() >= Capacity {
		Guard.pop_front();
	}

	Guard.push_back(Record {
		Id,
		Message,
		Title,
		Kind,
		Status:"pending",
		Response:None,
		Error:None,
		OpenedAt:super::super::Config::Booted::Fn().elapsed().as_millis()

			as u64,
	});

	Id
}

/// Records the dialog outcome for `Id` and wakes waiters.
pub fn Finish(Id:u64, Outcome:Result<Value, String>) {

	let (Lock, Signal) = Store();

	let mut Guard = Lock.lock().unwrap_or_else(|Each| Each.into_inner());

	if let Some(Entry) = Guard.iter_mut().find(|Each| Each.Id == Id) {
		match Outcome {
			Ok(Answer) => {
				Entry.Status = "answered";

				Entry.Response = Some(
					Answer
						.get("response")
						.and_then(Value::as_i64)
						.unwrap_or(-1),
				);
			},

			Err(Message) => {
				Entry.Status = "failed";

				Entry.Error = Some(Message);
			},
		}
	}

	Signal.notify_all();
}

/// Waits until alert `Id` leaves `pending` or `Millis` elapses.
pub fn Wait(Id:u64, Millis:u64) -> Option<Record> {

	let (Lock, Signal) = Store();

	let Deadline =
		std::time::Instant::now() + std::time::Duration::from_millis(Millis);

	let mut Guard = Lock.lock().unwrap_or_else(|Each| Each.into_inner());

	loop {
		let Current = Guard.iter().find(|Each| Each.Id == Id).cloned();

		match Current.as_ref() {
			None => return None,

			Some(Entry) if Entry.Status != "pending" => return Current,

			_ => {},
		}

		let Now = std::time::Instant::now();

		if Now >= Deadline {
			return Current;
		}

		let (Next, _) = Signal
			.wait_timeout(Guard, Deadline - Now)
			.unwrap_or_else(|Each| Each.into_inner());

		Guard = Next;
	}
}

/// Returns a clone of alert `Id`, if it is still in the ledger.
pub fn Find(Id:u64) -> Option<Record> {

	let (Lock, _) = Store();

	Lock.lock()
		.unwrap_or_else(|Each| Each.into_inner())
		.iter()
		.find(|Each| Each.Id == Id)
		.cloned()
}

/// Returns every alert record, oldest first.
pub fn List() -> Vec<Record> {

	let (Lock, _) = Store();

	Lock.lock()
		.unwrap_or_else(|Each| Each.into_inner())
		.iter()
		.cloned()
		.collect()
}

/// Returns the most recent alert record, if any.
pub fn Last() -> Option<Record> {

	let (Lock, _) = Store();

	Lock.lock().unwrap_or_else(|Each| Each.into_inner()).back().cloned()
}

/// The ledger storage and its completion signal.
fn Store() -> &'static (Mutex<VecDeque<Record>>, Condvar) {

	static Store:OnceLock<(Mutex<VecDeque<Record>>, Condvar)> = OnceLock::new();

	Store.get_or_init(|| (Mutex::new(VecDeque::new()), Condvar::new()))
}

use std::{
	collections::VecDeque,
	sync::{
		Condvar,
		Mutex,
		OnceLock,
		atomic::{AtomicU64, Ordering},
	},
};

use serde_json::{Value, json};
