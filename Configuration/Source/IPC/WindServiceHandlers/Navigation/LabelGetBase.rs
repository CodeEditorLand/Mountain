//! # Mountain::IPC::WindServiceHandlers::Navigation::LabelGetBase
//!
//! ## What this is
//!
//! Last path segment (filename + extension) of a URI for editor tabs and
//! breadcrumbs where only the file's name is wanted.
//!
//! ## What it refuses
//!
//! - A missing or non-string URI: returns the error `"label:getBase requires
//!   uri"`.

use serde_json::Value;

pub async fn Fn(Arguments:Vec<Value>) -> Result<Value, String> {
	let URI = Arguments
		.first()
		.and_then(|V| V.as_str())
		.ok_or("label:getBase requires uri".to_string())?;

	let Base = URI.split('/').next_back().unwrap_or(URI);

	Ok(Value::String(Base.to_owned()))
}
