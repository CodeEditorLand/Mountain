//! # LibraryMountain::ApplicationState::State::ConfigurationState::MementoChange::Registry: per-state memento change registry
//!
//! ## Contract
//!
//! - Owns value listeners (filtered by scope and optional key), target
//!   listeners (filtered by optional scope), storage-target metadata sidecars
//!   for both scopes, and persistence flush hooks.
//! - `SubscribeValue` / `SubscribeTarget` / `RegisterFlushHook` return a
//!   `Subscription::Struct` guard; dropping it unsubscribes.
//! - `Publish` snapshots matching callbacks under the listener read lock and
//!   invokes them after releasing it, so callbacks may read state or
//!   subscribe/unsubscribe without deadlocking.
//! - `RecordSet` / `RecordClear` / `RecordReplaceAll` / `RecordClearAll` update
//!   target metadata and publish VS Code-shaped change events: same-value
//!   writes emit no value event, clearing a missing key emits no event,
//!   removals carry `Target: None`, and clear-all carries `Key: None`. Writing
//!   `TARGET_KEY` raw replaces the scope's target metadata from the JSON marker
//!   map and publishes only a target-change event.
//! - Default-mode writers wrap their map read-modify-write in `Serialize`, the
//!   registry's mutation gate, so the old value passed to `Record*` is the
//!   value the write actually replaced even when writers race. The gate is
//!   released before any event is published, so callbacks may re-enter state.
//!
//! ## Limits
//!
//! - Metadata is an in-memory sidecar, not persisted into snapshots.
//! - Events are delivered synchronously on the mutating thread; a slow callback
//!   delays the writer.

use std::{
	collections::HashMap,
	sync::{
		Arc,
		atomic::{AtomicU64, Ordering},
	},
};

use parking_lot::{Mutex, RwLock};
use serde_json::Value;

use super::{
	Event::Struct as Event,
	FlushHook,
	Kind::Enum as Kind,
	Scope::Enum as Scope,
	Subscription::Struct as Subscription,
	Target::Enum as Target,
	TargetKey,
};

/// Callback stored for a value-change subscription.
pub type ValueCallback = Arc<dyn Fn(&Event) + Send + Sync>;

/// Callback stored for a target-change subscription.
pub type TargetCallback = Arc<dyn Fn(Scope) + Send + Sync>;

/// One value-change listener entry.
struct ValueListener {
	/// Scope the listener filters on.
	Scope:Scope,

	/// Optional key filter; `None` receives every key in the scope.
	Key:Option<String>,

	/// Invoked for each matching event.
	Callback:ValueCallback,
}

/// One target-change listener entry.
struct TargetListener {
	/// Optional scope filter; `None` receives both scopes.
	Scope:Option<Scope>,

	/// Invoked with the scope whose target metadata changed.
	Callback:TargetCallback,
}

/// Shared per-`ConfigurationState` memento change registry.
pub struct Struct {
	/// Next identifier handed to a listener, flush hook or subscription.
	NextId:AtomicU64,

	/// Value-change listeners keyed by subscription identifier.
	ValueListeners:RwLock<HashMap<u64, ValueListener>>,

	/// Target-change listeners keyed by subscription identifier.
	TargetListeners:RwLock<HashMap<u64, TargetListener>>,

	/// Storage-target metadata per scope and memento key.
	Targets:RwLock<HashMap<Scope, HashMap<String, Target>>>,

	/// Persistence flush hooks keyed by registration identifier.
	FlushHooks:RwLock<HashMap<u64, FlushHook::Type>>,

	/// Serializes read-modify-write mutations of the default-mode memento maps
	/// so the old value recorded in a change event is the value the write
	/// actually replaced. Never held while callbacks run.
	MutationGate:Mutex<()>,
}

