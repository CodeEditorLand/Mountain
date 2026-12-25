//! # LibraryMountain::Environment::Transport::SourceControlManagementProvider::StoreInputBoxPlaceholder: fn

#[cfg(not(feature = "ReactorDiagnostics"))]
/// Stores an extension-written input-box placeholder on the provider without
/// emitting `SCMProviderChanged`.
pub(crate) fn Fn(
	Environment:&MountainEnvironment,

	ProviderHandle:u32,

	Placeholder:String,
) -> bool {
	let Updated = Environment
		.ApplicationState
		.Feature
		.Markers
		.SourceControlManagementProviders
		.update(&u64::from(ProviderHandle), |_, Provider| {
			Provider
				.InputBox
				.get_or_insert_with(|| {
					InputBox::Struct {
						Enabled:true,
						Placeholder:None,
						Value:String::new(),
						Visible:true,
					}
				})
				.Placeholder = Some(Placeholder);

			Provider.clone()
		});

	if Updated.is_none() {
		dev_log!(
			"extensions",
			"warn: [SourceControlManagementProvider] Input box placeholder \
			 update for unknown provider handle: {}",
			ProviderHandle
		);
	}

	Updated.is_some()
}

/// Stores an extension-written input-box placeholder on the provider without
/// emitting `SCMProviderChanged`.
#[cfg(feature = "ReactorDiagnostics")]
pub(crate) async fn Fn(
	Environment:&MountainEnvironment,

	ProviderHandle:u32,

	Placeholder:String,
) -> bool {
	let Updated = Environment
		.ApplicationState
		.Feature
		.Markers
		.Handle
		.UpdateProvider(u64::from(ProviderHandle), |Provider| {
			Provider
				.InputBox
				.get_or_insert_with(|| {
					InputBox::Struct {
						Enabled:true,
						Placeholder:None,
						Value:String::new(),
						Visible:true,
					}
				})
				.Placeholder = Some(Placeholder);
		})
		.await;

	if Updated.is_none() {
		dev_log!(
			"extensions",
			"warn: [SourceControlManagementProvider] Input box placeholder \
			 update for unknown provider handle: {}",
			ProviderHandle
		);
	}

	Updated.is_some()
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

use super::super::super::{MountainEnvironment::MountainEnvironment, Utility};
use crate::dev_log;
