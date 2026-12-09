//! Aktions-Engine (Schicht E1): Trait, Parameter, Registry und die ersten Aktionen.
//!
//! Aktionen sind zustandslos. Sie greifen nur über [`Ctx`] auf Abbruch, Uhr und Grenzen zu.
//! Speicher, Netzwerk und Dateisystem sind ihnen verwehrt (FR-ENG-004, FR-ACT-008).
//! Die Einhaltung prüft `cargo xtask check-forbidden-apis`.

mod action;
mod params;
mod registry;
mod replace;
mod split;

pub use action::{Action, ActionMeta, Category, Ctx, Input, Output, Preview};
pub use params::{ParamField, ParamKind, ParamSchema, Params};
pub use registry::{Registry, builtin_actions};
pub use replace::ReplaceSwap;
pub use split::SplitLines;
