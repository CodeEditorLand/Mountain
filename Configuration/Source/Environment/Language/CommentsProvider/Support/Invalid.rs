//! # LibraryMountain::Environment::Language::CommentsProvider::Support::Invalid: fn

/// Builds an `InvalidArgument` error.
pub(crate) fn Fn(ArgumentName:&str, Reason:String) -> Error_Common::Enum {

	Error_Common::Enum::InvalidArgument {
		ArgumentName:ArgumentName.to_string(),

		Reason,
	}
}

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
