//! # LibraryMountain::Route::Resolution::Resolve: env resolve plus validate

/// Resolves and validates the route from the process environment.
///
/// # Errors
///
/// Returns the parse or validation refusal naming the field.
pub fn Fn() -> Result<RouteRecordRow, String> {

	let Route = super::From_Env::Fn()?;

	super::Validate::Fn(&Route)?;

	Ok(Route)
}

use crate::Route::Record::RouteRecordRow;