impl Struct {
	/// Creates an empty registry.
	pub fn new() -> Self {
		Self {
			NextId:AtomicU64::new(0),

			ValueListeners:RwLock::new(HashMap::new()),

			TargetListeners:RwLock::new(HashMap::new()),

			Targets:RwLock::new(HashMap::new()),

			FlushHooks:RwLock::new(HashMap::new()),

			MutationGate:Mutex::new(()),
		}
	}

	/// Allocates the next registry identifier.
	fn Next(&self) -> u64 { self.NextId.fetch_add(1, Ordering::Relaxed) }

	/// Runs `Work` while holding the memento mutation gate and returns its
	/// result.
	///
	/// Default-mode writers wrap their map read-modify-write in this gate so a
	/// concurrent writer cannot interleave between reading the old value and
	/// applying the new one. Event publication happens after the gate is
	/// released, so listener callbacks may safely re-enter the state.
	pub(crate) fn Serialize<F, R>(&self, Work:F) -> R
	where
		F: FnOnce() -> R, {
		let _Gate = self.MutationGate.lock();

		Work()
	}

	/// Registers a value-change listener for `Scope` and optional `Key`.
	pub fn SubscribeValue(
		self: &Arc<Self>,

		Scope:Scope,

		Key:Option<String>,

		Callback:ValueCallback,
	) -> Subscription {
		let Id = self.Next();

		let _ = self
			.ValueListeners
			.write()
			.insert(Id, ValueListener { Scope, Key, Callback });

		Subscription::new(Arc::downgrade(self), Id)
	}

	/// Registers a target-change listener for an optional `Scope` filter.
	pub fn SubscribeTarget(
		self: &Arc<Self>,

		Scope:Option<Scope>,

		Callback:TargetCallback,
	) -> Subscription {
		let Id = self.Next();

		let _ = self
			.TargetListeners
			.write()
			.insert(Id, TargetListener { Scope, Callback });

		Subscription::new(Arc::downgrade(self), Id)
	}

	/// Registers a persistence flush hook awaited by `FlushMemento`.
	pub fn RegisterFlushHook(
		self: &Arc<Self>,

		Hook:FlushHook::Type,
	) -> Subscription {
		let Id = self.Next();

		let _ = self.FlushHooks.write().insert(Id, Hook);

		Subscription::new(Arc::downgrade(self), Id)
	}

	/// Removes the listener or hook registered under `Id`, if any.
	pub fn Unsubscribe(&self, Id:u64) {
		let _ = self.ValueListeners.write().remove(&Id);

		let _ = self.TargetListeners.write().remove(&Id);

		let _ = self.FlushHooks.write().remove(&Id);
	}

	/// Returns a snapshot of registered flush hooks in registration order.
	pub fn FlushHooks(&self) -> Vec<FlushHook::Type> {
		let Hooks = self.FlushHooks.read();

		let mut Entries:Vec<(u64, FlushHook::Type)> =
			Hooks.iter().map(|(Id, Hook)| (*Id, Arc::clone(Hook))).collect();

		Entries.sort_by_key(|(Id, _)| *Id);

		Entries.into_iter().map(|(_, Hook)| Hook).collect()
	}

	/// Publishes a value-change event to matching listeners.
	pub fn Publish(&self, Change:Event) {
		let Callbacks:Vec<ValueCallback> = {
			let Listeners = self.ValueListeners.read();

			Listeners
				.values()
				.filter(|Listener| {
					Listener.Scope == Change.Scope
						&& Listener.Key.as_deref().map_or(true, |Key| {
							Change.Key.as_deref() == Some(Key)
						})
				})
				.map(|Listener| Arc::clone(&Listener.Callback))
				.collect()
		};

		for Callback in Callbacks {
			Callback(&Change);
		}
	}

	/// Publishes a target-change event for `Scope`.
	pub fn PublishTarget(&self, Scope:Scope) {
		let Callbacks:Vec<TargetCallback> = {
			let Listeners = self.TargetListeners.read();

			Listeners
				.values()
				.filter(|Listener| {
					Listener.Scope.map_or(true, |Filtered| Filtered == Scope)
				})
				.map(|Listener| Arc::clone(&Listener.Callback))
				.collect()
		};

		for Callback in Callbacks {
			Callback(Scope);
		}
	}

