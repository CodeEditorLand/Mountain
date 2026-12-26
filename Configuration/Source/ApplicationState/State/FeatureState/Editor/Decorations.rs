//! # LibraryMountain::ApplicationState::State::FeatureState::Editor::Decorations: the decoration data per document
//!
//! ## Contract
//!
//! - `DecorationsState`: stores one JSON decoration value per document URI and
//!   tracks registered decoration type keys.
//! - `GetDecoration(<URI>) -> Option<Value>`: returns the stored value or
//!   `None` when the URI has no decoration.
//! - `SetDecoration`/`ClearDecoration`/`GetAll`: store, remove or snapshot the
//!   per-URI decorations.
//! - `RegisterTypeKey(<Key>) -> bool`: returns `true` only when the key was not
//!   already known.
//!
//! ## Storage modes
//!
//! - Default (`not(feature = "ReactorDecorations")`): decoration entries are an
//!   `Arc<BBTreeMap<String, Value>>` mutated in place through `BBTreeMap`'s
//!   interior mutability and known type keys are an
//!   `Arc<parking_lot::Mutex<HashSet<String>>>`; every writer is synchronous.
//! - `ReactorDecorations`: decoration entries are owned by their own typed
//!   entries reactor (`DecorationsState::Reactor::EntryReactor::EntryReactor`)
//!   and known type keys by their own typed type-key reactor
//!   (`DecorationsState::Reactor::TypeKeyReactor::TypeKeyReactor`), each
//!   reached through a cheaply cloneable handle. There is no shared mutable map
//!   or set in this path. Reads borrow the latest immutable snapshot from
//!   `Reactor::Latest` with no lock; writes are typed commands sent to the
//!   owning actor, which mutates its owned state, publishes a new immutable
//!   snapshot and then replies.
//! - `Default` never spawns a task: reactor-mode handles start with empty
//!   snapshots and lazily start their actors on the first async write, so
//!   `DecorationsState::default()` is valid outside a Tokio runtime.
//!
//! ## Reactor-mode signature changes
//!
//! - Under `ReactorDecorations` the writers `SetDecoration`, `ClearDecoration`
//!   and `RegisterTypeKey` are `async fn`: each awaits its owning actor's reply
//!   after the new snapshot is published. Their default-mode signatures and
//!   bodies are unchanged.
//! - All readers (`GetDecoration`, `GetAll`, `IsTypeKeyKnown`) keep their
//!   signatures in both modes and read the latest snapshot.
//!
//! ## Limits
//!
//! - Does not validate the decoration JSON shape.
//! - Does not remove a known type key.
//! - Reactor mode starts at most one actor task per aggregate, on the first
//!   async write; an aggregate that is only read never starts a task. Snapshots
//!   are whole-map / whole-set immutable values, so each write publishes a
//!   fresh snapshot rather than mutating readers' snapshot.

pub mod DecorationData;

pub mod DecorationsState;

use std::{collections::HashMap, sync::Arc};

use bbtree::BBTreeMap;

use parking_lot::Mutex;

use serde_json::Value;

use crate::dev_log;
