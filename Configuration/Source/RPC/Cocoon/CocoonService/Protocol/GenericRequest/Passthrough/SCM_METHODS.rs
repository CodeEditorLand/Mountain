//! # LibraryMountain::RPC::Cocoon::CocoonService::Protocol::GenericRequest::Passthrough::SCM_METHODS: bare SCM method names
//!
//! ## Contract
//!
//! - `Const`: the bare MainThread SCM method names normalised to the `$scm:`
//!   wire names the SCM Track domain claims. The rows are derived from the
//!   parsed protocol fact (`MainThreadSCM` + `MainThreadQuickDiff`) by `node
//!   Script/DeriveKeys.mjs`; the table lives in
//!   `Configuration/Generated/Fact/Keys.rs` as
//!   `Generated_Fact_Keys::ScmMethods::Const`.
//! - `MUST NOT` be edited by hand: change the upstream protocol or the fact
//!   scan and run `node Script/DeriveKeys.mjs`.
//!
//! ## Limits
//!
//! - Only as current as the last Rest fact scan and `node
//!   Script/DeriveKeys.mjs` run; `Keys.certificate.json` records the input and
//!   output digests.

/// Bare MainThread SCM method names normalised to the `$scm:` wire names.
pub(super) use crate::Generated_Fact_Keys::ScmMethods::Const;
