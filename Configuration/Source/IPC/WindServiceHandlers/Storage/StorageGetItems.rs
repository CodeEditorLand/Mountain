//! # LibraryMountain::IPC::WindServiceHandlers::Storage::StorageGetItems: bulk read
//!
//! ## Contract
//!
//! - `Fn(<RunTime>, <Arguments>) -> Result<Value, String>`: reads all global
//!   storage entries (`true`) and returns `[key, value]` tuples with non-string
//!   values stringified.
//! - Refuses a non-object storage state by returning an empty array (mechanism:
//!   `match` on `as_object`).
//! - Refuses provider failures by returning an empty array (mechanism: `match`
//!   on `GetAllStorage`).
//!
//! ## Limits
//!
//! - Never returns `Err`; a failed read is indistinguishable from an empty
//!   store.
//! - Does not preserve non-string value types; they are serialized to strings.
//! - Ignores its arguments.

use std::sync::Arc;

use Common::{
	Environment::Requires::Trait as _,
	Storage,
	Storage::Provider::Trait as _,
};
use serde_json::{Value, json};

use crate::RunTime::ApplicationRunTime::ApplicationRunTime;

/// Bulk-reads all global storage entries as `[key, value]` tuples; failures
/// yield an empty array.
pub async fn Fn(
	RunTime:Arc<ApplicationRunTime>,

	_Arguments:Vec<Value>,
) -> Result<Value, String> {
	let provider:Arc<dyn Storage::Provider::Trait> =
		RunTime.Environment.Require();

	match provider.GetAllStorage(true).await {
		Ok(State) => {
			match State.as_object() {
				Some(Obj) => {
					let Tuples:Vec<Value> = Obj
						.iter()
						.map(|(K, V)| {
							json!([
								K,
								(match V {
									Value::String(S) => S.clone(),
									_ => V.to_string(),
								})
							])
						})
						.collect();

					Ok(json!(Tuples))
				},

				None => Ok(json!([])),
			}
		},

		Err(_) => Ok(json!([])),
	}
}
