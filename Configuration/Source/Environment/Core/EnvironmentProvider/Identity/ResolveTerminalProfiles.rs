//! # LibraryMountain::Environment::Core::EnvironmentProvider::Identity::ResolveTerminalProfiles: resolves the default and automation terminal profiles from the `terminal.integrated.*` configuration and platform defaults

/// Resolves the default and automation terminal profiles from the
/// `terminal.integrated.*` configuration and platform defaults.
///
/// The platform-suffixed key (`windows`, `osx`, `linux`) is preferred; the
/// unsuffixed key is consulted when it is absent. The legacy
/// `terminal.integrated.shell` wins over `terminal.integrated.defaultProfile`,
/// matching the upstream deprecation order.
pub async fn Fn(
	Environment: &MountainEnvironment,
) -> (Terminal::ResolvedProfile, Terminal::ResolvedProfile) {
	let Platform = Terminal::PlatformKey();

	let Suffix = format!(".{}", Platform);

	let LegacyShell = match ConfigurationText::Fn(
		Environment,
		&format!(
			"{}{}",
			Common::Generated::TerminalRegistry::Setting_Shell,
			Suffix
		),
	)
	.await
	{
		Some(Each) => Some(Each),

		None => {
			ConfigurationText::Fn(
				Environment,
				Common::Generated::TerminalRegistry::Setting_Shell,
			)
			.await
		},
	};

	let LegacyShellArgs = match ConfigurationTextArray::Fn(
		Environment,
		&format!(
			"{}{}",
			Common::Generated::TerminalRegistry::Setting_ShellArguments,
			Suffix
		),
	)
	.await
	{
		Some(Each) => Some(Each),

		None => {
			ConfigurationTextArray::Fn(
				Environment,
				Common::Generated::TerminalRegistry::Setting_ShellArguments,
			)
			.await
		},
	};

	let DefaultProfileName = match ConfigurationText::Fn(
		Environment,
		&format!(
			"{}{}",
			Common::Generated::TerminalRegistry::Setting_DefaultProfile,
			Suffix
		),
	)
	.await
	{
		Some(Each) => Some(Each),

		None => {
			ConfigurationText::Fn(
				Environment,
				Common::Generated::TerminalRegistry::Setting_DefaultProfile,
			)
			.await
		},
	};

	let Profiles = match ConfigurationLookup::Fn(
		Environment,
		&format!(
			"{}{}",
			Common::Generated::TerminalRegistry::Setting_Profiles,
			Suffix
		),
	)
	.await
	{
		Some(Each) => Some(Each),

		None => {
			ConfigurationLookup::Fn(
				Environment,
				Common::Generated::TerminalRegistry::Setting_Profiles,
			)
			.await
		},
	};

	let Automation =
		match ConfigurationLookup::Fn(
			Environment,
			&format!(
				"{}{}",
				Common::Generated::TerminalRegistry::Setting_AutomationProfile,
				Suffix
			),
		)
		.await
		{
			Some(Each) => Some(Each),

			None => ConfigurationLookup::Fn(
				Environment,
				Common::Generated::TerminalRegistry::Setting_AutomationProfile,
			)
			.await,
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

use super::super::{
	super::{MountainEnvironment, SubscriptionProvider},
	ConfigurationLookup,
	ConfigurationText,
	ConfigurationTextArray,
};
use crate::Environment::Terminal;
