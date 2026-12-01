//! Environment implementations: the real world and a scripted test double.
//! Each implements every port, so one value serves as a graph's `E`.

mod clock;
mod embed;
mod index;
mod notes;
#[cfg(test)]
mod scripted;
mod system;

#[cfg(test)]
pub use scripted::{ScriptedEnv, hit, note};
pub use system::SystemEnv;
