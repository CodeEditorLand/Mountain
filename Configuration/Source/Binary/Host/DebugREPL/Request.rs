//! # LibraryMountain::Binary::Host::DebugREPL::Request: parse one REPL request line
//!
//! ## Contract
//!
//! - `Parse(<Line>) -> Result<Struct, Reply::Failure>`: a line whose first
//!   non-space character is `{` is decoded as a JSON object carrying a string
//!   `form`; any other line is split into `Form` (first word, lower-cased), the
//!   raw remainder `Rest` (trimmed, quotes and escapes intact) and quote-aware
//!   `Args` tokens.
//! - `Words(<Text>) -> Vec<String>`: whitespace split honouring double quotes
//!   and backslash escapes (`\"`, `\\`, `\n`, `\t`, `\r`); backslashes outside
//!   quotes are literal so Windows paths and JSON survive.
//! - Refuses malformed JSON, a non-object JSON request and a JSON request
//!   without a string `form` with a structured failure (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Unknown forms are not rejected here; `Answer` and `Forms` refuse them.
//! - `Rest` is the single source for forms that carry raw text (`eval` JS,
//!   `call` params JSON); `Args` is for simple word forms.

/// One parsed request: either a plain `form arg...` line or a JSON object.
pub struct DebugREPLRequestRow {
	/// Lower-cased form name (first word, or JSON `form`).
	pub Form: String,

	/// Raw remainder of a plain line after the form word, trimmed.
	pub Rest: String,

	/// Quote-aware tokens of `Rest` (empty for JSON requests).
	pub Args: Vec<String>,

	/// Decoded JSON object for a JSON request, `None` for a plain line.
	pub JSON: Option<Value>,
}

/// Parses one request line into a `DebugREPLRequestRow` or a structured
/// failure.
pub fn Parse(Line: &str) -> Result<DebugREPLRequestRow, Failure> {
	let Trimmed = Line.trim();

	if Trimmed.starts_with('{') {
		let Parsed: Value = serde_json::from_str(Trimmed).map_err(|Error| {
			Failure::New("parse", format!("invalid JSON request: {Error}"))
		})?;

		let Object = Parsed.as_object().ok_or_else(|| {
			Failure::New("parse", "JSON request must be an object")
		})?;

		return Ok(DebugREPLRequestRow {
			Form: Object
				.get("form")
				.and_then(Value::as_str)
				.ok_or_else(|| {
					Failure::New("usage", "JSON request needs a string `form`")
				})?
				.trim()
				.to_lowercase(),
			Rest: String::new(),
			Args: Vec::new(),
			JSON: Some(Parsed),
		});
	}

	let (Form, Rest) = match Trimmed.find(char::is_whitespace) {
		Some(Index) => (&Trimmed[..Index], Trimmed[Index..].trim()),

		None => (Trimmed, ""),
	};

	Ok(DebugREPLRequestRow {
		Form: Form.to_lowercase(),
		Rest: Rest.to_string(),
		Args: Words(Rest),
		JSON: None,
	})
}

/// Splits text into words honouring double quotes and backslash escapes.
pub fn Words(Text: &str) -> Vec<String> {
	let mut Words = Vec::new();

	let mut Current = String::new();

	let mut Quoted = false;

	let mut Escaped = false;

	let mut Has = false;

	for Each in Text.chars() {
		if Escaped {
			match Each {
				'n' => Current.push('\n'),

				't' => Current.push('\t'),

				'r' => Current.push('\r'),

				Other => Current.push(Other),
			}

			Escaped = false;

			Has = true;
		} else if Each == '\\' && Quoted {
			Escaped = true;
		} else if Each == '"' {
			Quoted = !Quoted;

			Has = true;
		} else if Each.is_whitespace() && !Quoted {
			if Has {
				Words.push(std::mem::take(&mut Current));

				Has = false;
			}
		} else {
			Current.push(Each);

			Has = true;
		}
	}

	if Has {
		Words.push(Current);
	}

	Words
}

use serde_json::Value;

use super::Reply::Failure;
