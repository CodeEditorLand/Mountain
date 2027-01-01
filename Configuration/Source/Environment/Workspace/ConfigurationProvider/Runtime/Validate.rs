//! # LibraryMountain::Environment::Workspace::ConfigurationProvider::Runtime::Validate: generated-model validation
//!
//! ## Contract
//!
//! - `Value(Key, Value_)`: validates one settings value against the generated
//!   `Land.ConfigurationModel/1` property row (`Type`, `Enum`). Null passes
//!   (null removes a setting); a key outside the generated model passes.
//! - `ValueFor(Environment, Key, Value_)`: the same validation for keys outside
//!   the generated model, against the scanned extension's declared
//!   `contributes.configuration` property schema
//!   (`Runtime::ExtensionProperties::Find`). Built-in keys validate through
//!   `Value`; an extension key validates its declared type and enum; an
//!   undeclared key passes.
//! - `Model()`: validates the generated rows (strict key order, decodable
//!   defaults, defaults consistent with their own declared schema).
//! - `Issue` is the one validation finding family; its `Display` names the key
//!   and the expectation.

/// One validation finding for a configuration value or generated model row.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Issue {
	/// The value's JSON type does not match the generated property `Type`.
	Type {
		/// Configuration key.
		Key: String,

		/// Expected generated type name.
		Expected: &'static str,

		/// Actual JSON type name.
		Actual: &'static str,
	},

	/// The value is not one of the generated property's `Enum` values.
	Enum {
		/// Configuration key.
		Key: String,

		/// Allowed generated JSON values.
		Allowed: Vec<String>,

		/// Actual JSON value text.
		Actual: String,
	},

	/// A generated default value is not valid JSON.
	Default {
		/// Configuration key.
		Key: &'static str,

		/// Decoder description.
		Description: String,
	},

	/// The generated property table is not strictly sorted by key.
	Order {
		/// First out-of-order key.
		Key: &'static str,
	},
}

impl std::fmt::Display for Issue {
	fn fmt(&self, Formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		match self {
			Issue::Type { Key, Expected, Actual } => {
				write!(
					Formatter,
					"configuration key '{Key}' expects {Expected}, got {Actual}"
				)
			},

			Issue::Enum { Key, Allowed, Actual } => {
				write!(
					Formatter,
					"configuration key '{Key}' value {Actual} is not one of \
				 {Allowed:?}"
				)
			},

			Issue::Default { Key, Description } => {
				write!(
					Formatter,
					"generated configuration default for {Key} is invalid: \
				 {Description}"
				)
			},

			Issue::Order { Key } => {
				write!(
					Formatter,
					"generated configuration model is not sorted at {Key}"
				)
			},
		}
	}
}

/// Validates one value for `Key` against the generated model.
///
/// Null values and keys absent from the built-in model pass: null removes a
/// setting and user settings may carry extension-defined keys.
pub(crate) fn Value(Key: &str, Value_: &Value) -> Result<(), Issue> {
	if Value_.is_null() {
		return Ok(());
	}

	let Some(Property) = super::Property::Find(Key) else {
		return Ok(());
	};

	let Enum: Vec<String> =
		Property.Enum.iter().map(|Entry| (*Entry).to_string()).collect();

	Check(Key, Value_, Property.Type, &Enum)
}

/// Validates one value for `Key` against the generated model, then against
/// the scanned extension's declared `contributes.configuration` property
/// schema (`Runtime::ExtensionProperties::Find`) when the key is not a
/// built-in. Null values pass unchanged (null removes a setting); an unknown
/// key passes because user settings may carry keys that no shipped extension
/// declares.
pub(crate) fn ValueFor(
	Environment: &crate::Environment::MountainEnvironment::MountainEnvironment,

	Key: &str,

	Value_: &Value,
) -> Result<(), Issue> {
	if Value_.is_null() {
		return Ok(());
	}

	if super::Property::Find(Key).is_some() {
		return Value(Key, Value_);
	}

	let Some(Property) = super::ExtensionProperties::Find(Environment, Key)
	else {
		return Ok(());
	};

	Check(Key, Value_, Static_Type(&Property.Type), &Property.Enum)
}

/// Shared type then enum validation of one value against one declared schema.
fn Check(
	Key: &str,

	Value_: &Value,

	Type: &'static str,

	Enum: &[String],
) -> Result<(), Issue> {
	if !TypeMatches(Type, Value_) {
		return Err(Issue::Type {
			Key: Key.to_string(),

			Expected: Type,

			Actual: ActualType(Value_),
		});
	}

	if !Enum.is_empty() && !Enum.iter().any(|Entry| is_allowed(Entry, Value_)) {
		return Err(Issue::Enum {
			Key: Key.to_string(),

			Allowed: Enum.to_vec(),

			Actual: Value_.to_string(),
		});
	}

	Ok(())
}

/// Whether one declared enum entry (compact JSON text) allows `Value_`.
fn is_allowed(Entry: &str, Value_: &Value) -> bool {
	serde_json::from_str::<Value>(Entry)
		.map(|Allowed| Allowed == *Value_)
		.unwrap_or(false)
}

/// Renders an extension-declared `type` string as the static name
/// `Issue::Type::Expected` carries: an extension schema declares one of the
/// closed JSON type names, and an unknown or absent name maps to `""`, which
/// `TypeMatches` accepts without narrowing the value.
fn Static_Type(Declared: &str) -> &'static str {
	match Declared {
		"" => "",

		"boolean" => "boolean",

		"string" => "string",

		"number" => "number",

		"integer" => "integer",

		"array" => "array",

		"object" => "object",

		"null" => "null",

		_ => "",
	}
}

/// Validates the generated model rows: strictly sorted keys, decodable
/// defaults, and each property default matches its own type and enum.
pub(crate) fn Model() -> Result<(), Issue> {
	let Properties = crate::Generated_ConfigurationModel::PROPERTIES;

	for Pair in Properties.windows(2) {
		if Pair[0].Key >= Pair[1].Key {
			return Err(Issue::Order { Key: Pair[1].Key });
		}
	}

	for Property in Properties {
		let Some(Default_Text) = Property.Default else {
			continue;
		};

		let Default_Value: Value =
			serde_json::from_str(Default_Text).map_err(|Why| {
				Issue::Default {
					Key: Property.Key,
					Description: Why.to_string(),
				}
			})?;

		Value(Property.Key, &Default_Value)?;
	}

	Ok(())
}

/// Returns whether `Value_` matches the generated `Type` name. Unknown and
/// empty type names are accepted.
fn TypeMatches(Expected: &str, Value_: &Value) -> bool {
	match Expected {
		"" => true,

		"boolean" => Value_.is_boolean(),

		"string" => Value_.is_string(),

		"number" => Value_.is_number(),

		"integer" => Value_.is_i64() || Value_.is_u64(),

		"array" => Value_.is_array(),

		"object" => Value_.is_object(),

		"null" => Value_.is_null(),

		_ => true,
	}
}

/// Returns the JSON type name of `Value_`.
fn ActualType(Value_: &Value) -> &'static str {
	match Value_ {
		Value::Null => "null",

		Value::Bool(_) => "boolean",

		Value::Number(_) => "number",

		Value::String(_) => "string",

		Value::Array(_) => "array",

		Value::Object(_) => "object",
	}
}

use serde_json::Value;
