#![forbid(unsafe_code)]
//! Shared value types, bounded accounting and cooperative cancellation.
//!
//! A rejected charge preserves the previous balance.
//!
//! ```
//! use foundation::prelude::{FoundationError, Limit, Usage};
//!
//! let mut usage = Usage::new(Limit::inclusive(10), 3)?;
//! usage.charge(5)?;
//! assert_eq!(usage.charge(3), Err(FoundationError::LimitExceeded));
//! assert_eq!(usage.remaining(), 2);
//! # Ok::<(), FoundationError>(())
//! ```
//!
//! Distinct quantity units cannot be added together.
//!
//! ```compile_fail,E0308
//! use foundation::types::quantity::Quantity;
//! struct Bytes;
//! struct Tokens;
//! let bytes = Quantity::<Bytes>::new(4);
//! let _ = bytes.checked_add(Quantity::<Tokens>::new(3));
//! ```

pub mod cancellation;
pub mod contracts;
pub mod error;
pub mod identity;
pub mod limits;
pub mod prelude;
pub mod provenance;
pub mod result;
pub mod types;
pub mod validation;
