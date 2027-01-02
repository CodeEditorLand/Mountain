//! # LibraryMountain::Binary::Build::Support::AppMenu::State: the one native menu state owner
//!
//! ## Contract
//!
//! - `MenuState`: single owner of the current typed menubar template, the
//!   installed item-id invocation table, the update generation and the
//!   installer scheduling flag; managed once on the Tauri app handle by
//!   `SetAppMenu::Fn`.
//! - `Record(Window_ID, Data) -> bool`: stores the latest template, records the
//!   window id the renderer sent, bumps the generation and returns `true`
//!   exactly when the caller must start the debounced installer (none scheduled
//!   yet). It also persists the template JSON through the installed `Cache`
//!   hook. Concurrent updates coalesce: the last template wins and the pending
//!   installer rebuilds once with the newest data.
//! - `Snapshot() -> (u64, Option<i64>, MenubarData, bool)`: clones the
//!   template, its generation, the recorded window id and the macOS
//!   `window.nativeTabs` flag for one build off the lock.
//! - `Commit(Generation, Invocations) -> bool`: publishes the built invocation
//!   table and returns `true` when a newer generation arrived during the build
//!   (the installer re-arms once more); otherwise clears the scheduling flag.
//! - `Fail()`: clears the scheduling flag after a failed build so the next
//!   update retries instead of sticking scheduled.
//! - `Arm(Delay, Wake)`: arms the shared `Hosted::Debounce::Timer::Timer` for the
//!   current generation; the timer task calls `Wake(Generation)` after `Delay`
//!   and the caller re-arms when another generation arrived.
//! - `Invocation_Of(Item_ID) -> Option<MenuInvocationRow>`: the click handler
//!   reads the invocation for one Tauri menu item id.
//! - `Of(AppHandle) -> Option<Arc<MenuState>>`: the managed state, or `None`
//!   when the Tauri app setup never installed the native menu owner;
//!   `Update::Fn` refuses an update call there instead of acknowledging it.
//! - `Cache`: two optional hooks installed by `SetAppMenu::Fn` over the global
//!   memento (`ApplicationState::Configuration`): `Cache::Load` reads the
//!   stored `lastKnownMenubarData` template JSON at startup (`SetAppMenu::
//!   Cache_Load`), and `Cache::Store` writes the newest template JSON (upstream
//!   `stateService.setItem(Menubar.lastKnownMenubarStorageKey, menubarData)`;
//!   `SetAppMenu::Cache_Store`). `Record` calls `Store` with the template as
//!   sent; `Restore(Data, Native_Tabs)` seeds the state from the cached
//!   template without bumping the generation (the installer is started
//!   separately by `SetAppMenu::Fn` or by the first renderer update). The hooks
//!   are pointers plus the managed `Arc<ApplicationState>` the caller passes;
//!   the state never reaches `ApplicationState` itself.
//! - `Set_Native_Tabs(bool)` / the `Snapshot` flag: the upstream
//!   `currentEnableNativeTabs` preference (macOS `window.nativeTabs`); one
//!   build uses the flag of its own generation and off macOS the flag is always
//!   false. `Update::Fn` records the renderer's `window.nativeTabs` value when
//!   its payload carries it.
//!
//! ## Limits
//!
//! - The persistence is the caller's `Cache` hooks: the state never touches the
//!   memento API itself, so a route without the managed `ApplicationState`
//!   keeps `Cache::None` (no persistence) and still builds the menu. A stored
//!   template is only read by `SetAppMenu::Fn` (`Load_Cached`) and parsed with
//!   `MenubarData::Parse::Labeled`; a stale or malformed stored value is logged
//!   and dropped, never fatal.
//! - One mutex for the whole state: updates and builds only copy a template and
//!   swap a table, so the critical sections stay short.

/// The shared native menu state.
pub struct MenuState {
	Inner: Mutex<MenuSnapshot>,

	/// The managed application state used by the cache hooks, when present.
	ApplicationState: Option<Arc<ApplicationState>>,
}

/// The guarded state rows.
struct MenuSnapshot {
	Data: MenubarData,

	Invocations: BBTreeMap<String, MenuInvocationRow>,

	Generation: u64,

	Scheduled: bool,

	Window_ID: Option<i64>,

	Timer: Hosted::Debounce::Timer::Timer,

	Cache: Cache,

	Native_Tabs: bool,
}

impl MenuState {
	/// Creates the empty state: no template, no invocation table, idle
	/// installer.
	pub fn New() -> Self {
		Self {
			Inner: Mutex::new(MenuSnapshot {
				Data: MenubarData::default(),
				Invocations: BBTreeMap::new(),
				Generation: 0,
				Scheduled: false,
				Window_ID: None,
				Timer: Hosted::Debounce::Timer::Timer::New(),
				Cache: Cache::None,
				Native_Tabs: false,
			}),

			ApplicationState: None,
		}
	}

	/// Installs or clears the template persistence hooks.
	pub fn Set_Cache(&self, Cache: Cache) {
		let mut Inner =
			self.Inner.lock().unwrap_or_else(PoisonError::into_inner);

		Inner.Cache = Cache;
	}

	/// Reads the stored template JSON, or `None` when nothing is stored or no
	/// cache hook is installed.
	pub fn Load_Cached(&self) -> Option<Value> {
		let Inner = self.Inner.lock().unwrap_or_else(PoisonError::into_inner);

		Inner.Cache.Load(self.ApplicationState.as_ref())
	}

