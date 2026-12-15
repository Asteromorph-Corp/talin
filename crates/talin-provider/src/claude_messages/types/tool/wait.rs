use serde::{Deserialize, Serialize};
use serde_with::skip_serializing_none;

use crate::claude_messages::types::CacheControlEphemeral;
use crate::utils::fixed_value;

/// The tool that the model calls when it has nothing to do until a running tool call has a result.
///
/// Declare it from the first request of a conversation, so that `tools` does not change midway. A
/// request must declare it once `messages` holds a `tool_result` whose `status` is `running`, or a
/// later result for the same call.
///
/// The API does not wait. After a `wait` call, send your next request when a result is ready, or
/// when any `timeout_seconds` in the `wait` call's input or your `max_wait_seconds` has passed. In
/// that request, answer the `wait` call with a `tool_result` of its own, and send each ready result
/// as a `tool_result` with the `tool_use_id` of the call that it belongs to.
#[skip_serializing_none]
#[cfg_attr(test, derive(utoipa::ToSchema))]
#[derive(Serialize, Deserialize, Debug, Default, Clone)]
pub struct WaitTool20261101 {
    /// Name of the tool.
    ///
    /// This is how the tool will be called by the model and in `tool_use` blocks.
    pub name: WaitToolName,

    /// The longest that one wait may last, in seconds. The model is told this limit. The API does
    /// not enforce it, so your code must end the wait.
    ///
    /// minimum: 1, maximum: 86400
    #[cfg_attr(test, schema(schema_with = crate::claude_messages::spec::schema::number_schema))]
    pub max_wait_seconds: Option<u64>,

    /// Create a cache control breakpoint at this content block.
    pub cache_control: Option<CacheControlEphemeral>,
}

fixed_value!(WaitToolName::Wait);

impl WaitTool20261101 {
    /// Create a new [`WaitTool20261101`].
    pub fn new() -> Self {
        Self::default()
    }

    /// Set the [`max_wait_seconds`](Self::max_wait_seconds) for the tool.
    pub fn with_max_wait_seconds(mut self, max_wait_seconds: u64) -> Self {
        self.max_wait_seconds = Some(max_wait_seconds);
        self
    }

    /// Sets the [`cache_control`](Self::cache_control) breakpoint for this content block.
    pub fn with_cache_control(mut self, cache_control: CacheControlEphemeral) -> Self {
        self.cache_control = Some(cache_control);
        self
    }
}
