//! HTTP client for Slack Web API.
//!
//! # CHANGELOG (recent first, max 5 entries)
//! 01/14/2026 - Implemented full Slack API client (Claude)
//! 01/14/2026 - Initial implementation (Claude)

use anyhow::{bail, Context, Result};
use reqwest::Client;
use serde::de::DeserializeOwned;
use std::collections::HashMap;
use std::time::Duration;

use crate::models::*;

/// Base URL for the Slack Web API.
const BASE_URL: &str = "https://slack.com/api";

/// HTTP client for Slack operations.
pub struct SlackClient {
    client: Client,
    token: String,
}

impl SlackClient {
    /// Create a new SlackClient.
    ///
    /// Token resolution order:
    /// 1. Explicit token parameter
    /// 2. SLACK_TOKEN environment variable
    pub fn new(token: Option<String>) -> Result<Self> {
        let token = token
            .or_else(|| std::env::var("SLACK_TOKEN").ok())
            .ok_or_else(|| {
                anyhow::anyhow!(
                    "No API token found. Set SLACK_TOKEN environment variable or pass --token"
                )
            })?;

        let client = Client::builder()
            .pool_max_idle_per_host(5)
            .timeout(Duration::from_secs(30))
            .user_agent(format!("fgp-slack/{}", env!("CARGO_PKG_VERSION")))
            .build()
            .context("Failed to create HTTP client")?;

        Ok(Self { client, token })
    }

    /// Make a GET request to Slack API.
    async fn get<T: DeserializeOwned>(
        &self,
        method: &str,
        params: &[(&str, &str)],
    ) -> Result<T> {
        let url = format!("{}/{}", BASE_URL, method);
        let response: SlackResponse<T> = self
            .client
            .get(&url)
            .bearer_auth(&self.token)
            .query(params)
            .send()
            .await
            .context("Failed to make request")?
            .json()
            .await
            .context("Failed to parse response")?;

        if !response.ok {
            bail!(
                "Slack API error: {}",
                response.error.unwrap_or_else(|| "unknown".into())
            );
        }

        response
            .data
            .ok_or_else(|| anyhow::anyhow!("Missing response data"))
    }

    /// Make a POST request to Slack API (form-encoded).
    async fn post<T: DeserializeOwned>(
        &self,
        method: &str,
        params: HashMap<&str, &str>,
    ) -> Result<T> {
        let url = format!("{}/{}", BASE_URL, method);
        let response: SlackResponse<T> = self
            .client
            .post(&url)
            .bearer_auth(&self.token)
            .form(&params)
            .send()
            .await
            .context("Failed to make request")?
            .json()
            .await
            .context("Failed to parse response")?;

        if !response.ok {
            bail!(
                "Slack API error: {}",
                response.error.unwrap_or_else(|| "unknown".into())
            );
        }

        response
            .data
            .ok_or_else(|| anyhow::anyhow!("Missing response data"))
    }

    // ========================================================================
    // Auth / Health
    // ========================================================================

    /// Test authentication and get bot/user info.
    pub async fn auth_test(&self) -> Result<AuthTestData> {
        self.get("auth.test", &[]).await
    }

    /// Check API connectivity by calling auth.test.
    pub async fn ping(&self) -> Result<bool> {
        match self.auth_test().await {
            Ok(_) => Ok(true),
            Err(_) => Ok(false),
        }
    }

    // ========================================================================
    // Conversations (Channels)
    // ========================================================================

    /// List conversations (channels, DMs, groups).
    ///
    /// # Arguments
    /// * `types` - Comma-separated list: public_channel, private_channel, mpim, im
    /// * `limit` - Number of items to return (1-1000, default 100)
    /// * `cursor` - Pagination cursor
    /// * `exclude_archived` - Exclude archived channels
    pub async fn conversations_list(
        &self,
        types: Option<&str>,
        limit: Option<i32>,
        cursor: Option<&str>,
        exclude_archived: bool,
    ) -> Result<(Vec<Conversation>, Option<String>)> {
        let limit_str = limit.unwrap_or(100).to_string();
        let exclude_str = exclude_archived.to_string();

        let mut params: Vec<(&str, &str)> = vec![
            ("limit", &limit_str),
            ("exclude_archived", &exclude_str),
        ];

        if let Some(t) = types {
            params.push(("types", t));
        }
        if let Some(c) = cursor {
            params.push(("cursor", c));
        }

        let response: SlackResponse<ConversationsListData> = self
            .client
            .get(&format!("{}/conversations.list", BASE_URL))
            .bearer_auth(&self.token)
            .query(&params)
            .send()
            .await?
            .json()
            .await?;

        if !response.ok {
            bail!("Slack API error: {}", response.error.unwrap_or_default());
        }

        let data = response.data.unwrap_or(ConversationsListData { channels: vec![] });
        let next_cursor = response
            .response_metadata
            .and_then(|m| m.next_cursor)
            .filter(|c| !c.is_empty());

        Ok((data.channels, next_cursor))
    }

