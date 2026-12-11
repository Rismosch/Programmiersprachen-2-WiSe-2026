mod bidirectional_typing;
mod contraint_based_typing;
mod definitions;
mod error;
pub mod util;

pub use crate::definitions::Term;
pub use crate::definitions::Type;
pub use crate::error::TypeError;
pub use crate::error::TypeErrorKind;
