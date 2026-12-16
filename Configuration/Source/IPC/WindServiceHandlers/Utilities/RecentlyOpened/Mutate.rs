//! Reads, mutates, and writes back RecentlyOpened.json atomically.

use FactoryMacro::T;
use serde_json::{Value, json};

pub fn Fn<F:FnOnce(&mut serde_json::Map<String, Value>)>(Apply:F) {
	let Path = super::Path::Fn();

	let mut Parsed:serde_json::Map<String, Value> = T!(std::fs::read_to_string(&Path)
		.ok()
		.and_then(|Contents| serde_json::from_str::<Value>(&Contents).ok())
		.and_then(|V| V.as_object().cloned())
		|> Default);

	if !Parsed.contains_key("workspaces") {
		Parsed.insert("workspaces".into(), json!([]));
	}

	if !Parsed.contains_key("files") {
		Parsed.insert("files".into(), json!([]));
	}

	Apply(&mut Parsed);

	match Path.parent() {
		Some(Parent) => {
			let _ = std::fs::create_dir_all(Parent);
		},

		None => {},
	}

	match serde_json::to_vec_pretty(&Value::Object(Parsed)) {
		Ok(Serialised) => {
			let _ = std::fs::write(&Path, Serialised);
		},

		Err(_) => {},
	}
}
