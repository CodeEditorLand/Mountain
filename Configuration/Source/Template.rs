//! # Template: Mountain's crate-specific lexemes
//!
//! ## What this is
//!
//! The local `M!` lexicon for Mountain's parameter extraction: signed and
//! floating-point numbers and an optional float, which the shared `Factory`
//! lexicon does not declare.
//!
//! ## Why it exists
//!
//! Mountain's positional/named parameter helpers repeat `.get(at).and_then(
//! Value::as_i64/as_f64)` across `CreateEffectForRequest` and the Wind
//! handlers. The generic extraction shapes live in `Factory::T!`; the numeric
//! variants are Mountain-specific motion and stay local.
//!
//! ## What it refuses
//!
//! - A shape whose fold fails: refused at the shape's name span.
//! - Anything outside the declared shapes: `M!` has only these arms.

use FactoryMacro::L;

L! {
	local M

	shape Int(Value, At, Fallback) = quote {
		(#Value).get(#At).and_then(::serde_json::Value::as_i64).unwrap_or(#Fallback)
	};

	shape Float(Value, At, Fallback) = quote {
		(#Value).get(#At).and_then(::serde_json::Value::as_f64).unwrap_or(#Fallback)
	};

	shape Option_Float(Value, At) = quote {
		(#Value).get(#At).and_then(::serde_json::Value::as_f64)
	};

	shape Take_Keyring(Value, Name, Key, Message, Fallback) = quote {
		match #Value {
			Ok(#Name) => #Name,

			Err(::keyring_core::Error::NoStorageAccess(_))

			| Err(::keyring_core::Error::PlatformFailure(_)) => {
				dev_log!("storage", #Message, #Key);

				#Fallback
			},

			Err(Error) => {
				return Err(CommonLibrary::Error::Common::Enum::SecretsAccess {
					Key:(#Key).clone(),

					Reason:Error.to_string(),
				});
			},
		}
	};
}
