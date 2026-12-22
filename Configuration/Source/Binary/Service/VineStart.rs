//! # LibraryMountain::Binary::Service::VineStart: Vine gRPC server startup
//!
//! ## Contract
//!
//! - `Fn(<ApplicationHandle>, <PrimaryAddress>, <SecondaryAddress>) ->
//!   Result<(), String>`: starts the Vine gRPC server at the primary and
//!   secondary addresses via `Vine::Server::Initialize::Initialize`.
//! - Refuses a bind or initialisation failure: logged and returned as
//!   `Err("Failed to start Vine gRPC server: <Error>")` (mechanism:
//!   `Result`/`match`).
//!
//! ## Limits
//!
//! - Does not choose or validate the addresses; callers pass them
//!   (`AppLifecycle` passes `127.0.0.1:50051` and `127.0.0.1:50052`).

/// Starts the Vine gRPC server at the given primary and secondary addresses.
///
/// # Errors
///
/// Returns `Err("Failed to start Vine gRPC server: <Error>")` when the server
/// fails to bind or initialise on either address.
pub async fn Fn(
	ApplicationHandle:tauri::AppHandle,

	PrimaryAddress:String,

	SecondaryAddress:String,
) -> Result<(), String> {

	match crate::Vine::Server::Initialize::Initialize(
		ApplicationHandle,

		PrimaryAddress,

		SecondaryAddress,
	) {
		Ok(()) => {
			dev_log!(
				"grpc",

				"[Vine] [Start] Vine gRPC server started successfully."
			);

			Ok(())
		},

		Err(e) => {
			dev_log!("grpc", "error: [Vine] [Start] Failed to start: {}", e);

			Err(format!("Failed to start Vine gRPC server: {}", e))
		},
	}
}

use crate::dev_log;
