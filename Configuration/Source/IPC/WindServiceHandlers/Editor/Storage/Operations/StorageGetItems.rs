//! # LibraryMountain::IPC::WindServiceHandlers::Editor::Storage::Operations::StorageGetItems: bulk read
//!
//! ## Contract
//!
//! - `Fn(<RunTime>, <Arguments>) -> Result<Value, String>`: reads all storage
//!   entries for the scope selected by `RequestScope` (workspace when the
//!   request's `workspace` field is present and non-null and
//!   `applicationShared` is not true, global otherwise) and returns `[key,
//!   value]` tuples with non-string values stringified.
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
//! - Does not support profiles as a separate scope.

/// Bulk-reads all storage entries of the request's scope as `[key, value]`
/// tuples; failures yield an empty array.
pub async fn Fn(
	RunTime: Arc<ApplicationRunTime>,

	Arguments: Vec<Value>,
) -> Result<Value, String> {
	let provider: Arc<dyn Storage::Provider::StorageProviderTrait> =
		RunTime.Environment.Require();

	match provider.GetAllStorage(RequestScope::Fn(&Arguments)).await {
		Ok(State) => {
			match State.as_object() {
				Some(Obj) => {
					let Tuples: Vec<Value> = Obj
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

use std::sync::Arc;

use Common::{
	Environment::Requires::EnvironmentRequires as _,
	Storage,
	Storage::Provider::StorageProviderTrait as _,
};
use serde_json::{Value, json};

use crate::{
	IPC::WindServiceHandlers::Editor::Storage::RequestScope,
	RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime,
};
