//! SHA-1, HMAC-SHA-1, Base64 and hexadecimal, with no dependencies.
//!
//! These are for protocols that still ask for them, such as TOTP codes, WebSocket handshakes and git
//! object names. SHA-1 isn't collision resistant, so don't choose it for anything new.
//!
//! Nothing here runs in constant time. Table lookups and early returns depend on the data, so don't
//! decode or compare secrets with these where an attacker can measure how long it takes.
//!
//! # Examples
//! ```
//! use digest::{base64, hex, hmac_sha1, sha1};
//!
//! assert_eq!(hex::encode(&sha1(b"abc")), "a9993e364706816aba3e25717850c26c9cd0d89d");
//! assert_eq!(base64::encode(b"Rattle"), "UmF0dGxl");
//! assert_eq!(base64::decode(b"UmF0dGxl"), Ok(b"Rattle".to_vec()));
//! assert_eq!(hmac_sha1(b"key", b"message").len(), 20);
//! ```

pub mod base64;
pub mod hex;
mod sha1;

pub use sha1::{hmac_sha1, sha1, Sha1, Sha1Hash};
