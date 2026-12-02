pub mod error;
pub mod prelude;
pub mod registry;
pub mod viz;

include!(concat!(env!("OUT_DIR"), "/days.rs"));
