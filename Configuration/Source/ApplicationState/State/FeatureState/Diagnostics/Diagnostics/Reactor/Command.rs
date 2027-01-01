//! # LibraryMountain::ApplicationState::State::FeatureState::Diagnostics::Diagnostics::Reactor::Command: Command

use tokio::sync::oneshot;
use Common::Contract::Diagnostic::DTO::MarkerData::DTOMarkerData as MarkerDataDTO;

/// Typed commands accepted by the diagnostics reactor.
pub enum Command {
	/// Replaces every resource entry for one owner.
	SetByOwner {
		/// Owner whose resource map is replaced.
		owner: String,

		/// Complete resource map for the owner.
		diagnostics: BBTreeMap<String, Vec<MarkerDataDTO>>,

		/// Completes after the new snapshot has been published.
		reply: oneshot::Sender<()>,
	},

	/// Replaces one resource's marker list for an owner, creating the owner
	/// when absent.
	SetByOwnerAndResource {
		/// Owner that owns the resource entry.
		owner: String,

		/// Resource URI whose markers are replaced.
		resource: String,

		/// Replacement markers for the resource.
		markers: Vec<MarkerDataDTO>,

		/// Completes after the new snapshot has been published.
		reply: oneshot::Sender<()>,
	},

	/// Removes every resource entry for one owner and returns the removed
	/// resource keys.
	ClearByOwner {
		/// Owner whose entries are removed.
		owner: String,

		/// Removed resource keys, or `None` when the owner was absent.
		reply: oneshot::Sender<Option<Vec<String>>>,
	},

	/// Removes one resource's marker list for an owner, keeping an empty owner
	/// map when the owner existed.
	ClearByOwnerAndResource {
		/// Owner that owns the resource entry.
		owner: String,

		/// Resource URI whose markers are removed.
		resource: String,

		/// Reports whether an entry was removed.
		reply: oneshot::Sender<bool>,
	},

	/// Removes every owner and resource entry.
	ClearAll {
		/// Completes after the empty snapshot has been published.
		reply: oneshot::Sender<()>,
	},
}

use bbtree::unsync::BBTreeMap;
