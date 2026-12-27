//! The only writer of `contents.status`.

mod checks;
mod errors;
mod transitions;

pub use checks::{Check, required_checks, save_checks, ticked_checks};
pub use errors::TransitionError;
pub use transitions::{Action, ActionKind, AvailableAction, available_actions, mode_lock, transition};
