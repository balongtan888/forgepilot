pub mod adapter;
pub mod audit;
pub mod consent;
pub mod errors;
pub mod models;
pub mod profile;
pub mod registry;

pub use adapter::{default_compatibility_check, glob_match, match_evidence, BaseAdapter};
pub use audit::AuditLog;
pub use consent::ConsentGuard;
pub use errors::{AdapterError, Result};
pub use models::*;
pub use profile::{load_profile, MatchRule, Profile};
pub use registry::{builtin_adapters, get_adapter, list_adapters, AdapterInfo, AdapterRegistry};
