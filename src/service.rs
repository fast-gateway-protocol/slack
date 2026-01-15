//! FGP service implementation for Slack.
//!
//! # CHANGELOG (recent first, max 5 entries)
//! 01/14/2026 - Implemented full Slack service dispatch (Claude)
//! 01/14/2026 - Initial implementation (Claude)

use anyhow::Result;
use fgp_daemon::service::{HealthStatus, MethodInfo, ParamInfo};
use fgp_daemon::FgpService;
use serde_json::Value;
use std::collections::HashMap;
use std::sync::Arc;
use tokio::runtime::Runtime;

use crate::api::SlackClient;

/// FGP service for Slack operations.
pub struct SlackService {
    client: Arc<SlackClient>,
    runtime: Runtime,
}

impl SlackService {
    /// Create a new SlackService.
    ///
    /// Token is resolved from:
    /// 1. Explicit token parameter
    /// 2. SLACK_TOKEN environment variable
    pub fn new(token: Option<String>) -> Result<Self> {
        let client = SlackClient::new(token)?;
        let runtime = Runtime::new()?;

        Ok(Self {
            client: Arc::new(client),
            runtime,
        })
    }

    // ========================================================================
    // Parameter helpers
    // ========================================================================

    fn get_str<'a>(params: &'a HashMap<String, Value>, key: &str) -> Option<&'a str> {
        params.get(key).and_then(|v| v.as_str())
    }

    fn get_i32(params: &HashMap<String, Value>, key: &str, default: i32) -> i32 {
        params
            .get(key)
            .and_then(|v| v.as_i64())
            .map(|v| v as i32)
            .unwrap_or(default)
    }

    fn get_bool(params: &HashMap<String, Value>, key: &str, default: bool) -> bool {
        params
            .get(key)
            .and_then(|v| v.as_bool())
            .unwrap_or(default)
    }

    // ========================================================================
    // Auth / Health
    // ========================================================================

    fn health(&self) -> Result<Value> {
        let client = self.client.clone();
        let result = self.runtime.block_on(async move { client.auth_test().await });

        match result {
            Ok(auth) => Ok(serde_json::json!({
                "status": "healthy",
                "api_connected": true,
                "version": env!("CARGO_PKG_VERSION"),
                "team": auth.team,
                "user": auth.user,
            })),
            Err(e) => Ok(serde_json::json!({
                "status": "unhealthy",
                "api_connected": false,
                "version": env!("CARGO_PKG_VERSION"),
                "error": e.to_string(),
            })),
        }
    }

    fn auth_test(&self) -> Result<Value> {
        let client = self.client.clone();
        let auth = self.runtime.block_on(async move { client.auth_test().await })?;

        Ok(serde_json::json!({
            "url": auth.url,
            "team": auth.team,
            "user": auth.user,
            "team_id": auth.team_id,
            "user_id": auth.user_id,
            "bot_id": auth.bot_id,
        }))
    }

    // ========================================================================
    // Conversations (Channels)
    // ========================================================================

    fn conversations_list(&self, params: HashMap<String, Value>) -> Result<Value> {
        let types = Self::get_str(&params, "types");
        let limit = params
            .get("limit")
            .and_then(|v| v.as_i64())
            .map(|v| v as i32);
        let cursor = Self::get_str(&params, "cursor");
        let exclude_archived = Self::get_bool(&params, "exclude_archived", true);

        let client = self.client.clone();
        let types = types.map(|s| s.to_string());
        let cursor = cursor.map(|s| s.to_string());

        let (channels, next_cursor) = self.runtime.block_on(async move {
            client
                .conversations_list(
                    types.as_deref(),
                    limit,
                    cursor.as_deref(),
                    exclude_archived,
                )
                .await
        })?;

        Ok(serde_json::json!({
            "channels": channels,
            "count": channels.len(),
            "next_cursor": next_cursor,
        }))
    }

    fn conversations_info(&self, params: HashMap<String, Value>) -> Result<Value> {
        let channel = Self::get_str(&params, "channel")
            .ok_or_else(|| anyhow::anyhow!("Missing required parameter: channel"))?;

        let client = self.client.clone();
        let channel = channel.to_string();

        let info = self
            .runtime
            .block_on(async move { client.conversations_info(&channel).await })?;

        Ok(serde_json::json!(info))
    }

    fn conversations_members(&self, params: HashMap<String, Value>) -> Result<Value> {
        let channel = Self::get_str(&params, "channel")
            .ok_or_else(|| anyhow::anyhow!("Missing required parameter: channel"))?;
        let limit = params
            .get("limit")
            .and_then(|v| v.as_i64())
            .map(|v| v as i32);
        let cursor = Self::get_str(&params, "cursor");

        let client = self.client.clone();
        let channel = channel.to_string();
        let cursor = cursor.map(|s| s.to_string());

        let (members, next_cursor) = self.runtime.block_on(async move {
            client
                .conversations_members(&channel, limit, cursor.as_deref())
                .await
        })?;

        Ok(serde_json::json!({
            "members": members,
            "count": members.len(),
            "next_cursor": next_cursor,
        }))
    }

    fn conversations_history(&self, params: HashMap<String, Value>) -> Result<Value> {
        let channel = Self::get_str(&params, "channel")
            .ok_or_else(|| anyhow::anyhow!("Missing required parameter: channel"))?;
        let limit = params
            .get("limit")
            .and_then(|v| v.as_i64())
            .map(|v| v as i32);
        let cursor = Self::get_str(&params, "cursor");
        let oldest = Self::get_str(&params, "oldest");
        let latest = Self::get_str(&params, "latest");
        let inclusive = Self::get_bool(&params, "inclusive", false);

        let client = self.client.clone();
        let channel = channel.to_string();
        let cursor = cursor.map(|s| s.to_string());
        let oldest = oldest.map(|s| s.to_string());
        let latest = latest.map(|s| s.to_string());

        let (messages, has_more, next_cursor) = self.runtime.block_on(async move {
            client
                .conversations_history(
                    &channel,
                    limit,
                    cursor.as_deref(),
                    oldest.as_deref(),
                    latest.as_deref(),
                    inclusive,
                )
                .await
        })?;

        Ok(serde_json::json!({
            "messages": messages,
            "count": messages.len(),
            "has_more": has_more,
            "next_cursor": next_cursor,
        }))
    }

    // ========================================================================
    // Chat (Messages)
    // ========================================================================

    fn chat_post_message(&self, params: HashMap<String, Value>) -> Result<Value> {
        let channel = Self::get_str(&params, "channel")
            .ok_or_else(|| anyhow::anyhow!("Missing required parameter: channel"))?;
        let text = Self::get_str(&params, "text")
            .ok_or_else(|| anyhow::anyhow!("Missing required parameter: text"))?;
        let thread_ts = Self::get_str(&params, "thread_ts");
        let reply_broadcast = Self::get_bool(&params, "reply_broadcast", false);

        let client = self.client.clone();
        let channel = channel.to_string();
        let text = text.to_string();
        let thread_ts = thread_ts.map(|s| s.to_string());

        let result = self.runtime.block_on(async move {
            client
                .chat_post_message(&channel, &text, thread_ts.as_deref(), reply_broadcast)
                .await
        })?;

        Ok(serde_json::json!({
            "ok": true,
            "channel": result.channel,
            "ts": result.ts,
            "message": result.message,
        }))
    }

    fn chat_update(&self, params: HashMap<String, Value>) -> Result<Value> {
        let channel = Self::get_str(&params, "channel")
            .ok_or_else(|| anyhow::anyhow!("Missing required parameter: channel"))?;
        let ts = Self::get_str(&params, "ts")
            .ok_or_else(|| anyhow::anyhow!("Missing required parameter: ts"))?;
        let text = Self::get_str(&params, "text")
            .ok_or_else(|| anyhow::anyhow!("Missing required parameter: text"))?;

        let client = self.client.clone();
        let channel = channel.to_string();
        let ts = ts.to_string();
        let text = text.to_string();

        let result = self.runtime.block_on(async move {
            client.chat_update(&channel, &ts, &text).await
        })?;

        Ok(serde_json::json!({
            "ok": true,
            "channel": result.channel,
            "ts": result.ts,
            "text": result.text,
        }))
    }

    fn chat_delete(&self, params: HashMap<String, Value>) -> Result<Value> {
        let channel = Self::get_str(&params, "channel")
            .ok_or_else(|| anyhow::anyhow!("Missing required parameter: channel"))?;
        let ts = Self::get_str(&params, "ts")
            .ok_or_else(|| anyhow::anyhow!("Missing required parameter: ts"))?;

        let client = self.client.clone();
        let channel = channel.to_string();
        let ts = ts.to_string();

        let result = self
            .runtime
            .block_on(async move { client.chat_delete(&channel, &ts).await })?;

        Ok(serde_json::json!({
            "ok": true,
            "channel": result.channel,
            "ts": result.ts,
        }))
    }

    // ========================================================================
    // Users
    // ========================================================================

    fn users_list(&self, params: HashMap<String, Value>) -> Result<Value> {
        let limit = params
            .get("limit")
            .and_then(|v| v.as_i64())
            .map(|v| v as i32);
        let cursor = Self::get_str(&params, "cursor");

        let client = self.client.clone();
        let cursor = cursor.map(|s| s.to_string());

        let (users, next_cursor) = self.runtime.block_on(async move {
            client.users_list(limit, cursor.as_deref()).await
        })?;

        Ok(serde_json::json!({
            "users": users,
            "count": users.len(),
            "next_cursor": next_cursor,
        }))
    }

    fn users_info(&self, params: HashMap<String, Value>) -> Result<Value> {
        let user = Self::get_str(&params, "user")
            .ok_or_else(|| anyhow::anyhow!("Missing required parameter: user"))?;

        let client = self.client.clone();
        let user = user.to_string();

        let info = self
            .runtime
            .block_on(async move { client.users_info(&user).await })?;

        Ok(serde_json::json!(info))
    }

    // ========================================================================
    // Reactions
    // ========================================================================

    fn reactions_add(&self, params: HashMap<String, Value>) -> Result<Value> {
        let channel = Self::get_str(&params, "channel")
            .ok_or_else(|| anyhow::anyhow!("Missing required parameter: channel"))?;
        let timestamp = Self::get_str(&params, "timestamp")
            .ok_or_else(|| anyhow::anyhow!("Missing required parameter: timestamp"))?;
        let name = Self::get_str(&params, "name")
            .ok_or_else(|| anyhow::anyhow!("Missing required parameter: name"))?;

        let client = self.client.clone();
        let channel = channel.to_string();
        let timestamp = timestamp.to_string();
        let name = name.to_string();

        self.runtime.block_on(async move {
            client.reactions_add(&channel, &timestamp, &name).await
        })?;

        Ok(serde_json::json!({
            "ok": true,
        }))
    }

    fn reactions_remove(&self, params: HashMap<String, Value>) -> Result<Value> {
        let channel = Self::get_str(&params, "channel")
            .ok_or_else(|| anyhow::anyhow!("Missing required parameter: channel"))?;
        let timestamp = Self::get_str(&params, "timestamp")
            .ok_or_else(|| anyhow::anyhow!("Missing required parameter: timestamp"))?;
        let name = Self::get_str(&params, "name")
            .ok_or_else(|| anyhow::anyhow!("Missing required parameter: name"))?;

        let client = self.client.clone();
        let channel = channel.to_string();
        let timestamp = timestamp.to_string();
        let name = name.to_string();

        self.runtime.block_on(async move {
            client.reactions_remove(&channel, &timestamp, &name).await
        })?;

        Ok(serde_json::json!({
            "ok": true,
        }))
    }

    fn reactions_get(&self, params: HashMap<String, Value>) -> Result<Value> {
        let channel = Self::get_str(&params, "channel")
            .ok_or_else(|| anyhow::anyhow!("Missing required parameter: channel"))?;
        let timestamp = Self::get_str(&params, "timestamp")
            .ok_or_else(|| anyhow::anyhow!("Missing required parameter: timestamp"))?;

        let client = self.client.clone();
        let channel = channel.to_string();
        let timestamp = timestamp.to_string();

        let message = self.runtime.block_on(async move {
            client.reactions_get(&channel, &timestamp).await
        })?;

        Ok(serde_json::json!(message))
    }

    // ========================================================================
    // Search
    // ========================================================================

    fn search_messages(&self, params: HashMap<String, Value>) -> Result<Value> {
        let query = Self::get_str(&params, "query")
            .ok_or_else(|| anyhow::anyhow!("Missing required parameter: query"))?;
        let count = params
            .get("count")
            .and_then(|v| v.as_i64())
            .map(|v| v as i32);
        let sort = Self::get_str(&params, "sort");
        let sort_dir = Self::get_str(&params, "sort_dir");

        let client = self.client.clone();
        let query = query.to_string();
        let sort = sort.map(|s| s.to_string());
        let sort_dir = sort_dir.map(|s| s.to_string());

        let result = self.runtime.block_on(async move {
            client
                .search_messages(&query, count, sort.as_deref(), sort_dir.as_deref())
                .await
        })?;

        Ok(serde_json::json!({
            "total": result.messages.total,
            "matches": result.messages.matches,
        }))
    }

    fn search_files(&self, params: HashMap<String, Value>) -> Result<Value> {
        let query = Self::get_str(&params, "query")
            .ok_or_else(|| anyhow::anyhow!("Missing required parameter: query"))?;
        let count = params
            .get("count")
            .and_then(|v| v.as_i64())
            .map(|v| v as i32);
        let sort = Self::get_str(&params, "sort");
        let sort_dir = Self::get_str(&params, "sort_dir");

        let client = self.client.clone();
        let query = query.to_string();
        let sort = sort.map(|s| s.to_string());
        let sort_dir = sort_dir.map(|s| s.to_string());

        let result = self.runtime.block_on(async move {
            client
                .search_files(&query, count, sort.as_deref(), sort_dir.as_deref())
                .await
        })?;

        Ok(serde_json::json!({
            "total": result.files.total,
            "matches": result.files.matches,
        }))
    }

    // ========================================================================
    // Files
    // ========================================================================

    fn files_list(&self, params: HashMap<String, Value>) -> Result<Value> {
        let channel = Self::get_str(&params, "channel");
        let user = Self::get_str(&params, "user");
        let count = params
            .get("count")
            .and_then(|v| v.as_i64())
            .map(|v| v as i32);

        let client = self.client.clone();
        let channel = channel.map(|s| s.to_string());
        let user = user.map(|s| s.to_string());

        let files = self.runtime.block_on(async move {
            client
                .files_list(channel.as_deref(), user.as_deref(), count)
                .await
        })?;

        Ok(serde_json::json!({
            "files": files,
            "count": files.len(),
        }))
    }
}

