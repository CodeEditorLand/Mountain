//! # LibraryMountain::IPC::WindServiceHandlers::UserData::UserDataSync::State::WithStore: runs one store protocol transaction on the Land store record

/// Runs one store protocol transaction on the Land store record.
///
/// `Apply` receives the store entries as a JSON object map and returns the
/// caller's result. When it returns `Ok(Value)` the mutated entries are
/// written atomically through `Hosted::Persistence::Store::Modify` and
/// `Value` is returned to the caller; an `Err` from `Apply` writes nothing
/// and the error propagates unchanged. The write fails as `Err` naming the
/// store when the owner refuses the schema validation or the atomic write.
pub fn Fn<
	T,
	F: FnOnce(&mut serde_json::Map<String, Value>) -> Result<T, String>,
>(
	Method: &str,

	Apply: F,
) -> Result<T, String> {
	let _Store = super::RequireStore::Fn(Method)?;

	let Opened = super::super::StoreRecord::Open::Fn()?;

	let mut Outcome: Option<Result<T, String>> = None;

	let Written = Opened.Modify(|Entries| {
		let mut Parsed: serde_json::Map<String, Value> =
			std::mem::take(&mut *Entries).into_iter().collect();

		if !Parsed.contains_key("version") {
			Parsed.insert("version".into(), json!(1));
		}

		if !Parsed.contains_key("session") {
			Parsed.insert(
				"session".into(),
				json!(super::super::StoreRoot::Fn::NewSession()),
			);
		}

		if !Parsed.contains_key("resources") {
			Parsed.insert("resources".into(), json!({}));
		}

		if !Parsed.contains_key("collections") {
			Parsed.insert("collections".into(), json!({}));
		}

		let Result = Apply(&mut Parsed);

		if Result.is_ok() {
			*Entries = Parsed.into_iter().collect();

			Outcome = Some(Result);

			((), true)
		} else {
			Outcome = Some(Result);

			((), false)
		}
	});

	Written.map_err(|Error| format!("sync store not written: {Error}"))?;

	match Outcome {
		Some(Outcome) => Outcome,

		None => {
			Err(format!("sync store transaction {Method} produced no outcome"))
		},
	}
}

use serde_json::{Value, json};
