//! # CreateEffectForRequest::Configuration: the configuration methods
//!
//! ## What this is
//!
//! Answers for `config.get`, `config.update`, `Configuration.Inspect` and
//! `Configuration.Update` - both the lowercase extension-facing spellings and
//! the PascalCase RPC ones, building the effect that carries out each one.
//! `Matches` decides whether a method belongs here; `CreateEffect` returns
//! `None` when it does not and the built effect when it does.
//!
//! ## What it refuses
//!
//! - A method outside that list: `Matches` compares against literal names, so
//!   no neighbouring RPC method is silently absorbed by this module.

/// matches.
pub fn Matches(MethodName:&str) -> bool {
	match MethodName {
		"config.get"
		| "config.update"
		| "Configuration.Inspect"
		| "Configuration.Update" => true,

		_ => false,
	}
}

use std::sync::Arc;

use CommonLibrary::{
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
			str_obj_or_pos,
			string_at,
			u64_at,
			val_at,
		},
		MappedEffectType::MappedEffect,
	},
	dev_log,
};

async fn UpdateConfigurationValueAndNotify(
	run_time:Arc<ApplicationRunTime>,

	key:String,

	value:Value,

	target:Target::Enum,

	log_prefix:&str,
) -> Result<Value, String> {
	use tauri::Emitter;

	let provider:Arc<dyn Configuration::Provider::Trait> =
		run_time.Environment.Require();

	let KeyForEvents = key.clone();

	let result = provider
		.UpdateConfigurationValue(key, value, target, Default::default(), None)
		.await;

	if result.is_ok() {
		let Payload = json!({
			"keys": [KeyForEvents.clone()],
			"affected": [KeyForEvents.clone()],
		});

		let AppHandle = run_time.Environment.ApplicationHandle.clone();

		match AppHandle.emit("sky://configuration/changed", Payload.clone()) {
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

		let IPCProvider:Arc<dyn IPC::Provider::Trait> =
			run_time.Environment.Require();

		match IPCProvider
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

	result.map(|_| json!(null)).map_err(|e| e.to_string())
}

/// Creates effect.
pub fn CreateEffect<R:Runtime>(
	MethodName:&str,

	Parameters:Value,
) -> Option<Result<MappedEffect, String>> {
	match MethodName {
		"config.get" => {
			crate::effect!(run_time, {
				let provider:Arc<dyn Configuration::Inspector::Trait> =
					run_time.Environment.Require();

				let Key = str_obj_or_pos(&Parameters, "key", 0).to_string();

				let result = provider
					.InspectConfigurationValue(Key, Default::default())
					.await;

				result
					.map(|Inspection| {
						serde_json::to_value(Inspection).unwrap_or(Value::Null)
					})
					.map_err(|e| e.to_string())
			})
		},

		"config.update" => {
			crate::effect!(run_time, {
				let (Key, Value_, Target) = match Parameters.as_object() {
					Some(Object) => {
						let K = Object
							.get("key")
							.and_then(Value::as_str)
							.unwrap_or("")
							.to_string();

						let V =
							Object.get("value").cloned().unwrap_or_default();

						let T = match Object
							.get("target")
							.and_then(Value::as_u64)
						{
							Some(0) => Target::Enum::User,
							Some(1) => Target::Enum::Workspace,
							_ => Target::Enum::User,
						};

						(K, V, T)
					},

					None => {
						let K = string_at(&Parameters, 0);

						let V = val_at(&Parameters, 1);

						let T = match u64_at(&Parameters, 2) {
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
			crate::effect!(run_time, {
				let provider:Arc<dyn Configuration::Inspector::Trait> =
					run_time.Environment.Require();

				let section = string_at(&Parameters, 0);

				let result = provider
					.InspectConfigurationValue(section, Default::default())
					.await;

				result
					.map(|Inspection| {
						serde_json::to_value(Inspection).unwrap_or(Value::Null)
					})
					.map_err(|e| e.to_string())
			})
		},

		"Configuration.Update" => {
			crate::effect!(run_time, {
				let key = string_at(&Parameters, 0);

				let value = val_at(&Parameters, 1);

				let target = match u64_at(&Parameters, 2) {
					0 => Target::Enum::User,
					1 => Target::Enum::Workspace,
					_ => Target::Enum::User,
				};

				UpdateConfigurationValueAndNotify(
					run_time,
					key,
					value,
					target,
					"Configuration.Update",
				)
				.await
			})
		},

		_ => None,
	}
}