impl FgpService for SlackService {
    fn name(&self) -> &str {
        "slack"
    }

    fn version(&self) -> &str {
        env!("CARGO_PKG_VERSION")
    }

    fn dispatch(&self, method: &str, params: HashMap<String, Value>) -> Result<Value> {
        match method {
            // Health / Auth
            "health" => self.health(),
            "auth.test" | "slack.auth_test" => self.auth_test(),

            // Conversations (Channels)
            "conversations.list" | "slack.conversations_list" | "channels" => {
                self.conversations_list(params)
            }
            "conversations.info" | "slack.conversations_info" => self.conversations_info(params),
            "conversations.members" | "slack.conversations_members" => {
                self.conversations_members(params)
            }
            "conversations.history" | "slack.conversations_history" | "history" => {
                self.conversations_history(params)
            }

            // Chat (Messages)
            "chat.postMessage" | "slack.post_message" | "send" => self.chat_post_message(params),
            "chat.update" | "slack.update_message" => self.chat_update(params),
            "chat.delete" | "slack.delete_message" => self.chat_delete(params),

            // Users
            "users.list" | "slack.users_list" | "users" => self.users_list(params),
            "users.info" | "slack.users_info" | "user" => self.users_info(params),

            // Reactions
            "reactions.add" | "slack.reactions_add" | "react" => self.reactions_add(params),
            "reactions.remove" | "slack.reactions_remove" | "unreact" => {
                self.reactions_remove(params)
            }
            "reactions.get" | "slack.reactions_get" => self.reactions_get(params),

            // Search
            "search.messages" | "slack.search_messages" | "search" => self.search_messages(params),
            "search.files" | "slack.search_files" => self.search_files(params),

            // Files
            "files.list" | "slack.files_list" | "files" => self.files_list(params),

            _ => anyhow::bail!("Unknown method: {}", method),
        }
    }

