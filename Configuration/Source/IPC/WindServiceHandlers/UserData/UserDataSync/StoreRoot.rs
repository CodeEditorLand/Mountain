//! # LibraryMountain::IPC::WindServiceHandlers::UserData::UserDataSync::StoreRoot: Land sync store root
//!
//! ## Contract
//!
//! - `Fn::Fn() -> PathBuf`: the Land sync store directory.
//!   `LAND_SYNC_STORE_URL`, when set and non-empty, names the root: a `file:`
//!   URL is accepted as a directory root and a scheme-less value is a path; an
//!   `http(s):` value is refused by `StoreRecord::Open::Fn` because Mountain
//!   has no HTTP store server. Without the variable the root is
//!   `<FiddeeRoot>/sync/store`.
//! - `Scheme::Const: &str` is the store URL scheme Land product.json advertises
//!   (`fiddee://sync-store`) so the desktop workbench
//!   `configurationSync.store.url` resolves to this store.
//! - `Schema::Const: &str` is the `Hosted::Persistence` schema of the store
//!   record (`land-sync-store`); `LocalSchema::Const` is the schema of the
//!   local-version record (`land-sync-local`).
//! - `Normalized::Fn(Url: &str) -> String`: trims, lowercases the scheme and
//!   strips one trailing slash so one spelling matches either side.
//! - `IsLandStore::Fn(Url: &str) -> bool`: whether `Url` names a store Land
//!   hosts (the `fiddee://` scheme, a `file:` root or a localhost URL).
//! - `RefuseHttp::Fn(Url: &str) -> String`: the refusal message for an http(s)
//!   store root.
//! - `Fn::NewSession() -> String`: a fresh sync session id for the store
//!   record.
//!
//! ## Limits
//!
//! - Resolution is pure path composition; it does not create the directory.

pub mod Scheme;

pub mod Schema;

pub mod LocalSchema;

pub mod Fn;

pub mod Normalized;

pub mod IsLandStore;

pub mod RefuseHttp;
