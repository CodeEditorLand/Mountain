//! # LibraryMountain::Route::Resolution::Resolve: env resolve plus validate

use crate::Route::Record::Struct;

/// Resolves and validates the route from the process environment.
///
/// # Errors
///
/// Returns the parse or validation refusal naming the field.
pub fn Fn() -> Result<Struct, String> {
	let Route = super::From_Env::Fn()?;

	super::Validate::Fn(&Route)?;

	Ok(Route)
}