    fn method_list(&self) -> Vec<MethodInfo> {
        vec![
            // Auth
            MethodInfo {
                name: "slack.auth_test".into(),
                description: "Test authentication and get user/team info".into(),
                params: vec![],
            },
            // Conversations
            MethodInfo {
                name: "slack.conversations_list".into(),
                description: "List conversations (channels, DMs, groups)".into(),
                params: vec![
                    ParamInfo {
                        name: "types".into(),
                        param_type: "string".into(),
                        required: false,
                        default: Some(serde_json::json!("public_channel,private_channel")),
                    },
                    ParamInfo {
                        name: "limit".into(),
                        param_type: "integer".into(),
                        required: false,
                        default: Some(serde_json::json!(100)),
                    },
                    ParamInfo {
                        name: "cursor".into(),
                        param_type: "string".into(),
                        required: false,
                        default: None,
                    },
                    ParamInfo {
                        name: "exclude_archived".into(),
                        param_type: "boolean".into(),
                        required: false,
                        default: Some(serde_json::json!(true)),
                    },
                ],
            },
            MethodInfo {
                name: "slack.conversations_info".into(),
                description: "Get info about a conversation".into(),
                params: vec![ParamInfo {
                    name: "channel".into(),
                    param_type: "string".into(),
                    required: true,
                    default: None,
                }],
            },
            MethodInfo {
                name: "slack.conversations_members".into(),
                description: "Get members of a conversation".into(),
                params: vec![
                    ParamInfo {
                        name: "channel".into(),
                        param_type: "string".into(),
                        required: true,
                        default: None,
                    },
                    ParamInfo {
                        name: "limit".into(),
                        param_type: "integer".into(),
                        required: false,
                        default: Some(serde_json::json!(100)),
                    },
                ],
            },
            MethodInfo {
                name: "slack.conversations_history".into(),
                description: "Get message history from a conversation".into(),
                params: vec![
                    ParamInfo {
                        name: "channel".into(),
                        param_type: "string".into(),
                        required: true,
                        default: None,
                    },
                    ParamInfo {
                        name: "limit".into(),
                        param_type: "integer".into(),
                        required: false,
                        default: Some(serde_json::json!(100)),
                    },
                    ParamInfo {
                        name: "oldest".into(),
                        param_type: "string".into(),
                        required: false,
                        default: None,
                    },
                    ParamInfo {
                        name: "latest".into(),
                        param_type: "string".into(),
                        required: false,
                        default: None,
                    },
                ],
            },
            // Chat
            MethodInfo {
                name: "slack.post_message".into(),
                description: "Post a message to a channel".into(),
                params: vec![
                    ParamInfo {
                        name: "channel".into(),
                        param_type: "string".into(),
                        required: true,
                        default: None,
                    },
                    ParamInfo {
                        name: "text".into(),
                        param_type: "string".into(),
                        required: true,
                        default: None,
                    },
                    ParamInfo {
                        name: "thread_ts".into(),
                        param_type: "string".into(),
                        required: false,
                        default: None,
                    },
                    ParamInfo {
                        name: "reply_broadcast".into(),
                        param_type: "boolean".into(),
                        required: false,
                        default: Some(serde_json::json!(false)),
                    },
                ],
            },
            MethodInfo {
                name: "slack.update_message".into(),
                description: "Update a message".into(),
                params: vec![
                    ParamInfo {
                        name: "channel".into(),
                        param_type: "string".into(),
                        required: true,
                        default: None,
                    },
                    ParamInfo {
                        name: "ts".into(),
                        param_type: "string".into(),
                        required: true,
                        default: None,
                    },
                    ParamInfo {
                        name: "text".into(),
                        param_type: "string".into(),
                        required: true,
                        default: None,
                    },
                ],
            },
            MethodInfo {
                name: "slack.delete_message".into(),
                description: "Delete a message".into(),
                params: vec![
                    ParamInfo {
                        name: "channel".into(),
                        param_type: "string".into(),
                        required: true,
                        default: None,
                    },
                    ParamInfo {
                        name: "ts".into(),
                        param_type: "string".into(),
                        required: true,
                        default: None,
                    },
                ],
            },
            // Users
            MethodInfo {
                name: "slack.users_list".into(),
                description: "List users in the workspace".into(),
                params: vec![
                    ParamInfo {
                        name: "limit".into(),
                        param_type: "integer".into(),
                        required: false,
                        default: Some(serde_json::json!(100)),
                    },
                    ParamInfo {
                        name: "cursor".into(),
                        param_type: "string".into(),
                        required: false,
                        default: None,
                    },
                ],
            },
            MethodInfo {
                name: "slack.users_info".into(),
                description: "Get info about a user".into(),
                params: vec![ParamInfo {
                    name: "user".into(),
                    param_type: "string".into(),
                    required: true,
                    default: None,
                }],
            },
            // Reactions
            MethodInfo {
                name: "slack.reactions_add".into(),
                description: "Add a reaction to a message".into(),
                params: vec![
                    ParamInfo {
                        name: "channel".into(),
                        param_type: "string".into(),
                        required: true,
                        default: None,
                    },
                    ParamInfo {
                        name: "timestamp".into(),
                        param_type: "string".into(),
                        required: true,
                        default: None,
                    },
                    ParamInfo {
                        name: "name".into(),
                        param_type: "string".into(),
                        required: true,
                        default: None,
                    },
                ],
            },
            MethodInfo {
                name: "slack.reactions_remove".into(),
                description: "Remove a reaction from a message".into(),
                params: vec![
                    ParamInfo {
                        name: "channel".into(),
                        param_type: "string".into(),
                        required: true,
                        default: None,
                    },
                    ParamInfo {
                        name: "timestamp".into(),
                        param_type: "string".into(),
                        required: true,
                        default: None,
                    },
                    ParamInfo {
                        name: "name".into(),
                        param_type: "string".into(),
                        required: true,
                        default: None,
                    },
                ],
            },
            MethodInfo {
                name: "slack.reactions_get".into(),
                description: "Get reactions for a message".into(),
                params: vec![
                    ParamInfo {
                        name: "channel".into(),
                        param_type: "string".into(),
                        required: true,
                        default: None,
                    },
                    ParamInfo {
                        name: "timestamp".into(),
                        param_type: "string".into(),
                        required: true,
                        default: None,
                    },
                ],
            },
            // Search
            MethodInfo {
                name: "slack.search_messages".into(),
                description: "Search for messages".into(),
                params: vec![
                    ParamInfo {
                        name: "query".into(),
                        param_type: "string".into(),
                        required: true,
                        default: None,
                    },
                    ParamInfo {
                        name: "count".into(),
                        param_type: "integer".into(),
                        required: false,
                        default: Some(serde_json::json!(20)),
                    },
                    ParamInfo {
                        name: "sort".into(),
                        param_type: "string".into(),
                        required: false,
                        default: None,
                    },
                    ParamInfo {
                        name: "sort_dir".into(),
                        param_type: "string".into(),
                        required: false,
                        default: None,
                    },
                ],
            },
            MethodInfo {
                name: "slack.search_files".into(),
                description: "Search for files".into(),
                params: vec![
                    ParamInfo {
                        name: "query".into(),
                        param_type: "string".into(),
                        required: true,
                        default: None,
                    },
                    ParamInfo {
                        name: "count".into(),
                        param_type: "integer".into(),
                        required: false,
                        default: Some(serde_json::json!(20)),
                    },
                ],
            },
            // Files
            MethodInfo {
                name: "slack.files_list".into(),
                description: "List files".into(),
                params: vec![
                    ParamInfo {
                        name: "channel".into(),
                        param_type: "string".into(),
                        required: false,
                        default: None,
                    },
                    ParamInfo {
                        name: "user".into(),
                        param_type: "string".into(),
                        required: false,
                        default: None,
                    },
                    ParamInfo {
                        name: "count".into(),
                        param_type: "integer".into(),
                        required: false,
                        default: Some(serde_json::json!(100)),
                    },
                ],
            },
        ]
    }

