//! # LibraryMountain::RPC::Cocoon::CocoonService::New: service constructor

impl CocoonCocoonService {
	/// Creates a `Struct` with an empty operation registry.
	pub fn new(Environment: Arc<MountainEnvironment>) -> Self {
		dev_log!("cocoon", "[CocoonService] New instance created");

		Self { ActiveOperations: Arc::new(BBTreeMap::new()), Environment }
	}
}

use std::sync::Arc;

use bbtree::BBTreeMap;

use crate::{Environment::MountainEnvironment::MountainEnvironment, dev_log};
use super::super::CocoonCocoonService;
