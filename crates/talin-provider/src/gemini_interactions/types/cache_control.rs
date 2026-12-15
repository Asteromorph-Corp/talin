use serde::{Deserialize, Serialize};
use serde_with::skip_serializing_none;

use crate::utils::string_enum;

/// Request-level prefix caching controls for a turn.
#[cfg_attr(test, derive(utoipa::ToSchema))]
#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(untagged)]
#[non_exhaustive]
pub enum CacheControl {
    /// Request-level prefix caching controls.
    RequestCacheControl(RequestCacheControl),
    /// Request-level prefix caching mode.
    Mode(CacheControlMode),
}

/// Request-level prefix caching controls.
#[skip_serializing_none]
#[cfg_attr(test, derive(utoipa::ToSchema))]
#[derive(Serialize, Deserialize, Debug, Clone)]
#[non_exhaustive]
pub struct RequestCacheControl {
    /// Request-level prefix caching mode.
    pub mode: CacheControlMode,
}

string_enum! {
    /// Request-level prefix caching mode.
    #[serde(rename_all = "snake_case")]
    pub enum CacheControlMode {
        /// Disables all cache writes for this turn while still allowing cached-read lookups.
        Off,
    }
}

impl RequestCacheControl {
    /// Creates a new `RequestCacheControl` with the given mode.
    pub fn new(mode: CacheControlMode) -> Self {
        Self { mode }
    }
}
