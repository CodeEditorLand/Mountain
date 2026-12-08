//! Managed FS atoms - route via Application RunTime's
//! `FileSystemReader`/`FileSystemWriter` trait objects.
//!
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
