//! # LibraryMountain::Environment::Transport::SourceControlManagementProvider::StoreInputBoxVisibility: fn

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

/// Stores an extension-written input-box visibility flag on the provider
/// without emitting `SCMProviderChanged` (the workbench widget is updated by
/// Sky's `sky://scm/command` `setInputBoxVisibility` instead).
pub(crate) fn Fn(
	Environment:&MountainEnvironment,

	ProviderHandle:u32,

	Visible:bool,
) -> bool {
	let Updated = Environment
		.ApplicationState
		.Feature
		.Markers
		.SourceControlManagementProviders
		.update(&u64::from(ProviderHandle), |_, Provider| {
			let input_box = Provider.InputBox.get_or_insert_with(|| {
				InputBox::Struct {
					Enabled:true,
					Placeholder:None,
					Value:String::new(),
					Visible:true,
				}
			});

			input_box.Visible = Visible;

			Provider.clone()
		});

	if Updated.is_none() {
		dev_log!(
			"extensions",
			"warn: [SourceControlManagementProvider] Input box visibility \
			 update for unknown provider handle: {}",
			ProviderHandle
		);
	}

	Updated.is_some()
}
