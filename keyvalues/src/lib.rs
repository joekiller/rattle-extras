//! Valve's KeyValues text, the format of `items_game.txt` and of most settings in Source games.
//!
//! A text is a list of keys, and each has either a text or a block of more keys:
//!
//! ```text
//! "items_game"
//! {
//!     "qualities"
//!     {
//!         "Normal"    { "value" "0" }
//!     }
//! }
//! ```
//!
//! ```
//! use keyvalues::{parse, Item};
//!
//! let document = parse(br#""sizes" { "small" "1" "small" "2" }"#, false).ok().unwrap();
//! let Some(Item::Block(sizes)) = document.root().get(b"sizes") else { panic!() };
//!
//! // A key may stand twice in a block, and both are kept.
//! assert_eq!(sizes.into_iter().count(), 2);
//! assert!(matches!(sizes.get(b"SMALL"), Some(Item::Text(b"1"))));
//! ```
//!
//! How it works: `tokens` cuts the text into strings and braces, one byte at a time. `parse` hands those to a [`Builder`], which
//! keeps all keys in one flat list, where a block says how many of the next entries are inside it. So nothing here calls itself, and
//! no depth of blocks overflows the stack. `specs/` says what each function returns, and `lemmas/` proves that what `parse` reads,
//! `write` writes so that `parse` reads the same.

mod block;
mod document;
mod tokens;
mod writing;

pub use block::{Block, Item, Items};
pub use document::{parse, Builder, Document};
pub use tokens::Error;