    fn on_start(&self) -> Result<()> {
        tracing::info!("SlackService starting, verifying API connection...");
        let client = self.client.clone();
        self.runtime.block_on(async move {
            match client.auth_test().await {
                Ok(auth) => {
                    tracing::info!(
                        "Connected to Slack: team={}, user={}",
                        auth.team,
                        auth.user
                    );
                    Ok(())
                }
                Err(e) => {
                    tracing::error!("Failed to connect to Slack API: {}", e);
                    Err(e)
                }
            }
        })
    }

    fn on_stop(&self) -> Result<()> {
        tracing::info!("SlackService stopping");
        Ok(())
    }

    fn health_check(&self) -> HashMap<String, HealthStatus> {
        let mut checks = HashMap::new();

        let client = self.client.clone();
        let start = std::time::Instant::now();
        let result = self.runtime.block_on(async move { client.ping().await });

        let latency = start.elapsed().as_secs_f64() * 1000.0;

        match result {
            Ok(true) => {
                checks.insert(
                    "slack_api".into(),
                    HealthStatus::healthy_with_latency(latency),
                );
            }
            Ok(false) => {
                checks.insert(
                    "slack_api".into(),
                    HealthStatus::unhealthy("API returned false"),
                );
            }
            Err(e) => {
                checks.insert(
                    "slack_api".into(),
                    HealthStatus::unhealthy(e.to_string()),
                );
            }
        }

        checks
    }
}
