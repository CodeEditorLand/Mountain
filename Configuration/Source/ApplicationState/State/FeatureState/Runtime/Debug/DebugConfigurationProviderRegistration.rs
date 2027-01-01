//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::Debug::DebugConfigurationProviderRegistration: debug configuration provider registration row
//!
//! ## Contract
//!
//! - `Struct = Container<DebugConfigurationProviderRegistrationKind>`
//!   (`Row<...>`): one canonical registration row whose `Body`
//!   (`ProviderRegistrationFields`) carries the provider `ProviderHandle`, the
//!   hosting `SideCarIdentifier` and the `HasProvideMethod`,
//!   `HasResolveMethod`/`HasResolve2Method` capability flags.
//! - `New(ProviderHandle, SideCarIdentifier)` builds one row with canonical
//!   identity `DebugConfigurationProvider:<ProviderHandle>` and false
//!   capability flags; capability updates mutate `Row.Body.Has*`.

/// Typed body of one debug configuration provider registration row.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProviderRegistrationFields {
	/// The provider handle.
	pub ProviderHandle: u32,

	/// The sidecar identifier hosting this provider.
	pub SideCarIdentifier: String,

	/// Whether the provider implements `provideDebugConfigurations`.
	pub HasProvideMethod: bool,

	/// Whether the provider implements `resolveDebugConfiguration`.
	pub HasResolveMethod: bool,

	/// Whether the provider implements
	/// `resolveDebugConfigurationWithSubstitutedVariables`.
	pub HasResolve2Method: bool,
}

/// Canonical Container subject kind for one debug configuration provider
/// registration row.
Common::Define_Notice_Kind!(
	DebugConfigurationProviderRegistrationKind,
	"DebugConfigurationProviderRegistration",
	ProviderRegistrationFields
);

/// Debug configuration provider registration: canonical
/// `Container<DebugConfigurationProviderRegistrationKind>` row.
pub type DebugDebugConfigurationProviderRegistration =
	Common::Notice::Row<DebugConfigurationProviderRegistrationKind>;

/// Builds one debug configuration provider registration row with false
/// capability flags.
pub fn New(
	ProviderHandle: u32,

	SideCarIdentifier: String,
) -> DebugDebugConfigurationProviderRegistration {
	DebugDebugConfigurationProviderRegistration::From_Body(
		format!("DebugConfigurationProvider:{ProviderHandle}"),
		ProviderRegistrationFields {
			ProviderHandle,
			SideCarIdentifier,
			HasProvideMethod: false,
			HasResolveMethod: false,
			HasResolve2Method: false,
		},
	)
}

use std::sync::{
	Arc,
	atomic::{AtomicU64, Ordering},
};

use parking_lot::Mutex;

use crate::dev_log;
