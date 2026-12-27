//! # LibraryMountain::Environment::Language::CommentsProvider::Support::NowMillis: fn

/// Current wall-clock time in milliseconds since the Unix epoch.
pub(crate) fn Fn() -> u64 { Hosted::Time::Now_Millis::Fn() }

use std::sync::Arc;

use Common::{Comments, Error::Common as Error_Common};

use async_trait::async_trait;

use serde_json::{Value, json};

use tauri::{Emitter, Manager};

use super::super::super::super::MountainEnvironment::{MountainEnvironment, SubscriptionProvider};

use crate::{
	ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::Features::ServiceState::Struct as ServiceState,
	RunTime::ApplicationRunTime::Struct as ApplicationRunTime,
};
