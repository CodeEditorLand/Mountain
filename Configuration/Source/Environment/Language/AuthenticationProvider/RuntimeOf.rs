//! # LibraryMountain::Environment::Language::AuthenticationProvider::RuntimeOf: returns the managed `ApplicationRunTime`, or `None` when it is absent

/// Returns the managed `ApplicationRunTime`, or `None` when it is absent.
pub(crate) fn Fn(
	Environment: &MountainEnvironment,
) -> Option<Arc<ApplicationRunTime>> {
	Environment
		.ApplicationHandle
		.try_state::<Arc<ApplicationRunTime>>()
		.map(|State| State.inner().clone())
}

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
