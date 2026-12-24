//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::Debug::DebugConfigurationProviderRegistration: DebugConfigurationProviderRegistration

use std::collections::HashMap;
use std::sync::Arc;
use std::sync::atomic::AtomicU64;
use std::sync::atomic::Ordering;
use bbtree::BBTreeMap;
use parking_lot::Mutex;
use crate::dev_log;

/// Debug configuration provider registration info
#[derive(Clone, Debug)]
pub struct Struct {
	/// The provider handle
	pub ProviderHandle:u32,

	/// The sidecar identifier hosting this provider
	pub SideCarIdentifier:String,

	/// Whether the provider implements `provideDebugConfigurations`.
	pub HasProvideMethod:bool,

	/// Whether the provider implements `resolveDebugConfiguration`.
	pub HasResolveMethod:bool,

	/// Whether the provider implements
	/// `resolveDebugConfigurationWithSubstitutedVariables`.
	pub HasResolve2Method:bool,
}
