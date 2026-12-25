//! # LibraryMountain::Environment::Transport::SourceControlManagementProvider::StoreInputBoxValue: fn

#[cfg(not(feature = "ReactorDiagnostics"))]
/// Stores an extension-written input-box value on the provider without
/// emitting `SCMProviderChanged` (the input-box widget is updated by Sky's
/// `sky://scm/command` `setInputBoxValue` instead).
pub(crate) fn Fn(
	Environment:&MountainEnvironment,

	ProviderHandle:u32,

	Value:String,
) -> bool {
	UpdateInputBoxValue::Fn(Environment, ProviderHandle, Value).is_some()
}

/// Stores an extension-written input-box value on the provider without
/// emitting `SCMProviderChanged` (the input-box widget is updated by Sky's
/// `sky://scm/command` `setInputBoxValue` instead).
#[cfg(feature = "ReactorDiagnostics")]
pub(crate) async fn Fn(
	Environment:&MountainEnvironment,

	ProviderHandle:u32,

	Value:String,
) -> bool {
	UpdateInputBoxValue::Fn(Environment, ProviderHandle, Value).await.is_some()
}

use std::sync::{Arc, atomic::Ordering as AtomicOrdering};

use Common::{
	Environment::Requires::Trait as _,
	Error::Common as Error_Common,
	IPC,
	IPC::{Provider::Trait as _, SkyEvent},
	SourceControlManagement,
	SourceControlManagement::{
		DTO::{
			Create,
			Group,
			GroupUpdate,
			InputBox,
			Provider,
			QuickDiff,
			Resource,
			Update,
		},
		Provider::Trait as _,
	},
};
use async_trait::async_trait;
use serde_json::{Value, json};
use tauri::Emitter;

use super::{
	super::super::{MountainEnvironment::MountainEnvironment, Utility},
	UpdateInputBoxValue,
};
use crate::dev_log;
