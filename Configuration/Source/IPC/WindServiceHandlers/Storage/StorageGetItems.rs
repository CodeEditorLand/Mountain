//! # Mountain::IPC::WindServiceHandlers::Storage::StorageGetItems
//!
//! ## What this is
//!
//! Wire method `storage:getItems`: bulk-reads every global key/value pair as
//! `[key, value]` tuples for VS Code's `NativeWorkbenchStorageService` boot
//! hydration; non-string values are stringified for wire-shape compatibility.
//!
//! ## What it refuses
//!
//! - Provider failures or non-object state: an empty array.

use std::sync::Arc;

use CommonLibrary::{
	Environment::Requires::Trait as _,
	Storage,
	Storage::Provider::Trait as _,
};
use serde_json::{Value, json};

use crate::RunTime::ApplicationRunTime::ApplicationRunTime;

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
}
