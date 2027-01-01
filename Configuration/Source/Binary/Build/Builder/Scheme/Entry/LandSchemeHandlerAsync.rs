//! # LibraryMountain::Binary::Build::Builder::Scheme::Entry::LandSchemeHandlerAsync: async land:// entry
//!
//! ## Contract
//!
//! - `Fn(<Context>, <Request>, <Responder>)`: hands
//!   `Entry::LandSchemeHandler::Fn` to Tauri's bounded blocking pool and
//!   answers through `responder`.
//!
//! ## Limits
//!
//! - Shares the async runtime's blocking pool with every other blocking task
//!   instead of sizing itself to the request rate; the context is ignored.

/// Handles `land://` custom protocol requests asynchronously.
///
/// Runs `LandSchemeHandler` on Tauri's blocking pool and sends the response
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
pub fn Fn<R: tauri::Runtime>(
	_ctx: tauri::UriSchemeContext<'_, R>,

	request: tauri::http::request::Request<Vec<u8>>,

	responder: tauri::UriSchemeResponder,
) {
	// A per-request OS thread is unbounded and pays ~100µs of spawn cost for
	// every asset; the shared blocking pool reuses workers and is bounded.
	// The handler does synchronous (possibly loopback HTTP) work, so it must
	// not run on the UI thread that invokes this callback.
	Hosted::Execution::Spawn::Tauri_Blocking(
		Hosted::Execution::Lane::ExecutionLane::Background,
		move || {
			responder.respond(super::LandSchemeHandler::Fn(&request));
		},
	);
}
