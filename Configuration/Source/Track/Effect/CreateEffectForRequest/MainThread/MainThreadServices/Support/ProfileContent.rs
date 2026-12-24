//! # CreateEffectForRequest::MainThread::Families::MainThreadServices::Support::ProfileContent: profile content handler senders
//!
//! ## Contract
//!
//! - `SendReadProfile::Fn(&Environment, &str, Value) -> Result<Value, String>`:
//!   sends `ExtHostProfileContentHandlers$readProfile` and stores the reply
//!   under `ProfileContent[ID]`.
//! - `SendSaveProfile::Fn(&Environment, &str, &str, &str) -> Result<Value,
//!   String>`: sends `ExtHostProfileContentHandlers$saveProfile` and stores the
//!   saved content under `ProfileContent[ID]`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own each sender.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Profile read request.
#[path = "ProfileContent/SendReadProfile.rs"]
pub mod SendReadProfile;

/// Profile save request.
#[path = "ProfileContent/SendSaveProfile.rs"]
pub mod SendSaveProfile;
