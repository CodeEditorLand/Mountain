//! # CreateEffectForRequest::Configuration: the configuration methods
//!
//! ## Contract
//!
//! - `Matches(&str) -> bool`: true for `config.get`, `config.update`,
//!   `Configuration.Inspect`, `Configuration.Update` and the MainThread
//!   configuration methods `updateConfigurationOption` and
//!   `removeConfigurationOption`.
//! - `CreateEffect<R:Runtime>(&str, Value) -> Option<Result<MappedEffect,
//!   String>>`: builds the effect for each of those methods.
//! - A successful update MUST emit `sky://configuration/changed` and notify
//!   Cocoon on `configuration.change`; notification failures are logged and not
//!   returned.
//! - A target number other than `1` MUST default to `Target::Enum::User`
//!   (mechanism: `match`).
//! - Refuses a method outside the list with `Matches == false` and
//!   `CreateEffect == None` (mechanism: `match`).
//!
//! ## Limits
//!
//! - Does not roll back or report notification failures; only the provider
//!   update error is returned.

/// Returns `true` when `MethodName` is `config.get`, `config.update`,
/// `Configuration.Inspect` or `Configuration.Update`.
pub fn Matches(MethodName:&str) -> bool {

	crate::EffectClaims::Claims("Configuration").contains(&MethodName)
}

use std::sync::Arc;

use Common::{
	Configuration,
	Configuration::{DTO::Target, Inspector::Trait as _, Provider::Trait as _},
	Environment::Requires::Trait as _,
	IPC,
	IPC::Provider::Trait as _,
};

use serde_json::{Value, json};

use tauri::Runtime;

use crate::{
	RunTime::ApplicationRunTime::ApplicationRunTime,
	Track::Effect::{
		CreateEffectForRequest::Utilities::Params::{
			StrObjOrPos,
			StringAt,
			U64At,
			ValAt,
		},
		MappedEffectType::MappedEffect,
	},
	dev_log,
};

/// Updates a configuration value through the provider and, on success, emits
/// `sky://configuration/changed` and notifies Cocoon.
///
/// # Errors
///
/// Returns `Err(String)` when the provider update fails; emit and
/// notification failures are logged and do not change the result.
async fn UpdateConfigurationValueAndNotify(
	run_time:Arc<ApplicationRunTime>,

	key:String,

	value:Value,

	Target:Target::Enum,

	log_prefix:&str,
) -> Result<Value, String> {

	use tauri::Emitter;

	let provider:Arc<dyn Configuration::Provider::Trait> =
		run_time.Environment.Require();

	let KeyForEvents = key.clone();

	let result = provider
		.UpdateConfigurationValue(key, value, Target, Default::default(), None)
		.await;

	if result.is_ok() {
		let Payload = json!({
			"affected": [KeyForEvents.clone()],
			"keys": [KeyForEvents.clone()],
		});

		match run_time
			.Environment
			.ApplicationHandle
			.clone()
			.emit("sky://configuration/changed", Payload.clone())

		{
			Err(Error) => {
				dev_log!(
					"config",

					"warn: [{}] sky://configuration/changed emit failed: {}",

					log_prefix,

					Error
				);
			},

			Ok(_) => {},
		}

		match {
			let Eliminated:Arc<dyn IPC::Provider::Trait> =
				run_time.Environment.Require();

			Eliminated
		}
		.SendNotificationToSideCar(
			"cocoon-main".to_string(),

			"configuration.change".to_string(),

			Payload,
		)
		.await
		{
			Err(Error) => {
				dev_log!(
					"config",

					"warn: [{}] Cocoon configuration.change notification \
					 failed: {}",
					log_prefix,

					Error
				);
			},

			Ok(_) => {},
		}
	}

	M!(result.map(|_| json!(null)) |> Text)
}