	/// Records or clears target metadata for one key; returns whether the
	/// metadata changed.
	pub fn SetTarget(
		&self,

		Scope:Scope,

		Key:&str,

		Target:Option<Target>,
	) -> bool {
		let mut Targets = self.Targets.write();

		match Target {
			Some(Target) => {
				let ScopeTargets = Targets.entry(Scope).or_default();

				if ScopeTargets.get(Key) == Some(&Target) {
					false
				} else {
					let _ = ScopeTargets.insert(Key.to_string(), Target);

					true
				}
			},

			None => {
				Targets
					.get_mut(&Scope)
					.and_then(|ScopeTargets| ScopeTargets.remove(Key))
					.is_some()
			},
		}
	}

	/// Replaces every target entry of `Scope` with `NewTargets`.
	pub fn ReplaceTargets(
		&self,

		Scope:Scope,

		NewTargets:HashMap<String, Target>,
	) {
		let mut Targets = self.Targets.write();

		if NewTargets.is_empty() {
			let _ = Targets.remove(&Scope);
		} else {
			let _ = Targets.insert(Scope, NewTargets);
		}
	}

	/// Removes every target entry of `Scope`; returns whether any existed.
	pub fn ClearTargets(&self, Scope:Scope) -> bool {
		self.Targets
			.write()
			.remove(&Scope)
			.map_or(false, |ScopeTargets| !ScopeTargets.is_empty())
	}

	/// Returns the recorded target keys of `Scope` matching `Target`, sorted
	/// ascending. Callers that need only live keys filter by storage presence.
	pub fn KeysForTarget(&self, Scope:Scope, Target:Target) -> Vec<String> {
		let Targets = self.Targets.read();

		let mut Keys:Vec<String> = Targets
			.get(&Scope)
			.map(|ScopeTargets| {
				ScopeTargets
					.iter()
					.filter(|(_, Recorded)| **Recorded == Target)
					.map(|(Key, _)| Key.clone())
					.collect()
			})
			.unwrap_or_default();

		Keys.sort();

		Keys
	}

	/// Records a single-key write and publishes matching change events.
	///
	/// Same-value writes emit no value event, but still update target
	/// metadata and may emit a target-change event. Writing `TARGET_KEY` raw
	/// replaces the scope's target metadata from its JSON marker map and
	/// emits only a target-change event.
	pub fn RecordSet(
		&self,

		Scope:Scope,

		Key:&str,

		Old:Option<Value>,

		New:Value,

		Target:Option<Target>,

		External:bool,
	) {
		if Key == TargetKey::Const {
			if Old.as_ref() == Some(&New) {
				return;
			}

			self.ReplaceTargets(Scope, ParseTargetMarkers(&New));

			self.PublishTarget(Scope);

			return;
		}

		if self.SetTarget(Scope, Key, Target) {
			self.PublishTarget(Scope);
		}

		if Old.as_ref() != Some(&New) {
			self.Publish(Event {
				Scope,

				Key:Some(Key.to_string()),

				Target,

				External,

				OldValue:Old,

				NewValue:Some(New),

				Kind:Kind::Set,
			});
		}
	}

	/// Records a single-key removal and publishes matching change events.
	///
	/// Clearing a missing key emits no event. Clearing `TARGET_KEY` raw clears
	/// the scope's target metadata and emits only a target-change event.
	pub fn RecordClear(
		&self,

		Scope:Scope,

		Key:&str,

		Old:Option<Value>,

		External:bool,
	) {
		if Key == TargetKey::Const {
			if Old.is_none() {
				return;
			}

			let _ = self.ClearTargets(Scope);

			self.PublishTarget(Scope);

			return;
		}

		if self.SetTarget(Scope, Key, None) {
			self.PublishTarget(Scope);
		}

		if let Some(OldValue) = Old {
			self.Publish(Event {
				Scope,

				Key:Some(Key.to_string()),

				Target:None,

				External,

				OldValue:Some(OldValue),

				NewValue:None,

				Kind:Kind::Clear,
			});
		}
	}

