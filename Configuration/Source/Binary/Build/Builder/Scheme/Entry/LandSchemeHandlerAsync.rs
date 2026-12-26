//! # LibraryMountain::Binary::Build::Builder::Scheme::Entry::LandSchemeHandlerAsync: async land:// entry
//!
//! ## Contract
//!
//! - `Fn(<Context>, <Request>, <Responder>)`: spawns a thread that calls
//!   `Entry::LandSchemeHandler::Fn` and answers through `responder`.
//!
//! ## Limits
//!
//! - Spawns one OS thread per request; the context is ignored.

/// Handles `land://` custom protocol requests asynchronously.
///
/// Spawns a thread that calls `LandSchemeHandler` and sends the response
/// through `responder`.
///
/// # Examples
///
/// ```rust
/// # use LibraryMountain::Binary::Build::Builder::Scheme::Entry::LandSchemeHandlerAsync::Fn;
/// tauri::Builder::default().register_asynchronous_uri_scheme_protocol(
/// 	"fiddee",
/// 	|_ctx, request, responder| {
/// 		Fn(_ctx, request, responder)
/// 	},
/// );
/// ```
pub fn Fn<R:tauri::Runtime>(
	_ctx:tauri::UriSchemeContext<'_, R>,

	request:tauri::http::request::Request<Vec<u8>>,

	responder:tauri::UriSchemeResponder,
) {

	// Spawn a new thread to handle the request asynchronously
	std::thread::spawn(move || {
		responder.respond(super::LandSchemeHandler::Fn(&request));
	});
}
