//! # LibraryMountain::RPC::CocoonService::Provider::ProvideWorkSpaceSymbols: workspace-symbol request handler
//!
//! ## Legacy
//!
//! - Unreachable typed gRPC handler: `CocoonService` in `Vine.proto` exposes
//!   only the four generic RPCs (`ProcessMountainRequest`,
//!   `SendMountainNotification`, `CancelOperation` and
//!   `OpenChannelFromMountain`) and `CocoonService.rs` implements only
//!   those, so no live path calls this module. Retained as legacy reference
//!   until removal; any `sky://` emit in it remains listed in
//!   `SkyChannels.ts` `EmittedFrom` because that provenance is a syntactic
//!   scan.
//!
//! ## Contract
//!
//! - `Fn(<Service>, <Request>) ->
//!   Result<Response<ProvideWorkSpaceSymbolsResponse>, Status>`: forwards
//!   `Request.query` to `Environment.ProvideWorkSpaceSymbols` under a
//!   cancellable `"ProvideWorkSpaceSymbols"` run and replies with a default
//!   (empty) response on completion or cancellation.
//! - Refuses provider failures with `Status::internal` `"Workspace symbols
//!   failed: ..."` (mechanism: `Result`/`match` on the `Err` arm).
//!
//! ## Limits
//!
//! - Does not return provider symbols; both the `Ok` and cancelled paths reply
//!   with `ProvideWorkSpaceSymbolsResponse::default()`.
//! - Does not guarantee end-to-end cancellation; `RunCancellable` registers a
//!   Mountain-local operation id because the typed request carries no id.
use tonic::{Response, Status};
use Common::LanguageFeature::Registry::Trait as _;
use Vine::Generated::{
	ProvideWorkSpaceSymbolsRequest,
	ProvideWorkSpaceSymbolsResponse,
};

use crate::{RPC::CocoonService::CocoonServiceImpl, dev_log};

/// Forwards the workspace-symbol query to the environment and replies with an
/// empty response.
pub async fn Fn(
	Service:&CocoonServiceImpl,

	Request:ProvideWorkSpaceSymbolsRequest,
) -> Result<Response<ProvideWorkSpaceSymbolsResponse>, Status> {
	dev_log!(
		"cocoon",
		"[CocoonService] Providing workspace symbols for query: {}",
		Request.query
	);

	let Forward = Service.Environment.ProvideWorkSpaceSymbols(Request.query);

	let Outcome = match Service
		.RunCancellable("ProvideWorkSpaceSymbols", Forward)
		.await
	{
		Some(Outcome) => Outcome,

		None => {
			return Ok(Response::new(
				ProvideWorkSpaceSymbolsResponse::default(),
			));
		},
	};

	match Outcome {
		Ok(_) => Ok(Response::new(ProvideWorkSpaceSymbolsResponse::default())),

		Err(Error) => {
			Compositional::Internal!(
				Status,
				"Workspace symbols failed: {}",
				Error
			)
		},
	}
}
