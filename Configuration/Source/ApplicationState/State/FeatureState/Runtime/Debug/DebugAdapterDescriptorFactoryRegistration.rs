//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::Debug::DebugAdapterDescriptorFactoryRegistration: debug adapter descriptor factory registration row
//!
//! ## Contract
//!
//! - `Struct = Container<DebugAdapterDescriptorFactoryRegistrationKind>`
//!   (`Row<...>`): one canonical registration row whose `Body`
//!   (`FactoryRegistrationFields`) carries the factory `FactoryHandle` and the
//!   hosting `SideCarIdentifier`.
//! - `New(FactoryHandle, SideCarIdentifier)` builds one row with canonical
//!   identity `DebugAdapterDescriptorFactory:<FactoryHandle>`.

/// Typed body of one debug adapter descriptor factory registration row.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FactoryRegistrationFields {
	/// The factory handle.
	pub FactoryHandle: u32,

	/// The sidecar identifier hosting this factory.
	pub SideCarIdentifier: String,
}

/// Canonical Container subject kind for one debug adapter descriptor factory
/// registration row.
Common::Define_Notice_Kind!(
	DebugAdapterDescriptorFactoryRegistrationKind,
	"DebugAdapterDescriptorFactoryRegistration",
	FactoryRegistrationFields
);

/// Debug adapter descriptor factory registration: canonical
/// `Container<DebugAdapterDescriptorFactoryRegistrationKind>` row.
pub type DebugDebugAdapterDescriptorFactoryRegistration =
	Common::Notice::Row<DebugAdapterDescriptorFactoryRegistrationKind>;

/// Builds one debug adapter descriptor factory registration row.
pub fn New(
	FactoryHandle: u32,

	SideCarIdentifier: String,
) -> DebugDebugAdapterDescriptorFactoryRegistration {
	DebugDebugAdapterDescriptorFactoryRegistration::From_Body(
		format!("DebugAdapterDescriptorFactory:{FactoryHandle}"),
		FactoryRegistrationFields { FactoryHandle, SideCarIdentifier },
	)
}

use std::sync::{
	Arc,
	atomic::{AtomicU64, Ordering},
};

use parking_lot::Mutex;

use crate::dev_log;