    /// Get conversation info by ID.
    pub async fn conversations_info(&self, channel: &str) -> Result<Conversation> {
        let data: ConversationInfoData = self
            .get("conversations.info", &[("channel", channel)])
            .await?;
        Ok(data.channel)
    }

    /// Get conversation members.
    pub async fn conversations_members(
        &self,
        channel: &str,
        limit: Option<i32>,
        cursor: Option<&str>,
    ) -> Result<(Vec<String>, Option<String>)> {
        let limit_str = limit.unwrap_or(100).to_string();
        let mut params = vec![("channel", channel), ("limit", &limit_str)];
        if let Some(c) = cursor {
            params.push(("cursor", c));
        }

        let response: SlackResponse<ConversationMembersData> = self
            .client
            .get(&format!("{}/conversations.members", BASE_URL))
            .bearer_auth(&self.token)
            .query(&params)
            .send()
            .await?
            .json()
            .await?;

        if !response.ok {
            bail!("Slack API error: {}", response.error.unwrap_or_default());
        }

        let data = response
            .data
            .unwrap_or(ConversationMembersData { members: vec![] });
        let next_cursor = response
            .response_metadata
            .and_then(|m| m.next_cursor)
            .filter(|c| !c.is_empty());

        Ok((data.members, next_cursor))
    }

    /// Get conversation history (messages).
    pub async fn conversations_history(
        &self,
        channel: &str,
        limit: Option<i32>,
        cursor: Option<&str>,
        oldest: Option<&str>,
        latest: Option<&str>,
        inclusive: bool,
    ) -> Result<(Vec<Message>, bool, Option<String>)> {
        let limit_str = limit.unwrap_or(100).to_string();
        let inclusive_str = inclusive.to_string();
        let mut params = vec![
            ("channel", channel),
            ("limit", &limit_str),
            ("inclusive", &inclusive_str),
        ];
        if let Some(c) = cursor {
            params.push(("cursor", c));
        }
        if let Some(o) = oldest {
            params.push(("oldest", o));
        }
        if let Some(l) = latest {
            params.push(("latest", l));
        }

        let response: SlackResponse<ConversationHistoryData> = self
            .client
            .get(&format!("{}/conversations.history", BASE_URL))
            .bearer_auth(&self.token)
            .query(&params)
            .send()
            .await?
            .json()
            .await?;

        if !response.ok {
            bail!("Slack API error: {}", response.error.unwrap_or_default());
        }

        let data = response.data.unwrap_or(ConversationHistoryData {
            messages: vec![],
            has_more: Some(false),
            pin_count: None,
        });
        let next_cursor = response
            .response_metadata
            .and_then(|m| m.next_cursor)
            .filter(|c| !c.is_empty());

        Ok((data.messages, data.has_more.unwrap_or(false), next_cursor))
    }

    // ========================================================================
    // Chat (Messages)
    // ========================================================================

    /// Post a message to a channel.
    pub async fn chat_post_message(
        &self,
        channel: &str,
        text: &str,
        thread_ts: Option<&str>,
        reply_broadcast: bool,
    ) -> Result<PostMessageData> {
        let mut params = HashMap::new();
        params.insert("channel", channel);
        params.insert("text", text);

        let reply_broadcast_str;
        if let Some(ts) = thread_ts {
            params.insert("thread_ts", ts);
            reply_broadcast_str = reply_broadcast.to_string();
            if reply_broadcast {
                params.insert("reply_broadcast", &reply_broadcast_str);
            }
        }

        self.post("chat.postMessage", params).await
    }

    /// Update a message.
    pub async fn chat_update(
        &self,
        channel: &str,
        ts: &str,
        text: &str,
    ) -> Result<UpdateMessageData> {
        let mut params = HashMap::new();
        params.insert("channel", channel);
        params.insert("ts", ts);
        params.insert("text", text);

        self.post("chat.update", params).await
    }

    /// Delete a message.
    pub async fn chat_delete(&self, channel: &str, ts: &str) -> Result<DeleteMessageData> {
        let mut params = HashMap::new();
        params.insert("channel", channel);
        params.insert("ts", ts);

        self.post("chat.delete", params).await
    }

    // ========================================================================
    // Users
    // ========================================================================

