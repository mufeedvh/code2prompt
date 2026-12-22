//! Public compression behavior, including builds without parser support.

mod configuration;
mod fixtures;

#[cfg(feature = "entity-map")]
mod declarations;
#[cfg(feature = "entity-map")]
mod formatting;
#[cfg(feature = "entity-map")]
mod output;
#[cfg(feature = "entity-map")]
mod signatures;
