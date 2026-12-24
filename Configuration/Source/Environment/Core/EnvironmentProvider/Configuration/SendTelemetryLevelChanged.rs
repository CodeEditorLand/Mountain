//! # LibraryMountain::Environment::Core::EnvironmentProvider::Configuration::SendTelemetryLevelChanged: fn

/// Sends `ExtHostTelemetry$onDidChangeTelemetryLevel` after the telemetry
/// setting changed. Send failures are logged and swallowed.
pub async fn Fn(Environment:&MountainEnvironment) {
	let Payload = TelemetryLevelPayload::Fn(Environment);

	if let Err(Error) = crate::Vine::Client::Dispatch::SendNotification::Fn(
		"cocoon-main".to_string(),
		"ExtHostTelemetry$onDidChangeTelemetryLevel".to_string(),
		Payload,
	)
	.await
	{
		crate::dev_log!(
			"config",
			"warn: [EnvironmentProvider] telemetry level notify failed: {:?}",
			Error
		);
	}
}

use std::{
	collections::hash_map::DefaultHasher,
	hash::{Hash, Hasher},
	sync::OnceLock,
};
use Common::{
	Environment::Values::DTO::LogLevel::Enum as LogLevel,
	Environment::Values::DTO::UiKind::Enum as UiKind,
	Error::Common as Error_Common,
};
use async_trait::async_trait;
use serde_json::Value;
use tauri::Manager;
use url::Url;
use crate::Environment::MountainEnvironment::{MountainEnvironment, SubscriptionProvider};
use crate::Environment::Terminal;
use super::TelemetryLevelPayload;
