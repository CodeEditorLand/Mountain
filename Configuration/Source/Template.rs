//! # Template: Mountain's crate-specific lexemes
//!
//! ## Contract
//!
//! - Declares the local `M!` lexicon with shapes `Int`, `Float`, `Option_Float`
//!   and `Take_Keyring`.
//! - `Int(Value, At, Fallback)` and `Float(Value, At, Fallback)` MUST extract a
//!   numeric field at `At` or return `Fallback`; `Option_Float(Value, At)` MUST
//!   return `Option<f64>`.
//! - `Take_Keyring(Value, Name, Key, Message, Fallback)` MUST return the `Ok`
//!   name, log and return `Fallback` on `NoStorageAccess` or `PlatformFailure`,
//!   and return `Err(SecretsAccess)` on any other error.
//! - Refuses any shape outside the declared four (mechanism: `L!` lexicon).
//!
//! ## Limits
//!
//! - Does not declare string, boolean, array or object extraction shapes; those
//!   live in the shared `Factory::T!` lexicon.
//!
//! Because: Mountain's parameter helpers repeat numeric and keyring-fallback
//! extraction, which the shared lexicon does not declare.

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
				return Err(Common::Error::Common::ErrorCommon::SecretsAccess {
					Key:(#Key).clone(),

					Reason:Error.to_string(),
				});
			},
		}
	};
}

use Lexeme::L;
