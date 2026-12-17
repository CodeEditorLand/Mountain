//! # Mountain::IPC::WindServiceHandlers::Encryption: secret encryption
//!
//! ## What this is
//!
//! Encryption handlers for VS Code's `IEncryptionService` channel:
//! `encryption:encrypt` and `encryption:decrypt` store and retrieve secrets
//! (extension secrets, auth tokens, GitHub Copilot key) using AES-256-GCM via
//! `ring`, with a 256-bit key derived once per process from the machine's
//! hardware UUID (macOS `IOPlatformExpertDevice` / Linux `/etc/machine-id` /
//! Windows `MachineGuid`); it declares `Decrypt`, `Encrypt` and `Key`.
//!
//! ## What it refuses
//!
//! - Cross-machine decryption: ciphertext is stable across restarts on the
//!   same machine but unreadable without the original key.
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod Decrypt;

pub mod Encrypt;

pub mod Key;
