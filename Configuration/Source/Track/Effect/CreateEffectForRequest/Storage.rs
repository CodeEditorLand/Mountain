//! # CreateEffectForRequest::Storage: the extension-storage methods
//!
//! ## What this is
//!
//! Answers for `Storage.Get`, `Storage.Set` and `Storage.GetItems`, building
//! the effect that carries out each one. `Matches` decides whether a method
//! belongs here; `CreateEffect` returns `None` when it does not and the built
//! effect when it does.
//!
//! ## What it refuses
//!
//! - A method outside that list: `Matches` compares against literal names, so
//!   no neighbouring RPC method is silently absorbed by this module.

/// matches.
pub fn Matches(MethodName:&str) -> bool {
	match MethodName {
		"Storage.Get" | "Storage.Set" | "Storage.GetItems" => true,

		_ => false,
	}
}

use std::sync::Arc;

use CommonLibrary::{
	Environment::Requires::Trait as _,
	Storage,
	Storage::Provider::Trait as _,
};
use serde_json::{Value, json};
use tauri::Runtime;

use crate::Track::Effect::{
	CreateEffectForRequest::Utilities::Params::string_at,
	MappedEffectType::MappedEffect,
};

/// Creates effect.
pub fn CreateEffect<R:Runtime>(
	MethodName:&str,

	Parameters:Value,
) -> Option<Result<MappedEffect, String>> {
	match MethodName {
		"Storage.Get" => {
			crate::effect!(run_time, {
				let provider:Arc<dyn Storage::Provider::Trait> =
					run_time.Environment.Require();

				let key = string_at(&Parameters, 0);

				provider
					.GetStorageValue(false, &key)
					.await
					.map(|opt_val| json!(opt_val))
					.map_err(|e| e.to_string())
			})
		},

		"Storage.Set" => {
			crate::effect!(run_time, {
				let provider:Arc<dyn Storage::Provider::Trait> =
					run_time.Environment.Require();

				let key = string_at(&Parameters, 0);

				let value = Parameters.get(1).cloned();

				provider
					.UpdateStorageValue(false, key, value)
					.await
					.map(|_| json!(null))
					.map_err(|e| e.to_string())
			})
		},

		// Bulk-read all key/value pairs as `[[key, value]]` tuples.
		// Cocoon's Memento calls this once at boot to hydrate its cache.
		// Without this arm the call fell through to "Unknown method" and
		// every extension's persisted state was lost on each session.
		"Storage.GetItems" => {
			crate::effect!(run_time, {
				let provider:Arc<dyn Storage::Provider::Trait> =
					run_time.Environment.Require();

				match provider.GetAllStorage(true).await {
					Ok(State) => {
						match State.as_object() {
							Some(Obj) => {
								let Tuples:Vec<Value> = Obj
									.iter()
									.map(|(K, V)| {
										let ValStr = match V {
											Value::String(S) => S.clone(),
											_ => V.to_string(),
										};

										json!([K, ValStr])
									})
									.collect();

								Ok(json!(Tuples))
							},

							None => Ok(json!([])),
						}
					},
					Err(_) => Ok(json!([])),
				}
			})
		},

		_ => None,
	}
}
