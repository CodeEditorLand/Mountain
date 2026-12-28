//! # LibraryMountain::Environment::Workspace::ConfigurationProvider::Runtime::Validate: generated-model validation

/// One validation finding for a configuration value or generated model row.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Issue {

	/// The value's JSON type does not match the generated property `Type`.
	Type {
		/// Configuration key.
		Key:String,

		/// Expected generated type name.
		Expected:&'static str,

		/// Actual JSON type name.
		Actual:&'static str,
	},

	/// The value is not one of the generated property's `Enum` values.
	Enum {
		/// Configuration key.
		Key:String,

		/// Allowed generated JSON values.
		Allowed:Vec<String>,

		/// Actual JSON value text.
		Actual:String,
	},

	/// A generated default value is not valid JSON.
	Default {
		/// Configuration key.
		Key:&'static str,

		/// Decoder description.
		Description:String,
	},

	/// The generated property table is not strictly sorted by key.
	Order {
		/// First out-of-order key.
		Key:&'static str,
	},
}

impl std::fmt::Display for Issue {

	fn fmt(&self, Formatter:&mut std::fmt::Formatter<'_>) -> std::fmt::Result {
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
pub(crate) fn Value(Key:&str, Value_:&Value) -> Result<(), Issue> {

	if Value_.is_null() {
		return Ok(());
	}

	let Some(Property) = super::Property::Find(Key) else {
		return Ok(());
	};

	if !TypeMatches(Property.Type, Value_) {
		return Err(Issue::Type {
			Key:Key.to_string(),

			Expected:Property.Type,

			Actual:ActualType(Value_),
		});
	}

	if !Property.Enum.is_empty() {
		let Matches = Property.Enum.iter().any(|Entry| {
			serde_json::from_str::<Value>(Entry)
				.map(|Allowed| Allowed == *Value_)
				.unwrap_or(false)
		});

		if !Matches {
			return Err(Issue::Enum {
				Key:Key.to_string(),

				Allowed:Property
					.Enum
					.iter()
					.map(|Entry| (*Entry).to_string())
					.collect(),

				Actual:Value_.to_string(),
			});
		}
	}

	Ok(())
}

/// Validates the generated model rows: strictly sorted keys, decodable
/// defaults, and each property default matches its own type and enum.
pub(crate) fn Model() -> Result<(), Issue> {

	let Properties = crate::Generated_ConfigurationModel::PROPERTIES;

	for Pair in Properties.windows(2) {
		if Pair[0].Key >= Pair[1].Key {
			return Err(Issue::Order { Key:Pair[1].Key });
		}
	}

	for Property in Properties {
		let Some(Default_Text) = Property.Default else {
			continue;
		};

		let Default_Value:Value =
			serde_json::from_str(Default_Text).map_err(|Why| {
				Issue::Default { Key:Property.Key, Description:Why.to_string() }
			})?;

		Value(Property.Key, &Default_Value)?;
	}

	Ok(())
}

/// Returns whether `Value_` matches the generated `Type` name. Unknown and
/// empty type names are accepted.
fn TypeMatches(Expected:&str, Value_:&Value) -> bool {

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
fn ActualType(Value_:&Value) -> &'static str {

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
