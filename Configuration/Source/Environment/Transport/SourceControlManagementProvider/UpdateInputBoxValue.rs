//! # LibraryMountain::Environment::Transport::SourceControlManagementProvider::UpdateInputBoxValue: fn

#[cfg(not(feature = "ReactorDiagnostics"))]
/// Stores a provider's input-box value without emitting a provider-change
/// event.
///
/// Returns `None` when the provider is unknown, or `Some(previous)` with the
/// value that was stored before the update (itself `None` when the provider
/// had no input box yet).
pub(crate) fn Fn(
	Environment:&MountainEnvironment,

	ProviderHandle:u32,

	Value:String,
) -> Option<Option<String>> {
	if !Environment
		.ApplicationState
		.Feature
		.Markers
		.SourceControlManagementProviders
		.read(&u64::from(ProviderHandle), |_, Provider| Provider.Handle)
		.is_some()
	{
		dev_log!(
			"extensions",
			"warn: [SourceControlManagementProvider] Input box value change for \
			 unknown provider handle: {}",
			ProviderHandle
		);

		return None;
	}

	let Previous = Environment
		.ApplicationState
		.Feature
		.Markers
		.SourceControlManagementProviders
		.read(&u64::from(ProviderHandle), |_, Provider| {
			Provider.InputBox.as_ref().map(|InputBox| InputBox.Value.clone())
		})
		.flatten();

	let _ = Environment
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
				.Value = Value;
		});

	Some(Previous)
}

/// Stores a provider's input-box value without emitting a provider-change
/// event.
///
/// # Reactor mode
///
/// Under `ReactorDiagnostics` this is an `async fn`: the provider is read
/// from the latest markers snapshot and updated through a typed command.
/// Returns `None` when the provider is unknown, or `Some(previous)` with the
/// value that was stored before the update (itself `None` when the provider
/// had no input box yet).
#[cfg(feature = "ReactorDiagnostics")]
pub(crate) async fn Fn(
	Environment:&MountainEnvironment,

	ProviderHandle:u32,

	Value:String,
) -> Option<Option<String>> {
	let Markers = &Environment.ApplicationState.Feature.Markers.Handle;

	if Markers
		.ReadProvider(u64::from(ProviderHandle), |Provider| Provider.Handle)
		.is_none()
	{
		dev_log!(
			"extensions",
			"warn: [SourceControlManagementProvider] Input box value change for \
			 unknown provider handle: {}",
			ProviderHandle
		);

		return None;
	}

	let Previous = Markers
		.ReadProvider(u64::from(ProviderHandle), |Provider| {
			Provider.InputBox.as_ref().map(|InputBox| InputBox.Value.clone())
		})
		.flatten();

	let _ = Markers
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
				.Value = Value;
		})
		.await;

	Some(Previous)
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
