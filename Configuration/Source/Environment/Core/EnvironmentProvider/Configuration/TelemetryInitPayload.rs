//! # LibraryMountain::Environment::Core::EnvironmentProvider::Configuration::TelemetryInitPayload: builds the `ExtHostTelemetry$initializeTelemetryLevel` payload

/// Builds the `ExtHostTelemetry$initializeTelemetryLevel` payload.
pub fn Fn(Environment: &MountainEnvironment) -> Value {
	serde_json::json!({
		"level": TelemetryLevelOf::Fn(Environment),
		"productConfig": { "error": true, "usage": true },
		"supportsTelemetry": true,
	})
}

use std::{
	collections::hash_map::DefaultHasher,
	hash::{Hash, Hasher},
	sync::OnceLock,
};

use Common::{
	Environment::Values::DTO::{
		LogLevel::DTOLogLevel as LogLevel,
		UIKind::DTOUIKind as UIKind,
	},
	Error::Common as Error_Common,
};
use async_trait::async_trait;
use serde_json::Value;
use tauri::Manager;
use url::Url;

use crate::Environment::{
	MountainEnvironment::{MountainEnvironment, SubscriptionProvider},
	Terminal,
};
use super::TelemetryLevelOf;
