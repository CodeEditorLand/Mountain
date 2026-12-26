//! # LibraryMountain::IPC::ReactorSchema::Canonical: build the canonical schema plane
//!
//! ## Contract
//!
//! - `Build()` MUST register every source in the root precedence order
//!   (`VscodeApi`, `VscodeDts`, `EffectClaim`, then `Rpc` under
//!   `Water_Generated` and `Descriptors` under `ReactorCommands`) into one
//!   id-keyed map and return `Schema::new` over its values, which sorts by id
//!   and keeps one descriptor per id.
//! - `Current()` MUST build once per process and return the shared reference.
//! - `summary()` MUST return `Current().summary()`; `find(id)` MUST look up
//!   `id` in `Current()`.
//!
//! ## Limits
//!
//! - `Build()` allocates a fresh schema on every call; callers that want the
//!   process-wide instance use `Current()`.
//! - Without the optional features the corresponding sources contribute zero
//!   descriptors; `Build` still succeeds.

use std::{collections::BTreeMap, sync::OnceLock};

use Reactor::Schema::{Descriptor, Schema, SchemaSummary};

/// Process-wide canonical schema compiled from embedded facts and generated
/// tables.
pub struct Canonical;

impl Canonical {
	/// Build a fresh canonical schema from every compiled fact source.
	pub fn Build() -> Schema {
		let mut Entries:BTreeMap<String, Descriptor> = BTreeMap::new();

		super::VscodeApi::Collect(&mut Entries);

		super::VscodeDts::Collect(&mut Entries);

		super::EffectClaim::Collect(&mut Entries);

		#[cfg(feature = "Water_Generated")]
		super::Rpc::Collect(&mut Entries);

		#[cfg(feature = "ReactorCommands")]
		super::Descriptors::Collect(&mut Entries);

		Schema::new(Entries.into_values().collect())
	}

	/// The process-wide schema, built once on first access.
	pub fn Current() -> &'static Schema {
		static CURRENT:OnceLock<Schema> = OnceLock::new();

		CURRENT.get_or_init(Self::Build)
	}

	/// Deterministic summary counts over `Current()`.
	pub fn summary() -> SchemaSummary { Self::Current().summary() }

	/// Look up one descriptor of `Current()` by exact id.
	pub fn find(Id:&str) -> Option<&'static Descriptor> {
		Self::Current().find(Id)
	}
}