	/// Installs the `lastKnownMenubarData` global memento hooks over
	/// `ApplicationState`, or `Cache::None` when no state is managed.
	pub fn Set_ApplicationState(
		&self,

		ApplicationState: Option<Arc<ApplicationState>>,
	) {
		let mut Inner =
			self.Inner.lock().unwrap_or_else(PoisonError::into_inner);

		if ApplicationState.is_some() {
			Inner.Cache = Cache::Global_Memento {
				Load: super::SetAppMenu::Cache_Load,

				Store: super::SetAppMenu::Cache_Store,
			};
		} else {
			Inner.Cache = Cache::None;
		}

		Inner.ApplicationState = ApplicationState;
	}

	/// Seeds the template from the stored cache without starting the installer.
	/// Returns whether a template was restored.
	pub fn Restore(&self, Data: MenubarData, Native_Tabs: bool) -> bool {
		let mut Inner =
			self.Inner.lock().unwrap_or_else(PoisonError::into_inner);

		if !Inner.Data.Menus.is_empty() {
			return false;
		}

		Inner.Data = Data;

		Inner.Native_Tabs = Native_Tabs;

		true
	}

	/// Records the upstream `currentEnableNativeTabs` flag for the next build.
	pub fn Set_Native_Tabs(&self, Native_Tabs: bool) {
		let mut Inner =
			self.Inner.lock().unwrap_or_else(PoisonError::into_inner);

		Inner.Native_Tabs = Native_Tabs && cfg!(target_os = "macos");
	}

	/// Stores a new template, persists it through the cache hooks and says
	/// whether the caller must start the installer.
	///
	/// # Errors
	///
	/// None; a poisoned lock is recovered from.
	pub fn Record(&self, Window_ID: i64, Data: MenubarData) -> bool {
		let mut Inner =
			self.Inner.lock().unwrap_or_else(PoisonError::into_inner);

		let Stored = super::MenubarData::Value::Fn(&Data);

		let Cache = Inner.Cache;

		drop(Inner);

		Cache.Store(self.ApplicationState.as_ref(), Stored);

		let mut Inner =
			self.Inner.lock().unwrap_or_else(PoisonError::into_inner);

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
	pub fn Snapshot(&self) -> (u64, Option<i64>, MenubarData, bool) {
		let Inner = self.Inner.lock().unwrap_or_else(PoisonError::into_inner);

		(
			Inner.Generation,
			Inner.Window_ID,
			Inner.Data.clone(),
			Inner.Native_Tabs && cfg!(target_os = "macos"),
		)
	}

	/// Publishes one installed menu's invocation table; returns whether to
	/// rebuild.
	pub fn Commit(
		&self,

		Generation: u64,

		Invocations: BBTreeMap<String, MenuInvocationRow>,
	) -> bool {
		let mut Inner =
			self.Inner.lock().unwrap_or_else(PoisonError::into_inner);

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
	pub fn Arm<Wake>(&self, Delay: std::time::Duration, Wake: Wake) -> bool
	where
		Wake: FnOnce(u64) + Send + 'static, {
		let mut Inner =
			self.Inner.lock().unwrap_or_else(PoisonError::into_inner);

		let Generation = Inner.Generation;

		Inner.Timer.Arm(Delay, Generation, Wake)
	}

	/// Clears the scheduling flag after a failed rebuild.
	pub fn Fail(&self) {
		let mut Inner =
			self.Inner.lock().unwrap_or_else(PoisonError::into_inner);

		Inner.Scheduled = false;
	}

	/// Returns the invocation row for one built menu item id.
	pub fn Invocation_Of(&self, Item_ID: &str) -> Option<MenuInvocationRow> {
		let Inner = self.Inner.lock().unwrap_or_else(PoisonError::into_inner);

		Inner.Invocations.get(Item_ID).cloned()
	}
}

impl Default for MenuState {
	fn default() -> Self { Self::New() }
}

/// Returns the managed menu state, or `None` when no native menu owner exists.
pub fn Of(ApplicationHandle: &AppHandle) -> Option<Arc<MenuState>> {
	ApplicationHandle
		.try_state::<Arc<MenuState>>()
		.map(|Managed| Managed.inner().clone())
}

/// One native menu item's invocation row.
pub mod Invocation;

/// Template persistence hooks over the global memento.
#[derive(Clone, Copy)]
pub enum Cache {
	/// No persistence: the template lives for this process only.
	None,

	/// Read and write the `lastKnownMenubarData` global memento value.
	Global_Memento {
		/// Reads the stored value.
		Load: fn(&ApplicationState) -> Option<Value>,

		/// Stores the value (fire-and-forget memento writer).
		Store: fn(&ApplicationState, Value),
	},
}

impl Cache {
	/// Reads the stored template JSON.
	fn Load(
		&self,

		ApplicationState: Option<&Arc<ApplicationState>>,
	) -> Option<Value> {
		match self {
			Cache::None => None,

			Cache::Global_Memento { Load, .. } => {
				ApplicationState.map(|State| Load(State))
			},
		}
	}

	/// Stores the template JSON; a no-op without a cache.
	fn Store(
		&self,

		ApplicationState: Option<&Arc<ApplicationState>>,

		Value: Value,
	) {
		match self {
			Cache::None => {},

			Cache::Global_Memento { Store, .. } => {
				if let Some(State) = ApplicationState {
					Store(State, Value);
				}
			},
		}
	}
}

use std::sync::{Arc, Mutex, PoisonError};

use bbtree::unsync::BBTreeMap;
use serde_json::Value;
use tauri::{AppHandle, Manager};
use Invocation::MenuInvocationRow;

use super::MenubarData::MenubarData;
use crate::ApplicationState::State::ApplicationState::StateApplicationState as ApplicationState;
