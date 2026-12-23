//! Team Fortress 2's `items_game.txt` as types: items with their prefabs worked out, effects, attributes, strange scores and their
//! ranks, qualities, and the names in the game's text files.
//!
//! The crate holds none of the game's data. It reads the files that come with the game, which
//! [`keyvalues`](https://github.com/joekiller/rattle-extras) has cut into keys.
//!
//! ```
//! use tf2_schema::Schema;
//!
//! // An item lies on the prefabs that it names, and those may name more.
//! let file = br##"
//! "items_game"
//! {
//!     "prefabs"
//!     {
//!         "weapon" { "item_quality" "unique"  "capabilities" { "nameable" "1"  "paintable" "0" } }
//!         "bat"    { "prefab" "weapon"  "item_slot" "melee" }
//!     }
//!     "items"
//!     {
//!         "9000"   { "prefab" "bat"  "item_name" "#Example_Bat"  "capabilities" { "paintable" "1" } }
//!     }
//! }"##;
//! let document = keyvalues::parse(file, false).ok().unwrap();
//! let schema = Schema::read(&document).ok().unwrap();
//! let bat = schema.item(9000).ok().unwrap().unwrap();
//!
//! assert_eq!(bat.text(b"item_name"), Some(&b"#Example_Bat"[..]));
//! assert_eq!(bat.text(b"item_quality"), Some(&b"unique"[..]));
//! // Blocks are put together key by key, and the item's own keys win.
//! assert!(bat.can(b"nameable") && bat.can(b"paintable"));
//! assert!(schema.item(9001).ok().unwrap().is_none());
//! ```
//!
//! # How it works
//!
//! 1. `keyvalues::parse` cuts the file into one flat list of keys. Everything here borrows from it, and no text is copied.
//! 2. [`Schema::read`] finds the numbered blocks of `items`, and the block of `prefabs`.
//! 3. [`Schema::item`] collects the blocks that an item is made of: its own, then those of each prefab that it names, and of theirs. It
//!    turns them around, so that the item's own block lies on top, and gives them as a [`Merged`].
//! 4. [`Merged`] is read like one block. Each look for a key goes through the blocks from the bottom to the top. A text replaces the text
//!    below it, and a block lies on the block below it.
//! 5. The other sections have no prefabs, so [`Schema::effects`] and the like read them straight from the file.
//! 6. The names stand in other files, in UTF-16. [`utf8`] turns those into UTF-8, and [`Texts`] finds a name in them.
//!
//! `specs/` says what each function returns, in terms of the keys in the file. `lemmas/` proves that this is what the game means by it: that
//! an item's own keys win over its prefabs' keys, and that an item is refused just if its prefabs go in a circle.

mod merged;
mod numbers;
mod schema;
mod sections;
mod tables;
#[cfg(test)]
mod tests;
mod texts;

pub use merged::{Found, Merged};
pub use numbers::whole_number;
pub use schema::{Error, Item, Schema};
pub use sections::{Attribute, Effect, EffectKind, Level, Levels, Row, ScoreType};
pub use tables::{differences, same_bytes, Difference};
pub use texts::{utf8, Texts};