/// Builds the configuration effect for `MethodName`, or returns `None` for a
/// method this module does not handle.
///
/// # Errors
///
/// The effect resolves to `Err(String)` when inspection or update fails; emit
/// and notification failures are logged and ignored.
pub fn CreateEffect<R:Runtime>(
	MethodName:&str,

	Parameters:Value,
) -> Option<Result<MappedEffect, String>> {

	match MethodName {
		"config.get" => {
			effect!(run_time, {
				let provider:Arc<dyn Configuration::Inspector::Trait> =
					run_time.Environment.Require();

				let Key = StrObjOrPos(&Parameters, "key", 0).to_string();

				let result = provider
					.InspectConfigurationValue(Key, Default::default())
					.await;

				M!(result
					.map(|Inspection| {
						serde_json::to_value(Inspection).unwrap_or(Value::Null)
					})
					|> Text)
			})
		},

		"config.update" => {
			effect!(run_time, {
				let (Key, Value_, Target) = match Parameters.as_object() {
					Some(Object) => {
						let K = M!(Object |> Key("key") |> Texted |> Or("") |> Genic);

						let V = M!(Object |> Key("value") |> Clone |> Null);

						let T = match M!(Object |> Key("target") |> Numbered) {
							Some(0) => Target::Enum::User,
							Some(1) => Target::Enum::Workspace,
							_ => Target::Enum::User,
						};

						(K, V, T)
					},

					None => {
						let K = StringAt(&Parameters, 0);

						let V = ValAt(&Parameters, 1);

						let T = match U64At(&Parameters, 2) {
							0 => Target::Enum::User,
							1 => Target::Enum::Workspace,
							_ => Target::Enum::User,
						};

						(K, V, T)
					},
				};

				UpdateConfigurationValueAndNotify(
					run_time,

					Key,

					Value_,

					Target,

					"config.update",
				)
				.await
			})
		},

		"Configuration.Inspect" => {
			effect!(run_time, {
				let provider:Arc<dyn Configuration::Inspector::Trait> =
					run_time.Environment.Require();

				let section = StringAt(&Parameters, 0);

				let result = provider
					.InspectConfigurationValue(section, Default::default())
					.await;

				M!(result
					.map(|Inspection| {
						serde_json::to_value(Inspection).unwrap_or(Value::Null)
					})
					|> Text)
			})
		},

		"Configuration.Update" => {
			effect!(run_time, {
				let key = StringAt(&Parameters, 0);

				let value = ValAt(&Parameters, 1);

				let Target = match U64At(&Parameters, 2) {
					0 => Target::Enum::User,
					1 => Target::Enum::Workspace,
					_ => Target::Enum::User,
				};

				UpdateConfigurationValueAndNotify(
					run_time,

					key,

					value,

					Target,

					"Configuration.Update",
				)
				.await
			})
		},

		// MainThreadConfigurationShape.$updateConfigurationOption: positional
		// `[target, key, value, overrides, scopeToLanguage]`. The public
		// ConfigurationTarget numbering is 1=Global, 2=Workspace,
		// 3=WorkspaceFolder (see Common Configuration DTO Target::Mapping).
		"updateConfigurationOption" | "$updateConfigurationOption" => {
			effect!(run_time, {
				let Target = match Parameters.get(0).and_then(Value::as_u64) {
					Some(2) => Target::Enum::Workspace,
					Some(3) => Target::Enum::WorkspaceFolder,
					_ => Target::Enum::User,
				};

				let key = StringAt(&Parameters, 1);

				let value = ValAt(&Parameters, 2);

				UpdateConfigurationValueAndNotify(
					run_time,

					key,

					value,

					Target,

					"updateConfigurationOption",
				)
				.await
			})
		},

		// MainThreadConfigurationShape.$removeConfigurationOption: a null
		// value removes the key in the provider.
		"removeConfigurationOption" | "$removeConfigurationOption" => {
			effect!(run_time, {
				let Target = match Parameters.get(0).and_then(Value::as_u64) {
					Some(2) => Target::Enum::Workspace,
					Some(3) => Target::Enum::WorkspaceFolder,
					_ => Target::Enum::User,
				};

				let key = StringAt(&Parameters, 1);

				UpdateConfigurationValueAndNotify(
					run_time,

					key,

					Value::Null,

					Target,

					"removeConfigurationOption",
				)
				.await
			})
		},

		_ => None,
	}
}
