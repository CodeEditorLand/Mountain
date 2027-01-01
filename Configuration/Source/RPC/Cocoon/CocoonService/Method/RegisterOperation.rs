//! # LibraryMountain::RPC::Cocoon::CocoonService::RegisterOperation: operation registration

impl CocoonCocoonService {

	/// Registers `request_id` and returns its cancellation token.
	pub async fn RegisterOperation(
		&self,

		request_id:u64,
	) -> tokio_util::sync::CancellationToken {
		let token = tokio_util::sync::CancellationToken::new();

		let _ = self.ActiveOperations.insert(request_id, token.clone());

		dev_log!(
			"cocoon",

			"[CocoonService] Registered operation {} for cancellation",

			request_id
		);

		token
	}
}

use crate::dev_log;

use super::super::CocoonCocoonService;
