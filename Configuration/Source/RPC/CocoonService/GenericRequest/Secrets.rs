//! # Mountain::RPC::CocoonService::GenericRequest::Secrets
//!
//! ## What this is
//!
//! Declaration file for the generic-request secret handlers; it declares
//! `Delete`, `Get` and `Store` and holds no definition of its own.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a declaration file; the children own secret
//!   storage.
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod Delete;

pub mod Get;

pub mod Store;
