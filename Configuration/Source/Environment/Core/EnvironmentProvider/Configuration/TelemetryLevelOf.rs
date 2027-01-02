//! # LibraryMountain::Environment::Core::EnvironmentProvider::Configuration::TelemetryLevelOf: projects the configured telemetry setting into the vanilla `TelemetryLevel` enum (0 none, 1 crash, 2 error, 3 usage/all)

/// Projects the configured telemetry setting into the vanilla
/// `TelemetryLevel` enum (0 none, 1 crash, 2 error, 3 usage/all).
pub fn Fn(Environment: &MountainEnvironment) -> u64 {
	if let Some(Level) =
		ConfigurationLookupSync::Fn(Environment, "telemetry.telemetryLevel")
			.and_then(|Each| Each.as_str().map(str::to_lowercase))
	{
		return match Level.as_str() {
			"crash" => 1,

			"error" => 2,

			"all" | "usage" => 3,

			_ => 0,
		};
	}

	if let Some(Enabled) =
		ConfigurationLookupSync::Fn(Environment, "telemetry.enableTelemetry")
			.and_then(|Each| Each.as_bool())
	{
		return if Enabled { 3 } else { 0 };
	}

	0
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
use super::super::Lookup::ConfigurationLookupSync;
