//! # LibraryMountain::RPC::Cocoon::CocoonService::TreeView: tree-view handlers
//!
//! ## Legacy
//!
//! - Unreachable typed gRPC handler: `CocoonService` in `Vine.proto` exposes
//!   only the four generic RPCs (`ProcessMountainRequest`,
//!   `SendMountainNotification`, `CancelOperation` and
//!   `OpenChannelFromMountain`) and `CocoonService.rs` implements only those,
//!   so no live path calls this module. `EnqueueTreeViewEmit` is retained as
//!   legacy reference only (its `//! ## Legacy` header keeps it out of
//!   `SkyChannels.ts` `EmittedFrom`); `GetTreeChildren`,
//!   `RegisterTreeViewProvider` and `ViewIDHandle` were removed with the other
//!   unreachable typed handlers.
//!
//! ## Contract
//!
//! - Declares the crate-internal helper `EnqueueTreeViewEmit`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the child owns emit coalescing.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.
/// EnqueueTreeViewEmit helper: coalesces tree-view create emits into batches.
pub(crate) mod EnqueueTreeViewEmit;