	/// Records a whole-map replacement as per-key `Set`/`Clear` events for
	/// keys whose presence or value changed.
	///
	/// Target metadata is replaced from a `TARGET_KEY` entry in `New` when
	/// present, otherwise cleared. One target-change event is published when
	/// the metadata changed or `TARGET_KEY` itself was written.
	pub fn RecordReplaceAll(
		&self,

		Scope:Scope,

		Old:&HashMap<String, Value>,

		New:&HashMap<String, Value>,

		External:bool,
	) {
		let OldTargets:HashMap<String, Target> =
			self.Targets.read().get(&Scope).cloned().unwrap_or_default();

		let HasMarker = New.contains_key(TargetKey::Const);

		let NewTargets:HashMap<String, Target> = New
			.get(TargetKey::Const)
			.map(ParseTargetMarkers)
			.unwrap_or_default();

		let TargetsChanged = OldTargets != NewTargets
			|| (HasMarker
				&& Old.get(TargetKey::Const) != New.get(TargetKey::Const));

		self.ReplaceTargets(Scope, NewTargets.clone());

		if TargetsChanged {
			self.PublishTarget(Scope);
		}

		let mut Keys:Vec<&String> = Old.keys().chain(New.keys()).collect();

		Keys.sort();

		Keys.dedup();

		for Key in Keys {
			if Key == TargetKey::Const {
				continue;
			}

			let OldValue = Old.get(Key).cloned();

			match New.get(Key) {
				Some(NewValue) => {
					if OldValue.as_ref() != Some(NewValue) {
						self.Publish(Event {
							Scope,

							Key:Some(Key.clone()),

							Target:NewTargets.get(Key).copied(),

							External,

							OldValue,

							NewValue:Some(NewValue.clone()),

							Kind:Kind::Set,
						});
					}
				},

				None => {
					if OldValue.is_some() {
						self.Publish(Event {
							Scope,

							Key:Some(Key.clone()),

							Target:None,

							External,

							OldValue,

							NewValue:None,

							Kind:Kind::Clear,
						});
					}
				},
			}
		}
	}

	/// Records a whole-scope clear.
	///
	/// Target metadata is cleared; one target-change event is published when
	/// metadata existed. One value event with `Key: None` and
	/// `Kind: ClearAll` is published when the scope had entries.
	pub fn RecordClearAll(&self, Scope:Scope, External:bool, HadEntries:bool) {
		if self.ClearTargets(Scope) {
			self.PublishTarget(Scope);
		}

		if HadEntries {
			self.Publish(Event {
				Scope,

				Key:None,

				Target:None,

				External,

				OldValue:None,

				NewValue:None,

				Kind:Kind::ClearAll,
			});
		}
	}
}

/// Parses a VS Code `TARGET_KEY` marker value (JSON string or already-parsed
/// JSON value) into key-to-target metadata. Invalid JSON or markers yield an
/// empty map, matching VS Code's graceful `loadKeyTargets` fallback.
fn ParseTargetMarkers(Marker:&Value) -> HashMap<String, Target> {
	let Parsed:Option<Value> = match Marker {
		Value::String(Raw) => serde_json::from_str::<Value>(Raw).ok(),

		Other => Some(Other.clone()),
	};

	let Some(Value::Object(Object)) = Parsed else {
		return HashMap::new();
	};

	let mut Targets = HashMap::new();

	for (Key, MarkerValue) in Object {
		let Target = MarkerValue
			.as_u64()
			.and_then(|Number| u8::try_from(Number).ok())
			.and_then(Target::FromMarker);

		if let Some(Target) = Target {
			let _ = Targets.insert(Key, Target);
		}
	}

	Targets
}
