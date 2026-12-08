//! Message compression and secure channel encryption for IPC operations.
//!
//! Gzip compression optimizes message transfer; AES-256-GCM encrypts for
//! confidentiality.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod MessageCompressor;

pub mod SecureChannel;

// Note: Consumers should use Encryption::MessageCompressor::Compressor::Struct
// This avoids naming conflicts between module name and type name
