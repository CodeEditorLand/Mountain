//! # LibraryMountain::RPC::CocoonService::TreeView: tree-view handlers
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
//! - Declares the tree-view handler modules `GetTreeChildren` and
//!   `RegisterTreeViewProvider`, plus crate-internal helpers
//!   `EnqueueTreeViewEmit` and `ViewIDHandle`.
//! - `MUST` expose the handlers only through their child modules (mechanism:
//!   `pub mod` declarations).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own tree-view
//!   lookup, provider registration, emit coalescing and view-ID hashing.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.
/// GetTreeChildren handler: retrieves child items for a tree view node.
pub mod GetTreeChildren;

/// RegisterTreeViewProvider handler: registers a tree view data provider.
pub mod RegisterTreeViewProvider;

/// EnqueueTreeViewEmit helper: coalesces tree-view create emits into batches.
pub(crate) mod EnqueueTreeViewEmit;

/// ViewIDHandle helper: hashes a view ID to its registration handle.
pub(crate) mod ViewIDHandle;
