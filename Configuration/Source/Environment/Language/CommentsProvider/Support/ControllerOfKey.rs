//! # LibraryMountain::Environment::Language::CommentsProvider::Support::ControllerOfKey: reads the controller handle out of a `controllerHandle:threadHandle` registry key

/// Reads the controller handle out of a `controllerHandle:threadHandle`
/// registry key.
pub(crate) fn Fn(Key: &str) -> String {
	Key.split(':').next().unwrap_or("").to_string()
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
