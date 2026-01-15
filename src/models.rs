//! Data models for Slack API.
//!
//! # CHANGELOG (recent first, max 5 entries)
//! 01/14/2026 - Implemented actual Slack API models (Claude)
//! 01/14/2026 - Initial implementation (Claude)

use serde::{Deserialize, Serialize};

// ============================================================================
// Slack API Response Wrapper
// ============================================================================

/// Generic Slack API response wrapper.
/// All Slack API responses have `ok` field indicating success/failure.
#[derive(Debug, Clone, Deserialize)]
pub struct SlackResponse<T> {
    pub ok: bool,
    #[serde(flatten)]
    pub data: Option<T>,
    pub error: Option<String>,
    pub warning: Option<String>,
    pub response_metadata: Option<ResponseMetadata>,
}

/// Pagination metadata from Slack API.
#[derive(Debug, Clone, Deserialize)]
pub struct ResponseMetadata {
    pub next_cursor: Option<String>,
}

// ============================================================================
// Conversations (Channels)
// ============================================================================

/// Slack conversation (channel, DM, group, etc).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Conversation {
    pub id: String,
    pub name: Option<String>,
    #[serde(default)]
    pub is_channel: bool,
    #[serde(default)]
    pub is_group: bool,
    #[serde(default)]
    pub is_im: bool,
    #[serde(default)]
    pub is_mpim: bool,
    #[serde(default)]
    pub is_private: bool,
    #[serde(default)]
    pub is_archived: bool,
    #[serde(default)]
    pub is_member: bool,
    pub created: Option<i64>,
    pub creator: Option<String>,
    pub num_members: Option<i32>,
    pub topic: Option<ChannelTopic>,
    pub purpose: Option<ChannelPurpose>,
}

/// Channel topic.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChannelTopic {
    pub value: String,
    pub creator: Option<String>,
    pub last_set: Option<i64>,
}

/// Channel purpose.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChannelPurpose {
    pub value: String,
    pub creator: Option<String>,
    pub last_set: Option<i64>,
}

/// Response for conversations.list.
#[derive(Debug, Clone, Deserialize)]
pub struct ConversationsListData {
    pub channels: Vec<Conversation>,
}

/// Response for conversations.info.
#[derive(Debug, Clone, Deserialize)]
pub struct ConversationInfoData {
    pub channel: Conversation,
}

/// Response for conversations.members.
#[derive(Debug, Clone, Deserialize)]
pub struct ConversationMembersData {
    pub members: Vec<String>,
}

// ============================================================================
// Messages
// ============================================================================

/// Slack message.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Message {
    #[serde(rename = "type")]
    pub msg_type: Option<String>,
    pub ts: String,
    pub user: Option<String>,
    pub text: Option<String>,
    pub thread_ts: Option<String>,
    pub reply_count: Option<i32>,
    #[serde(default)]
    pub reactions: Vec<Reaction>,
    #[serde(default)]
    pub attachments: Vec<Attachment>,
    #[serde(default)]
    pub blocks: Vec<serde_json::Value>,
    pub bot_id: Option<String>,
    #[serde(default)]
    pub edited: Option<MessageEdited>,
}

/// Message edit info.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MessageEdited {
    pub user: Option<String>,
    pub ts: Option<String>,
}

/// Message attachment (legacy).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Attachment {
    pub fallback: Option<String>,
    pub color: Option<String>,
    pub pretext: Option<String>,
    pub author_name: Option<String>,
    pub title: Option<String>,
    pub text: Option<String>,
    pub footer: Option<String>,
    pub ts: Option<i64>,
}

/// Reaction on a message.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Reaction {
    pub name: String,
    pub count: i32,
    #[serde(default)]
    pub users: Vec<String>,
}

/// Response for conversations.history.
#[derive(Debug, Clone, Deserialize)]
pub struct ConversationHistoryData {
    pub messages: Vec<Message>,
    pub has_more: Option<bool>,
    pub pin_count: Option<i32>,
}

/// Response for chat.postMessage.
#[derive(Debug, Clone, Deserialize)]
pub struct PostMessageData {
    pub channel: String,
    pub ts: String,
    pub message: Option<Message>,
}

