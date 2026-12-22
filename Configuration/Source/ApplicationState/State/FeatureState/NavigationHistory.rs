//! # LibraryMountain::ApplicationState::State::FeatureState::NavigationHistory: the back and forward history
//!
//! ## Contract
//!
//! - `CanGoBack() -> bool`: `true` when the stack is non-empty and `Index > 0`.
//! - `CanGoForward() -> bool`: `true` when the stack is non-empty and `Index +
//!   1 < len`.
//! - `GoBack() -> Option<String>` and `GoForward() -> Option<String>`: move the
//!   cursor one entry and return the URI now active.
//! - `Push(<URI>) -> ()`: truncates the forward tail at `Index + 1` and appends
//!   `<URI>`, making it the active entry.
//! - `Clear() -> ()` empties the stack; `GetStack() -> Vec<String>` returns the
//!   URIs oldest first.
//! - `MUST` keep `Index` pointing at the active entry, and at 0 when the stack
//!   is empty.
//! - `MUST` read and move the stack and its cursor under one lock, so a
//!   concurrent reader never sees one without the other and there is no
//!   lock-order rule between the stack and the cursor (mechanism: one
//!   `Mutex<History>`; the former two-lock `Stack`/`Index` TOCTOU is gone).
//! - Refuses a step past either end: `GoBack` at `Index == 0` and `GoForward`
//!   at the last entry return `None` (mechanism: `Option`).
//!
//! ## Limits
//!
//! - Does not deduplicate entries or cap the stack length.
//! - `GoBack` and `GoForward` return the URI now active, not the one left.
//!
//! Because: the stack and the cursor are one invariant - a cursor without its
//! stack names no entry - so they share one lock and no lock order exists.

use std::sync::Arc;

use parking_lot::Mutex;

use crate::dev_log;

/// The history entries and the active cursor, read and moved together.
struct History {

	/// The ordered list of visited URIs (oldest first).
	Stack:Vec<String>,

	/// Current position in the stack (0-based). Points to the active entry.
	Index:usize,
}

/// Tracks the editor navigation history stack (back/forward).
/// Implements a cursor-based navigation stack where `Index` points to the
/// current position. GoBack decrements the index; GoForward increments it.
/// Pushing a new entry truncates forward history.
#[derive(Clone)]
pub struct NavigationHistoryState {

	/// The stack and its cursor under one lock.
	Inner:Arc<Mutex<History>>,
}

impl Default for NavigationHistoryState {

	fn default() -> Self {
		dev_log!(
			"history",

			"[NavigationHistoryState] Initializing default navigation history \
			 state..."
		);

		Self {
			Inner:Arc::new(Mutex::new(History { Index:0, Stack:Vec::new() })),
		}
	}
}

impl NavigationHistoryState {

	/// Returns `true` if there is a previous location to navigate to.
	pub fn CanGoBack(&self) -> bool {
		let History = self.Inner.lock();

		!History.Stack.is_empty() && History.Index > 0
	}

	/// Returns `true` if there is a next location to navigate to.
	pub fn CanGoForward(&self) -> bool {
		let History = self.Inner.lock();

		!History.Stack.is_empty() && History.Index + 1 < History.Stack.len()
	}

	/// Decrement the history index (go back). Returns the URI now active, or
	/// `None` if already at the beginning.
	pub fn GoBack(&self) -> Option<String> {
		let (Index, URI) = {
			let mut History = self.Inner.lock();

			if History.Stack.is_empty() || History.Index == 0 {
				return None;
			}

			History.Index -= 1;

			(History.Index, History.Stack.get(History.Index).cloned())
		};

		dev_log!(
			"history",

			"[NavigationHistoryState] GoBack → index={} uri={:?}",

			Index,

			URI
		);

		URI
	}

	/// Increment the history index (go forward). Returns the URI now active,
	/// or `None` if already at the end.
	pub fn GoForward(&self) -> Option<String> {
		let (Index, URI) = {
			let mut History = self.Inner.lock();

			if History.Stack.is_empty()

				|| History.Index + 1 >= History.Stack.len()

			{
				return None;
			}

			History.Index += 1;

			(History.Index, History.Stack.get(History.Index).cloned())
		};

		dev_log!(
			"history",

			"[NavigationHistoryState] GoForward → index={} uri={:?}",

			Index,

			URI
		);

		URI
	}

	/// Push a URI onto the navigation stack. Truncates any forward history
	/// beyond the current index.
	pub fn Push(&self, URI:String) {
		let Index = {
			let mut History = self.Inner.lock();

			// Truncate forward history.
			let NewIndex = History.Index + 1;

			History.Stack.truncate(NewIndex);

			History.Stack.push(URI.clone());

			History.Index = History.Stack.len() - 1;

			History.Index
		};

		dev_log!(
			"history",

			"[NavigationHistoryState] Push uri={} index={}",

			URI,

			Index
		);
	}

