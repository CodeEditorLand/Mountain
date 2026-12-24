//! # LibraryMountain::Environment::Core::EnvironmentProvider::Identity::ResolveTerminalProfiles: fn

/// Resolves the default and automation terminal profiles from the
/// `terminal.integrated.*` configuration and platform defaults.
///
/// The platform-suffixed key (`windows`, `osx`, `linux`) is preferred; the
/// unsuffixed key is consulted when it is absent. The legacy
/// `terminal.integrated.shell` wins over `terminal.integrated.defaultProfile`,
/// matching the upstream deprecation order.
pub async fn Fn(
	Environment:&MountainEnvironment,
) -> (Terminal::ResolvedProfile, Terminal::ResolvedProfile) {
	let Platform = Terminal::PlatformKey();

	let Suffix = format!(".{}", Platform);

	let LegacyShell = match ConfigurationText::Fn(
		Environment,
		&format!("terminal.integrated.shell{}", Suffix),
	)
	.await
	{
		Some(Each) => Some(Each),

		None => {
			ConfigurationText::Fn(Environment, "terminal.integrated.shell").await
		},
	};

	let LegacyShellArgs = match ConfigurationTextArray::Fn(
		Environment,
		&format!("terminal.integrated.shellArgs{}", Suffix),
	)
	.await
	{
		Some(Each) => Some(Each),

		None => {
			ConfigurationTextArray::Fn(Environment, "terminal.integrated.shellArgs")
				.await
		},
	};

	let DefaultProfileName = match ConfigurationText::Fn(
		Environment,
		&format!("terminal.integrated.defaultProfile{}", Suffix),
	)
	.await
	{
		Some(Each) => Some(Each),

		None => {
			ConfigurationText::Fn(Environment, "terminal.integrated.defaultProfile")
				.await
		},
	};

	let Profiles = match ConfigurationLookup::Fn(
		Environment,
		&format!("terminal.integrated.profiles{}", Suffix),
	)
	.await
	{
		Some(Each) => Some(Each),

		None => {
			ConfigurationLookup::Fn(Environment, "terminal.integrated.profiles")
				.await
		},
	};

	let Automation = match ConfigurationLookup::Fn(
		Environment,
		&format!("terminal.integrated.automationProfile{}", Suffix),
	)
	.await
	{
		Some(Each) => Some(Each),

		None => {
			ConfigurationLookup::Fn(
				Environment,
				"terminal.integrated.automationProfile",
			)
			.await
		},
	};

	let DefaultProfile = Terminal::ResolveDefaultProfile(
		Platform,
		LegacyShell.as_deref(),
		LegacyShellArgs.as_deref(),
		DefaultProfileName.as_deref(),
		Profiles.as_ref(),
	);

	let AutomationProfile = Terminal::ResolveAutomationProfile(
		Automation.as_ref(),
		&DefaultProfile,
	);

	(DefaultProfile, AutomationProfile)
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
use super::super::super::{MountainEnvironment, SubscriptionProvider};
use crate::Environment::Terminal;
use super::super::ConfigurationLookup;
use super::super::ConfigurationText;
use super::super::ConfigurationTextArray;
