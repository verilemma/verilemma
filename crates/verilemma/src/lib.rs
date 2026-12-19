//! Plan verification in a Rust application without starting Cargo or a solver.
//!
//! A plan selects obligations. Only a trusted collector can supply observations.
//!
//! ```
//! let project = verilemma::parse(r#"
//! schema_version = 1
//! [profiles.ci]
//! require = ["QUEUE-01"]
//! [[properties]]
//! id = "QUEUE-01"
//! package = "bounded-queue"
//! item = "bounded_queue::push"
//! claim = "A full queue rejects insertion"
//! backend = "kani"
//! entry = "proofs::full_queue"
//! bounds = { unwind = 8 }
//! "#).unwrap();
//! let mut plan = project.plan("ci").unwrap();
//! assert_eq!(plan.next().unwrap().id, "QUEUE-01");
//! assert!(plan.next().is_none());
//! assert!(project.plan("unknown").is_err());
//! ```
pub mod backend;
pub mod config;
pub mod core;
pub mod evidence;
#[cfg(feature = "execution")]
pub mod executor;
pub mod kani;
pub mod policy;
#[cfg(feature = "execution")]
pub mod workspace;

pub use config::{Error as ManifestError, contracts, parse};
pub use core::{Backend, Property, Registry, settings};

mod replay;
pub use replay::{Replay, ReplayError};
