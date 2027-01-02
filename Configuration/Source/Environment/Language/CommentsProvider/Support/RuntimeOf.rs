//! # LibraryMountain::Environment::Language::CommentsProvider::Support::RuntimeOf: returns the managed `ApplicationRunTime`, or `None` when it is absent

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

use Common::{Comments, Error::Common as Error_Common};

use async_trait::async_trait;

use serde_json::{Value, json};

use tauri::{Emitter, Manager};

use super::super::super::super::MountainEnvironment::{MountainEnvironment, SubscriptionProvider};

use crate::{
	ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::Features::ServiceState::FeaturesServiceState as ServiceState,
	RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime,
};