	/// Clear the entire navigation stack.
	pub fn Clear(&self) {
		{
			let mut History = self.Inner.lock();

			History.Stack.clear();

			History.Index = 0;
		}

		dev_log!("history", "[NavigationHistoryState] Stack cleared");
	}

	/// Return all URIs in the stack (oldest first).
	pub fn GetStack(&self) -> Vec<String> { self.Inner.lock().Stack.clone() }
}

#[cfg(test)]
mod Test {
	use super::*;

	/// The cursor always names an entry when the stack is non-empty, and is 0
	/// when the stack is empty.
	fn AssertInvariant(State:&NavigationHistoryState) {
		let History = State.Inner.lock();

		if History.Stack.is_empty() {
			assert_eq!(History.Index, 0);
		} else {
			assert!(History.Index < History.Stack.len());
		}
	}

	/// Push three entries, walk back and forward, and hit both ends.
	#[test]
	fn test_round_trip() {
		let State = NavigationHistoryState::default();

		assert!(!State.CanGoBack());

		assert!(!State.CanGoForward());

		assert_eq!(State.GoBack(), None);

		assert_eq!(State.GoForward(), None);

		assert_eq!(State.GetStack(), Vec::<String>::new());

		AssertInvariant(&State);

		State.Push("a".to_string());

		State.Push("b".to_string());

		State.Push("c".to_string());

		assert_eq!(
			State.GetStack(),

			vec!["a".to_string(), "b".to_string(), "c".to_string()]
		);

		assert!(State.CanGoBack());

		assert!(!State.CanGoForward());

		assert_eq!(State.GoForward(), None);

		AssertInvariant(&State);

		assert_eq!(State.GoBack(), Some("b".to_string()));

		assert!(State.CanGoBack());

		assert!(State.CanGoForward());

		AssertInvariant(&State);

		assert_eq!(State.GoForward(), Some("c".to_string()));

		assert!(!State.CanGoForward());

		assert_eq!(State.GoForward(), None);

		assert_eq!(State.GoBack(), Some("b".to_string()));

		assert_eq!(State.GoBack(), Some("a".to_string()));

		assert_eq!(State.GoBack(), None);

		assert!(!State.CanGoBack());

		assert!(State.CanGoForward());

		AssertInvariant(&State);
	}

	/// Pushing after going back drops the forward tail.
	#[test]
	fn test_push_truncates_forward_tail() {
		let State = NavigationHistoryState::default();

		State.Push("a".to_string());

		State.Push("b".to_string());

		State.Push("c".to_string());

		assert_eq!(State.GoBack(), Some("b".to_string()));

		assert_eq!(State.GoBack(), Some("a".to_string()));

		State.Push("d".to_string());

		assert_eq!(State.GetStack(), vec!["a".to_string(), "d".to_string()]);

		assert!(!State.CanGoForward());

		assert_eq!(State.GoForward(), None);

		assert!(State.CanGoBack());

		assert_eq!(State.GoBack(), Some("a".to_string()));

		AssertInvariant(&State);
	}

	/// Clearing empties the stack and resets the cursor; pushing works again.
	#[test]
	fn test_clear() {
		let State = NavigationHistoryState::default();

		State.Push("a".to_string());

		State.Push("b".to_string());

		assert_eq!(State.GoBack(), Some("a".to_string()));

		State.Clear();

		assert_eq!(State.GetStack(), Vec::<String>::new());

		assert!(!State.CanGoBack());

		assert!(!State.CanGoForward());

		assert_eq!(State.GoBack(), None);

		assert_eq!(State.GoForward(), None);

		AssertInvariant(&State);

		State.Push("c".to_string());

		assert_eq!(State.GetStack(), vec!["c".to_string()]);

		assert!(!State.CanGoBack());

		assert!(!State.CanGoForward());

		assert_eq!(State.GoBack(), None);

		AssertInvariant(&State);
	}

	/// Clones share the same locked history.
	#[test]
	fn test_clone_shares_history() {
		let State = NavigationHistoryState::default();

		let Clone = State.clone();

		Clone.Push("a".to_string());

		Clone.Push("b".to_string());

		assert_eq!(State.GetStack(), vec!["a".to_string(), "b".to_string()]);

		assert_eq!(State.GoBack(), Some("a".to_string()));

		assert_eq!(Clone.GoForward(), Some("b".to_string()));

		AssertInvariant(&State);
	}
}
