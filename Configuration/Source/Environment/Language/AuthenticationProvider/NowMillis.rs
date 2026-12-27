//! # LibraryMountain::Environment::Language::AuthenticationProvider::NowMillis: fn

/// Current wall-clock time in milliseconds since the Unix epoch.
pub(crate) fn Fn() -> u64 { Hosted::Time::Now_Millis::Fn() }

use std::sync::Arc;

use Common::{Authentication, Error::Common as Error_Common, IPC::DTO::Target};

use async_trait::async_trait;

use serde_json::{Value, json};

use tauri::Manager;

use super::super::super::MountainEnvironment::{MountainEnvironment, SubscriptionProvider};

use crate::{
	ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::Features::ServiceState::Struct as ServiceState,
	RunTime::ApplicationRunTime::Struct as ApplicationRunTime,
	Track::Effect::CreateEffectForRequest::Utilities::Proxy::ProxyCocoon,
};
