//! # LibraryMountain::Binary::Build::Support::AppMenu::State: the one native menu state owner
//!
//! ## Contract
//!
//! - `MenuState`: single owner of the current typed menubar template, the
//!   installed item-id invocation table, the update generation and the installer
//!   scheduling flag; managed once on the Tauri app handle by `SetAppMenu::Fn`.
//! - `Record(Window_ID, Data) -> bool`: stores the latest template, records the
//!   window id the renderer sent, bumps the generation and returns `true` exactly
//!   when the caller must start the debounced installer (none scheduled yet).
//!   Concurrent updates coalesce: the last template wins and the pending
//!   installer rebuilds once with the newest data.
//! - `Snapshot() -> (u64, Option<i64>, MenubarData)`: clones the template and its
//!   generation for one build off the lock.
//! - `Commit(Generation, Invocations) -> bool`: publishes the built invocation
//!   table and returns `true` when a newer generation arrived during the build
//!   (the installer re-arms once more); otherwise clears the scheduling flag.
//! - `Fail()`: clears the scheduling flag after a failed build so the next update
//!   retries instead of sticking scheduled.
//! - `Arm(Delay, Wake)`: arms the shared `Hosted::Debounce::Timer` for the current
//!   generation; the timer task calls `Wake(Generation)` after `Delay` and the
//!   caller re-arms when another generation arrived.
//! - `Invocation_Of(Item_ID) -> Option<MenuInvocationRow>`: the click handler
//!   reads the invocation for one Tauri menu item id.
//! - `Of(AppHandle) -> Option<Arc<MenuState>>`: the managed state, or `None` when
//!   the Tauri app setup never installed the native menu owner; `Update::Fn`
//!   refuses an update call there instead of acknowledging it.
//!
//! ## Limits
//!
//! - In-memory only: the template is not persisted across launches; the stock
//!   renderer sends it on boot.
//! - One mutex for the whole state: updates and builds only copy a template and
//!   swap a table, so the critical sections stay short.

/// The shared native menu state.
pub struct MenuState {
	Inner:Mutex<MenuSnapshot>,
}

/// The guarded state rows.
struct MenuSnapshot {
	Data:MenubarData,
	Invocations:BBTreeMap<String, MenuInvocationRow>,
	Generation:u64,
	Scheduled:bool,
	Window_ID:Option<i64>,
	Timer:Hosted::Debounce::Timer,
}

impl MenuState {
	/// Creates the empty state: no template, no invocation table, idle installer.
	pub fn New() -> Self {
		Self {
			Inner:Mutex::new(MenuSnapshot {
				Data:MenubarData::default(),
				Invocations:BBTreeMap::new(),
				Generation:0,
				Scheduled:false,
				Window_ID:None,
				Timer:Hosted::Debounce::Timer::New(),
			}),
		}
	}

	/// Stores a new template and says whether the caller must start the installer.
	///
	/// # Errors
	///
	/// None; a poisoned lock is recovered from.
	pub fn Record(&self, Window_ID:i64, Data:MenubarData) -> bool {
		let mut Inner = self.Inner.lock().unwrap_or_else(PoisonError::into_inner);

		Inner.Data = Data;

		Inner.Window_ID = Some(Window_ID);

		Inner.Generation = Inner.Generation.wrapping_add(1);

		if Inner.Scheduled {
			false
		} else {
			Inner.Scheduled = true;

			true
		}
	}

	/// Clones the template, its generation and the recorded window id.
	pub fn Snapshot(&self) -> (u64, Option<i64>, MenubarData) {
		let Inner = self.Inner.lock().unwrap_or_else(PoisonError::into_inner);

		(Inner.Generation, Inner.Window_ID, Inner.Data.clone())
	}

	/// Publishes one installed menu's invocation table; returns whether to rebuild.
	pub fn Commit(
		&self,

		Generation:u64,

		Invocations:BBTreeMap<String, MenuInvocationRow>,
	) -> bool {
		let mut Inner = self.Inner.lock().unwrap_or_else(PoisonError::into_inner);

		Inner.Invocations = Invocations;

		let More = Inner.Generation != Generation;

		if !More {
			Inner.Scheduled = false;
		}

		More
	}

	/// Arms the shared debounce timer against the current generation.
	///
	/// Returns whether a timer task was armed; the caller clears the scheduling
	/// flag through `Fail` when it was not.
	pub fn Arm<Wake>(&self, Delay:std::time::Duration, Wake:Wake) -> bool
	where
		Wake: FnOnce(u64) + Send + 'static,
	{
		let mut Inner = self.Inner.lock().unwrap_or_else(PoisonError::into_inner);

		let Generation = Inner.Generation;

		Inner.Timer.Arm(Delay, Generation, Wake)
	}

	/// Clears the scheduling flag after a failed rebuild.
	pub fn Fail(&self) {
		let mut Inner = self.Inner.lock().unwrap_or_else(PoisonError::into_inner);

		Inner.Scheduled = false;
	}

	/// Returns the invocation row for one built menu item id.
	pub fn Invocation_Of(&self, Item_ID:&str) -> Option<MenuInvocationRow> {
		let Inner = self.Inner.lock().unwrap_or_else(PoisonError::into_inner);

		Inner.Invocations.get(Item_ID).cloned()
	}
}

impl Default for MenuState {
	fn default() -> Self {
		Self::New()
	}
}

/// Returns the managed menu state, or `None` when no native menu owner exists.
pub fn Of(ApplicationHandle:&AppHandle) -> Option<Arc<MenuState>> {
	ApplicationHandle
		.try_state::<Arc<MenuState>>()
		.map(|Managed| Managed.inner().clone())
}

/// One native menu item's invocation row.
pub mod Invocation;

use std::sync::{Arc, Mutex, PoisonError};

use bbtree::unsync::BBTreeMap;

use tauri::{AppHandle, Manager};

use super::MenubarData::MenubarData;
use Invocation::MenuInvocationRow;
