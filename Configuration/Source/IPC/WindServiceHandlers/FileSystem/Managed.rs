//! # Mountain::IPC::WindServiceHandlers::FileSystem::Managed: managed FS atoms
//!
//! ## What this is
//!
//! Managed FS atoms routing via the Application RunTime's
//! `FileSystemReader`/`FileSystemWriter` trait objects: `FileCopy`,
//! `FileDelete`, `FileExists`, `FileMkdir`, `FileMove`, `FileRead`,
//! `FileReadBinary`, `FileReaddir`, `FileStat`, `FileWrite` and
//! `FileWriteBinary`.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a declaration file; the children own file
//!   operations.
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod FileCopy;

pub mod FileDelete;

pub mod FileExists;

pub mod FileMkdir;

pub mod FileMove;

pub mod FileRead;

pub mod FileReadBinary;

pub mod FileReaddir;

pub mod FileStat;

pub mod FileWrite;

pub mod FileWriteBinary;
