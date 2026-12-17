//! # Mountain::RPC::CocoonService::GenericNotification::LanguageProviders
//!
//! ## What this is
//!
//! Language provider registration helpers; it declares `Dispatch` and
//! `Register` and holds no definition of its own.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a declaration file; the children own dispatch
//!   and registration.
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod Dispatch;

pub mod Register;