/// Response for chat.update.
#[derive(Debug, Clone, Deserialize)]
pub struct UpdateMessageData {
    pub channel: String,
    pub ts: String,
    pub text: String,
}

/// Response for chat.delete.
#[derive(Debug, Clone, Deserialize)]
pub struct DeleteMessageData {
    pub channel: String,
    pub ts: String,
}

// ============================================================================
// Users
// ============================================================================

/// Slack user.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct User {
    pub id: String,
    pub team_id: Option<String>,
    pub name: String,
    pub real_name: Option<String>,
    #[serde(default)]
    pub deleted: bool,
    #[serde(default)]
    pub is_admin: bool,
    #[serde(default)]
    pub is_owner: bool,
    #[serde(default)]
    pub is_bot: bool,
    #[serde(default)]
    pub is_app_user: bool,
    pub tz: Option<String>,
    pub tz_label: Option<String>,
    pub profile: Option<UserProfile>,
}

/// User profile information.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserProfile {
    pub title: Option<String>,
    pub phone: Option<String>,
    pub skype: Option<String>,
    pub real_name: Option<String>,
    pub real_name_normalized: Option<String>,
    pub display_name: Option<String>,
    pub display_name_normalized: Option<String>,
    pub status_text: Option<String>,
    pub status_emoji: Option<String>,
    pub email: Option<String>,
    pub image_24: Option<String>,
    pub image_32: Option<String>,
    pub image_48: Option<String>,
    pub image_72: Option<String>,
    pub image_192: Option<String>,
    pub image_512: Option<String>,
}

/// Response for users.list.
#[derive(Debug, Clone, Deserialize)]
pub struct UsersListData {
    pub members: Vec<User>,
}

/// Response for users.info.
#[derive(Debug, Clone, Deserialize)]
pub struct UserInfoData {
    pub user: User,
}

// ============================================================================
// Reactions
// ============================================================================

/// Response for reactions.get.
#[derive(Debug, Clone, Deserialize)]
pub struct ReactionsGetData {
    pub message: Message,
    pub channel: String,
}

// ============================================================================
// Files
// ============================================================================

/// Slack file.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct File {
    pub id: String,
    pub created: Option<i64>,
    pub name: Option<String>,
    pub title: Option<String>,
    pub mimetype: Option<String>,
    pub filetype: Option<String>,
    pub pretty_type: Option<String>,
    pub user: Option<String>,
    pub size: Option<i64>,
    pub url_private: Option<String>,
    pub url_private_download: Option<String>,
    pub permalink: Option<String>,
    pub permalink_public: Option<String>,
    #[serde(default)]
    pub is_external: bool,
    #[serde(default)]
    pub is_public: bool,
}

/// Response for files.list.
#[derive(Debug, Clone, Deserialize)]
pub struct FilesListData {
    pub files: Vec<File>,
}

/// Response for files.upload.
#[derive(Debug, Clone, Deserialize)]
pub struct FileUploadData {
    pub file: File,
}

// ============================================================================
// Search
// ============================================================================

/// Response for search.messages.
#[derive(Debug, Clone, Deserialize)]
pub struct SearchMessagesData {
    pub messages: SearchResults<MessageMatch>,
}

/// Response for search.files.
#[derive(Debug, Clone, Deserialize)]
pub struct SearchFilesData {
    pub files: SearchResults<File>,
}

/// Search results container.
#[derive(Debug, Clone, Deserialize)]
pub struct SearchResults<T> {
    pub total: i32,
    #[serde(default)]
    pub matches: Vec<T>,
}

/// Message match from search.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct MessageMatch {
    pub iid: Option<String>,
    pub team: Option<String>,
    pub channel: SearchChannel,
    pub ts: String,
    pub text: Option<String>,
    pub user: Option<String>,
    pub username: Option<String>,
    pub permalink: Option<String>,
}

/// Channel info in search results.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct SearchChannel {
    pub id: String,
    pub name: Option<String>,
}

// ============================================================================
// Auth / Test
// ============================================================================

/// Response for auth.test.
#[derive(Debug, Clone, Deserialize)]
pub struct AuthTestData {
    pub url: String,
    pub team: String,
    pub user: String,
    pub team_id: String,
    pub user_id: String,
    pub bot_id: Option<String>,
}
