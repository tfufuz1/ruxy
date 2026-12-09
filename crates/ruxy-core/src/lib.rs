//! Grundtypen von ruxy (Schicht E0).
//!
//! Dieses Crate darf von keinem anderen internen Crate abhängen. Es enthält
//! nur reine Datentypen und kleine Hilfen ohne Ein-/Ausgabe.

pub mod cancel;
pub mod clock;
pub mod doc;
pub mod error;
pub mod id;
pub mod kind;
pub mod limits;

pub use cancel::CancelToken;
pub use clock::{Clock, FixedClock, SystemClock};
pub use doc::Doc;
pub use error::{ErrorCode, RuxyError};
pub use id::{FolderId, ItemId, VersionId};
pub use kind::Kind;
pub use limits::Limits;
