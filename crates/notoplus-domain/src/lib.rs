pub mod attachments;
pub mod dedup;
pub mod error;
pub mod filters;
pub mod habits_ops;
pub mod i18n;
pub mod lunar;
pub mod models;
pub mod nlp_parser;
pub mod recurrence;
pub mod tasks_analytics;
pub mod tasks_ops;

#[cfg(test)]
mod unit_tests;

pub use error::{DomainError, DomainResult};