    /// List users in workspace.
    pub async fn users_list(
        &self,
        limit: Option<i32>,
        cursor: Option<&str>,
    ) -> Result<(Vec<User>, Option<String>)> {
        let limit_str = limit.unwrap_or(100).to_string();
        let mut params = vec![("limit", limit_str.as_str())];
        if let Some(c) = cursor {
            params.push(("cursor", c));
        }

        let response: SlackResponse<UsersListData> = self
            .client
            .get(&format!("{}/users.list", BASE_URL))
            .bearer_auth(&self.token)
            .query(&params)
            .send()
            .await?
            .json()
            .await?;

        if !response.ok {
            bail!("Slack API error: {}", response.error.unwrap_or_default());
        }

        let data = response.data.unwrap_or(UsersListData { members: vec![] });
        let next_cursor = response
            .response_metadata
            .and_then(|m| m.next_cursor)
            .filter(|c| !c.is_empty());

        Ok((data.members, next_cursor))
    }

    /// Get user info by ID.
    pub async fn users_info(&self, user: &str) -> Result<User> {
        let data: UserInfoData = self.get("users.info", &[("user", user)]).await?;
        Ok(data.user)
    }

    // ========================================================================
    // Reactions
    // ========================================================================

    /// Add a reaction to a message.
    pub async fn reactions_add(&self, channel: &str, timestamp: &str, name: &str) -> Result<()> {
        let mut params = HashMap::new();
        params.insert("channel", channel);
        params.insert("timestamp", timestamp);
        params.insert("name", name);

        // reactions.add returns just {ok: true} with no data
        let url = format!("{}/reactions.add", BASE_URL);
        let response: SlackResponse<()> = self
            .client
            .post(&url)
            .bearer_auth(&self.token)
            .form(&params)
            .send()
            .await?
            .json()
            .await?;

        if !response.ok {
            bail!("Slack API error: {}", response.error.unwrap_or_default());
        }

        Ok(())
    }

    /// Remove a reaction from a message.
    pub async fn reactions_remove(
        &self,
        channel: &str,
        timestamp: &str,
        name: &str,
    ) -> Result<()> {
        let mut params = HashMap::new();
        params.insert("channel", channel);
        params.insert("timestamp", timestamp);
        params.insert("name", name);

        let url = format!("{}/reactions.remove", BASE_URL);
        let response: SlackResponse<()> = self
            .client
            .post(&url)
            .bearer_auth(&self.token)
            .form(&params)
            .send()
            .await?
            .json()
            .await?;

        if !response.ok {
            bail!("Slack API error: {}", response.error.unwrap_or_default());
        }

        Ok(())
    }

    /// Get reactions for a message.
    pub async fn reactions_get(&self, channel: &str, timestamp: &str) -> Result<Message> {
        let data: ReactionsGetData = self
            .get("reactions.get", &[("channel", channel), ("timestamp", timestamp)])
            .await?;
        Ok(data.message)
    }

    // ========================================================================
    // Search
    // ========================================================================

    /// Search for messages.
    pub async fn search_messages(
        &self,
        query: &str,
        count: Option<i32>,
        sort: Option<&str>,
        sort_dir: Option<&str>,
    ) -> Result<SearchMessagesData> {
        let count_str = count.unwrap_or(20).to_string();
        let mut params = vec![("query", query), ("count", &count_str)];
        if let Some(s) = sort {
            params.push(("sort", s));
        }
        if let Some(d) = sort_dir {
            params.push(("sort_dir", d));
        }

        self.get("search.messages", &params).await
    }

    /// Search for files.
    pub async fn search_files(
        &self,
        query: &str,
        count: Option<i32>,
        sort: Option<&str>,
        sort_dir: Option<&str>,
    ) -> Result<SearchFilesData> {
        let count_str = count.unwrap_or(20).to_string();
        let mut params = vec![("query", query), ("count", &count_str)];
        if let Some(s) = sort {
            params.push(("sort", s));
        }
        if let Some(d) = sort_dir {
            params.push(("sort_dir", d));
        }

        self.get("search.files", &params).await
    }

    // ========================================================================
    // Files
    // ========================================================================

    /// List files.
    pub async fn files_list(
        &self,
        channel: Option<&str>,
        user: Option<&str>,
        count: Option<i32>,
    ) -> Result<Vec<File>> {
        let count_str = count.unwrap_or(100).to_string();
        let mut params = vec![("count", count_str.as_str())];
        if let Some(c) = channel {
            params.push(("channel", c));
        }
        if let Some(u) = user {
            params.push(("user", u));
        }

        let data: FilesListData = self.get("files.list", &params).await?;
        Ok(data.files)
    }
}
