//! # LibraryMountain::Track::Effect::CreateEffectForRequest::WindowUI::QuickOpen: quick-open helpers
//!
//! ## Contract
//!
//! - `QuickOpenInstances::Static`: keeps per-instance quick-open state keyed by
//!   the instance id Cocoon allocates.
//! - `QuickPickIndex::Fn(&[Value], &Value) -> Option<usize>`: finds the index of
//!   a selected quick-pick item in `Items` by label.
//!
//! ## Limits
//!
//! - This router holds no logic; the leaves own the quick-open state and the
//!   selection matcher.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Per-instance quick-open state.
#[path = "QuickOpen/QuickOpenInstances.rs"]
pub mod QuickOpenInstances;

/// Quick-pick selection index matcher.
#[path = "QuickOpen/QuickPickIndex.rs"]
pub mod QuickPickIndex;
