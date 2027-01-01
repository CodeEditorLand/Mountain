//! # LibraryMountain::RPC::Cocoon::CocoonService::UnregisterOperation: operation unregistration

impl CocoonCocoonService {

	/// Removes `request_id` from the active operation registry.
	pub async fn UnregisterOperation(&self, request_id:u64) {
		self.ActiveOperations.remove(&request_id);

		dev_log!(
			"cocoon",

			"[CocoonService] Unregistered operation {}",

			request_id
		);
	}
}

use crate::dev_log;

use super::super::CocoonCocoonService;
