//! Bulk-read every key/value pair as `[key, value]` tuples.
//! VS Code's `NativeWorkbenchStorageService` calls this exactly
//! once at boot to hydrate its in-memory cache. Stringifies
//! non-string values for wire-shape compatibility with the
//! upstream `StorageDatabase` contract.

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

	None => {
					Ok(json!([]))
			
	}}
		},

		Err(_) => Ok(json!([])),
	}
}
