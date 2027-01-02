//! # LibraryMountain::Environment::Language::AuthenticationProvider::IsInternalProvider: whether `ProviderID` is a workbench-internal provider (`__<extension>`), such as the language-model access provider

/// Whether `ProviderID` is a workbench-internal provider (`__<extension>`),
/// such as the language-model access provider. The workbench registers these
/// itself (not through `RegisterAuthenticationProvider`), so Mountain
/// synthesizes the same fake session its `LanguageModelAccessAuthProvider`
/// creates instead of reverse-calling the extension host.
pub(crate) fn Fn(ProviderID: &str) -> bool { ProviderID.starts_with("__") }

use std::sync::Arc;

use Common::{Authentication, Error::Common as Error_Common, IPC::DTO::Target};

use async_trait::async_trait;

use serde_json::{Value, json};

use tauri::Manager;

use super::super::super::MountainEnvironment::{MountainEnvironment, SubscriptionProvider};

use crate::{
	ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::Features::ServiceState::FeaturesServiceState as ServiceState,
	RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime,
	Track::Effect::CreateEffectForRequest::Utilities::Proxy::ProxyCocoon,
};
