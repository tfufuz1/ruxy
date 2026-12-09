//! Reine Textalgorithmen (Schicht E1).
//!
//! Dieses Crate führt keine Ein-/Ausgabe, keinen Zugriff auf Zeit oder Zufall
//! und kein Netzwerk aus. Die Prüfung erfolgt in `xtask check-forbidden-apis`.

pub mod chips;
pub mod segment;
pub mod stats;
pub mod swap;

pub use chips::{Chip, ChipOptions, frequent_words};
pub use segment::{Word, words};
pub use stats::{Stats, stats};
pub use swap::swap_words;
