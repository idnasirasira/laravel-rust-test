//! Journaling use cases: notebooks, entries, filtering, statistics, and ownership checks.
//!
//! Split by concern. Everything is re-exported here, so callers keep using
//! `services::journal::<item>` regardless of which submodule defines it.

mod entries;
mod normalize;
mod notebooks;
mod types;

pub use entries::*;
pub use normalize::*;
pub use notebooks::*;
pub use types::*;
