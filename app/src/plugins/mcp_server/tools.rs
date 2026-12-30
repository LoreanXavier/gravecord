//! Tool definitions and Discord REST handlers for the built-in `McpServer` plugin.
//!
//! To add a new tool later, implement its schema function and async handler below and add one
//! `ToolSpec` entry to [`TOOLS`].

use super::{BoxToolFuture, FOLDERS_UPDATED_KEY, ToolCtx, ToolSpec};
use crate::net::Update;
use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use dc_proto::settings::{decode as decode_proto, guild_folders, set_guild_folders};
use dc_state::folders::{GuildFolders, Item, Placement};
use reqwest::Method;
use serde_json::{Map, Value, json};
use std::collections::{BTreeSet, HashMap};

pub(crate) fn find_tool(name: &str) -> Option<&'static ToolSpec> {
    TOOLS.iter().find(|spec| spec.name == name)
}

/// Tools that delete data, sever relationships, leave servers, or apply punitive moderation.
pub(crate) fn is_destructive(name: &str) -> bool {
    matches!(
        name,
        "delete_server"
            | "leave_server"
            | "delete_channel"
            | "delete_category"
            | "delete_message"
            | "purge_messages"
            | "clear_reactions"
            | "delete_role"
            | "kick_member"
            | "ban_member"
            | "timeout_member"
            | "remove_relationship"
            | "block_user"
            | "delete_invite"
            | "delete_webhook"
            | "delete_emoji"
            | "delete_scheduled_event"
            | "remove_channel_permission"
            | "end_poll"
    )
}

macro_rules! tool {
    ($name:literal, $category:literal, $desc:literal, $read_only:expr, $schema:expr, $handler:expr) => {
        ToolSpec {
            name: $name,
            category: $category,
            description: $desc,
            read_only: $read_only,
            input_schema: $schema,
            handler: $handler,
        }
    };
}

/// Complete registry of built-in MCP tools.
pub(crate) const TOOLS: &[ToolSpec] = &[
    // Accounts
    tool!(
        "list_accounts",
        "Accounts",
        "List signed-in Gravecord accounts currently exposed to MCP (never includes credentials).",
        true,
        schema_empty,
        handle_noop
    ),
    // Servers
    tool!(
        "list_servers",
        "Servers",
        "List Discord servers (guilds) for the selected account.",
        true,
        schema_list_servers,
        handle_list_servers
    ),
    tool!(
        "get_server",
        "Servers",
        "Get detailed information about a Discord server (guild) by ID.",
        true,
        schema_guild_id,
        handle_get_server
    ),
    // Guild Folders & Organization
    tool!(
        "list_guild_folders",
        "Guild Folders",
        "List the server rail order and all guild folders (with IDs, names, colors, and guild names).",
        true,
        schema_account_only,
        handle_list_guild_folders
    ),
    tool!(
        "move_guild",
        "Guild Folders",
        "Move a guild or folder in the server rail (first, last, before/after a target, or into a folder).",
        false,
        schema_move_guild,
        handle_move_guild
    ),
    tool!(
        "group_guilds",
        "Guild Folders",
        "Group guilds into a new folder or add them into an existing folder.",
        false,
        schema_group_guilds,
        handle_group_guilds
    ),
    tool!(
        "ungroup_guild",
        "Guild Folders",
        "Remove a guild from its folder, or dissolve an entire folder back to top-level guilds.",
        false,
        schema_ungroup_guild,
        handle_ungroup_guild
    ),
    tool!(
        "rename_guild_folder",
        "Guild Folders",
        "Rename and/or change the color of an existing guild folder.",
        false,
        schema_rename_guild_folder,
        handle_rename_guild_folder
    ),
    // Channels
    tool!(
        "list_channels",
        "Channels",
        "List all channels and categories in a server, sorted by position.",
        true,
        schema_guild_id,
        handle_list_channels
    ),
    tool!(
        "create_channel",
        "Channels",
        "Create a channel in a server.",
        false,
        schema_create_channel,
        handle_create_channel
    ),
    tool!(
        "delete_channel",
        "Channels",
        "Delete a channel by ID.",
        false,
        schema_channel_id,
        handle_delete_channel
    ),
    tool!(
        "rename_channel",
        "Channels",
        "Rename a channel by ID.",
        false,
        schema_rename_channel,
        handle_rename_channel
    ),
    tool!(
        "move_channel",
        "Channels",
        "Move a channel to a new position and/or parent category.",
        false,
        schema_move_channel,
        handle_move_channel
    ),
    tool!(
        "update_channel",
        "Channels",
        "Set a channel's topic, NSFW flag, slowmode (0-21600 seconds), name, position, or parent category.",
        false,
        schema_update_channel,
        handle_update_channel
    ),
    // Categories
    tool!(
        "create_category",
        "Categories",
        "Create a channel category (type 4) in a server.",
        false,
        schema_create_category,
        handle_create_category
    ),
    tool!(
        "rename_category",
        "Categories",
        "Rename a category by ID.",
        false,
        schema_rename_category,
        handle_rename_category
    ),
    tool!(
        "delete_category",
        "Categories",
        "Delete a category by ID.",
        false,
        schema_category_id,
        handle_delete_category
    ),
    // Messages
    tool!(
        "list_dms",
        "Messages",
        "List open direct message (DM) and group DM channels for the selected account.",
        true,
        schema_account_only,
        handle_list_dms
    ),
    tool!(
        "read_messages",
        "Messages",
        "Read messages from a channel with offset and amount.",
        true,
        schema_read_messages,
        handle_read_messages
    ),
    tool!(
        "search_messages",
        "Messages",
        "Search messages in a server or DM channel by content, author, channel, or attachment/embed/link type.",
        true,
        schema_search_messages,
        handle_search_messages
    ),
    tool!(
        "send_message",
        "Messages",
        "Send a message (and optional embeds or reply reference) to a channel.",
        false,
        schema_send_message,
        handle_send_message
    ),
    tool!(
        "edit_message",
        "Messages",
        "Edit an existing message's content and/or embeds.",
        false,
        schema_edit_message,
        handle_edit_message
    ),
    tool!(
        "send_dm",
        "Messages",
        "Open a DM channel with a user and send a message (and optional embeds).",
        false,
        schema_send_dm,
        handle_send_dm
    ),
    tool!(
        "send_embed",
        "Messages",
        "Send a customizable embed (title, description, fields, images, author, footer, color, timestamp) to a channel or DM.",
        false,
        schema_send_embed,
        handle_send_embed
    ),
    tool!(
        "delete_message",
        "Messages",
        "Delete a message by channel ID and message ID.",
        false,
        schema_delete_message,
        handle_delete_message
    ),
    tool!(
        "purge_messages",
        "Messages",
        "Scan and delete messages matching filters (bot, user, link, embed, attachment). Supports dry_run.",
        false,
        schema_purge_messages,
        handle_purge_messages
    ),
    tool!(
        "list_pins",
        "Messages",
        "List pinned messages in a channel.",
        true,
        schema_channel_id,
        handle_list_pins
    ),
    tool!(
        "pin_message",
        "Messages",
        "Pin a message in a channel.",
        false,
        schema_delete_message,
        handle_pin_message
    ),
    tool!(
        "unpin_message",
        "Messages",
        "Unpin a message in a channel.",
        false,
        schema_delete_message,
        handle_unpin_message
    ),
    tool!(
        "create_thread",
        "Channels",
        "Create a thread in a channel (optionally from an existing message_id).",
        false,
        schema_create_thread,
        handle_create_thread
    ),
    tool!(
        "list_threads",
        "Channels",
        "List active threads in a server.",
        true,
        schema_guild_id,
        handle_list_threads
    ),
    tool!(
        "archive_thread",
        "Channels",
        "Archive or unarchive (and optionally lock) a thread.",
        false,
        schema_archive_thread,
        handle_archive_thread
    ),
    tool!(
        "join_thread",
        "Channels",
        "Join a thread.",
        false,
        schema_thread_id,
        handle_join_thread
    ),
    tool!(
        "leave_thread",
        "Channels",
        "Leave a thread.",
        false,
        schema_thread_id,
        handle_leave_thread
    ),
    // Reactions
    tool!(
        "add_reaction",
        "Reactions",
        "Add a reaction emoji to a message.",
        false,
        schema_reaction,
        handle_add_reaction
    ),
    tool!(
        "remove_reaction",
        "Reactions",
        "Remove own reaction or a specified user's reaction from a message.",
        false,
        schema_remove_reaction,
        handle_remove_reaction
    ),
    tool!(
        "clear_reactions",
        "Reactions",
        "Clear all reactions on a message, or all reactions for a specific emoji.",
        false,
        schema_clear_reactions,
        handle_clear_reactions
    ),
    // Roles
    tool!(
        "list_roles",
        "Roles",
        "List all roles in a server.",
        true,
        schema_guild_id,
        handle_list_roles
    ),
    tool!(
        "get_role",
        "Roles",
        "Get a single role in a server by role ID.",
        true,
        schema_guild_role,
        handle_get_role
    ),
    tool!(
        "create_role",
        "Roles",
        "Create a role in a server.",
        false,
        schema_create_role,
        handle_create_role
    ),
    tool!(
        "delete_role",
        "Roles",
        "Delete a role from a server.",
        false,
        schema_guild_role,
        handle_delete_role
    ),
    tool!(
        "rename_role",
        "Roles",
        "Rename a role in a server.",
        false,
        schema_rename_role,
        handle_rename_role
    ),
    tool!(
        "edit_role",
        "Roles",
        "Edit a role's properties (name, permissions, color, hoist, mentionable).",
        false,
        schema_edit_role,
        handle_edit_role
    ),
    tool!(
        "get_role_permissions",
        "Roles",
        "Get the permission bitfield of a role.",
        true,
        schema_guild_role,
        handle_get_role_permissions
    ),
    tool!(
        "set_role_permissions",
        "Roles",
        "Set the permission bitfield of a role.",
        false,
        schema_set_role_permissions,
        handle_set_role_permissions
    ),
    tool!(
        "assign_role",
        "Roles",
        "Assign a role to a server member.",
        false,
        schema_member_role,
        handle_assign_role
    ),
    tool!(
        "remove_role",
        "Roles",
        "Remove a role from a server member.",
        false,
        schema_member_role,
        handle_remove_role
    ),
    // Members
    tool!(
        "list_members",
        "Members",
        "List or search server members with optional search query and limit.",
        true,
        schema_list_members,
        handle_list_members
    ),
    tool!(
        "get_member",
        "Members",
        "Get a server member by user ID.",
        true,
        schema_guild_user,
        handle_get_member
    ),
    tool!(
        "kick_member",
        "Members",
        "Kick a member from a server.",
        false,
        schema_guild_user,
        handle_kick_member
    ),
    tool!(
        "ban_member",
        "Members",
        "Ban a user from a server (with optional delete_message_seconds).",
        false,
        schema_ban_member,
        handle_ban_member
    ),
    tool!(
        "unban_member",
        "Members",
        "Unban a user from a server.",
        false,
        schema_guild_user,
        handle_unban_member
    ),
    tool!(
        "set_member_nickname",
        "Members",
        "Set or clear a server member's nickname (pass null or empty string to clear).",
        false,
        schema_set_nickname,
        handle_set_member_nickname
    ),
    tool!(
        "timeout_member",
        "Members",
        "Timeout a server member for duration_seconds or until an ISO-8601 timestamp (0 or null clears).",
        false,
        schema_timeout_member,
        handle_timeout_member
    ),
    tool!(
        "list_bans",
        "Members",
        "List banned users in a server.",
        true,
        schema_list_bans,
        handle_list_bans
    ),
    tool!(
        "get_audit_log",
        "Servers",
        "Fetch audit log entries for a server (optional user_id, action_type, limit, before).",
        true,
        schema_get_audit_log,
        handle_get_audit_log
    ),
    tool!(
        "create_server",
        "Servers",
        "Create a new Discord server (guild). Discord may rate-limit or require verification.",
        false,
        schema_create_server,
        handle_create_server
    ),
    tool!(
        "delete_server",
        "Servers",
        "Permanently delete a Discord server (owner-only, irreversible; may require 2FA/MFA).",
        false,
        schema_guild_id,
        handle_delete_server
    ),
    tool!(
        "leave_server",
        "Servers",
        "Leave a Discord server (guild). Owners must transfer ownership or delete the server first.",
        false,
        schema_guild_id,
        handle_leave_server
    ),
    tool!(
        "join_server",
        "Servers",
        "Join a Discord server using an invite code or URL. Fails cleanly if Discord requires CAPTCHA or verification.",
        false,
        schema_invite_code,
        handle_join_server
    ),
    tool!(
        "get_invite",
        "Invites",
        "Get invite metadata (server, channel, inviter, approximate member counts, expiration) by code or URL.",
        true,
        schema_invite_code,
        handle_get_invite
    ),
    tool!(
        "list_invites",
        "Invites",
        "List active invites for a server (guild_id) or channel (channel_id).",
        true,
        schema_list_invites,
        handle_list_invites
    ),
    tool!(
        "create_invite",
        "Invites",
        "Create an invite link for a channel.",
        false,
        schema_create_invite,
        handle_create_invite
    ),
    tool!(
        "delete_invite",
        "Invites",
        "Delete (revoke) an invite by code or URL.",
        false,
        schema_invite_code,
        handle_delete_invite
    ),
    // Users
    tool!(
        "get_user",
        "Users",
        "Get Discord user info by user ID.",
        true,
        schema_user_id,
        handle_get_user
    ),
    // Friends & Relationships
    tool!(
        "list_relationships",
        "Friends",
        "List friends, blocked users, and incoming/outgoing friend requests (optional type filter: friend, blocked, incoming, outgoing).",
        true,
        schema_list_relationships,
        handle_list_relationships
    ),
    tool!(
        "send_friend_request",
        "Friends",
        "Send a friend request by user_id or username. Fails cleanly if Discord rate-limits or requires CAPTCHA.",
        false,
        schema_send_friend_request,
        handle_send_friend_request
    ),
    tool!(
        "accept_friend_request",
        "Friends",
        "Accept an incoming friend request from user_id.",
        false,
        schema_user_id,
        handle_accept_friend_request
    ),
    tool!(
        "remove_relationship",
        "Friends",
        "Remove a friend, cancel an outgoing friend request, decline an incoming request, or unblock a user.",
        false,
        schema_user_id,
        handle_remove_relationship
    ),
    tool!(
        "block_user",
        "Friends",
        "Block a user by user_id.",
        false,
        schema_user_id,
        handle_block_user
    ),
    tool!(
        "unblock_user",
        "Friends",
        "Unblock a user by user_id.",
        false,
        schema_user_id,
        handle_unblock_user
    ),
    // Channel Permissions
    tool!(
        "list_permission_flags",
        "Channel Permissions",
        "List all supported Discord permission flag names and their numeric bit values.",
        true,
        schema_empty,
        handle_noop
    ),
    tool!(
        "get_channel_permissions",
        "Channel Permissions",
        "Get all permission overwrites on a channel (with both raw bitfields and decoded permission names).",
        true,
        schema_channel_id,
        handle_get_channel_permissions
    ),
    tool!(
        "replace_channel_permission",
        "Channel Permissions",
        "Replace a role or member permission overwrite on a channel. Accepts raw bitfields or permission names (e.g. [\"VIEW_CHANNEL\", \"SEND_MESSAGES\"]).",
        false,
        schema_channel_permission,
        handle_replace_channel_permission
    ),
    tool!(
        "add_channel_permission",
        "Channel Permissions",
        "Edit specific permission bits on an existing channel overwrite (allow, deny, or clear back to inherit/neutral). Accepts raw bitfields or permission names.",
        false,
        schema_channel_permission,
        handle_add_channel_permission
    ),
    tool!(
        "remove_channel_permission",
        "Channel Permissions",
        "Remove a permission overwrite from a channel.",
        false,
        schema_remove_channel_permission,
        handle_remove_channel_permission
    ),
    // Webhooks
    tool!(
        "list_webhooks",
        "Webhooks",
        "List webhooks for a server (guild_id) or channel (channel_id).",
        true,
        schema_list_invites,
        handle_list_webhooks
    ),
    tool!(
        "create_webhook",
        "Webhooks",
        "Create a webhook in a channel.",
        false,
        schema_create_webhook,
        handle_create_webhook
    ),
    tool!(
        "delete_webhook",
        "Webhooks",
        "Delete a webhook by ID.",
        false,
        schema_webhook_id,
        handle_delete_webhook
    ),
    tool!(
        "execute_webhook",
        "Webhooks",
        "Send a message through a webhook using webhook_id and token.",
        false,
        schema_execute_webhook,
        handle_execute_webhook
    ),
    // Emojis & Stickers
    tool!(
        "list_emojis",
        "Expressions",
        "List custom emojis in a server.",
        true,
        schema_guild_id,
        handle_list_emojis
    ),
    tool!(
        "list_stickers",
        "Expressions",
        "List custom stickers in a server.",
        true,
        schema_guild_id,
        handle_list_stickers
    ),
    tool!(
        "rename_emoji",
        "Expressions",
        "Rename a custom emoji in a server.",
        false,
        schema_rename_emoji,
        handle_rename_emoji
    ),
    tool!(
        "delete_emoji",
        "Expressions",
        "Delete a custom emoji from a server.",
        false,
        schema_guild_emoji,
        handle_delete_emoji
    ),
    // Scheduled Events & Polls
    tool!(
        "list_scheduled_events",
        "Events",
        "List scheduled events in a server.",
        true,
        schema_guild_id,
        handle_list_scheduled_events
    ),
    tool!(
        "create_scheduled_event",
        "Events",
        "Create a scheduled event in a server.",
        false,
        schema_create_scheduled_event,
        handle_create_scheduled_event
    ),
    tool!(
        "delete_scheduled_event",
        "Events",
        "Delete a scheduled event in a server.",
        false,
        schema_guild_event,
        handle_delete_scheduled_event
    ),
    tool!(
        "end_poll",
        "Messages",
        "Immediately end (expire) a poll message.",
        false,
        schema_delete_message,
        handle_end_poll
    ),
    // Voice Moderation
    tool!(
        "move_member_voice",
        "Voice",
        "Move a member to another voice channel, or pass null channel_id to disconnect.",
        false,
        schema_move_member_voice,
        handle_move_member_voice
    ),
    tool!(
        "mute_member_voice",
        "Voice",
        "Server-mute or unmute a member in voice.",
        false,
        schema_voice_mute,
        handle_mute_member_voice
    ),
    tool!(
        "deafen_member_voice",
        "Voice",
        "Server-deafen or undeafen a member in voice.",
        false,
        schema_voice_deafen,
        handle_deafen_member_voice
    ),
    // Account & Server Utilities
    tool!(
        "set_user_note",
        "Users",
        "Set or clear your personal note on a Discord user.",
        false,
        schema_set_user_note,
        handle_set_user_note
    ),
    tool!(
        "mark_read",
        "Messages",
        "Mark a channel as read up to a given message_id.",
        false,
        schema_delete_message,
        handle_mark_read
    ),
    tool!(
        "edit_server",
        "Servers",
        "Edit server settings (name, description, verification_level, afk_channel_id, afk_timeout).",
        false,
        schema_edit_server,
        handle_edit_server
    ),
    tool!(
        "list_integrations",
        "Servers",
        "List integrations installed in a server.",
        true,
        schema_guild_id,
        handle_list_integrations
    ),
    tool!(
        "list_automod_rules",
        "Servers",
        "List AutoMod rules in a server.",
        true,
        schema_guild_id,
        handle_list_automod_rules
    ),
];

fn handle_noop(_ctx: ToolCtx, _args: Value) -> BoxToolFuture {
    Box::pin(async { Err("handled internally".to_owned()) })
}

// ---------------------------------------------------------------------------
// Argument & JSON Schema helpers
// ---------------------------------------------------------------------------

fn with_account_prop(mut props: Map<String, Value>) -> Map<String, Value> {
    props.insert(
        "account_id".to_owned(),
        json!({
            "type": "string",
            "description": "Optional exposed Discord account ID (required when multiple accounts are exposed)."
        }),
    );
    props
}

fn obj_schema(props: Value, required: &[&str]) -> Value {
    let map = props.as_object().cloned().unwrap_or_default();
    json!({
        "type": "object",
        "properties": with_account_prop(map),
        "required": required,
    })
}

fn req_str(args: &Value, key: &str) -> Result<String, String> {
    args.get(key)
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_owned)
        .ok_or_else(|| format!("missing required string argument: {key}"))
}

fn req_id(args: &Value, key: &str) -> Result<u64, String> {
    if let Some(n) = args.get(key).and_then(Value::as_u64) {
        return Ok(n);
    }
    let s = req_str(args, key)?;
    s.parse::<u64>()
        .map_err(|_| format!("invalid snowflake ID for {key}: {s}"))
}

fn opt_id(args: &Value, key: &str) -> Result<Option<u64>, String> {
    match args.get(key) {
        None | Some(Value::Null) => Ok(None),
        Some(Value::Number(n)) => n
            .as_u64()
            .map(Some)
            .ok_or_else(|| format!("invalid numeric ID for {key}")),
        Some(Value::String(s)) => {
            let trimmed = s.trim();
            if trimmed.is_empty() {
                Ok(None)
            } else {
                trimmed
                    .parse::<u64>()
                    .map(Some)
                    .map_err(|_| format!("invalid snowflake ID for {key}: {trimmed}"))
            }
        }
        _ => Err(format!("invalid ID type for {key}")),
    }
}

fn parse_color(val: &Value) -> Result<Option<u64>, String> {
    match val {
        Value::Null => Ok(None),
        Value::Number(n) => n
            .as_u64()
            .filter(|c| *c <= 0xFF_FFFF)
            .map(Some)
            .ok_or_else(|| "color must be an RGB integer between 0 and 16777215".to_owned()),
        Value::String(s) => {
            let trimmed = s.trim().trim_start_matches('#');
            if trimmed.is_empty() {
                return Ok(None);
            }
            u64::from_str_radix(trimmed, 16)
                .ok()
                .filter(|c| *c <= 0xFF_FFFF)
                .map(Some)
                .ok_or_else(|| format!("invalid hex color: {s} (expected #RRGGBB)"))
        }
        _ => Err("color must be an integer or #RRGGBB hex string".to_owned()),
    }
}

const PERMISSION_FLAGS: &[(&str, u64)] = &[
    ("CREATE_INSTANT_INVITE", dc_state::permissions::CREATE_INSTANT_INVITE),
    ("KICK_MEMBERS", dc_state::permissions::KICK_MEMBERS),
    ("BAN_MEMBERS", dc_state::permissions::BAN_MEMBERS),
    ("ADMINISTRATOR", dc_state::permissions::ADMINISTRATOR),
    ("MANAGE_CHANNELS", dc_state::permissions::MANAGE_CHANNELS),
    ("MANAGE_GUILD", dc_state::permissions::MANAGE_GUILD),
    ("ADD_REACTIONS", dc_state::permissions::ADD_REACTIONS),
    ("VIEW_AUDIT_LOG", dc_state::permissions::VIEW_AUDIT_LOG),
    ("PRIORITY_SPEAKER", 1 << 8),
    ("STREAM", dc_state::permissions::STREAM),
    ("VIEW_CHANNEL", dc_state::permissions::VIEW_CHANNEL),
    ("SEND_MESSAGES", dc_state::permissions::SEND_MESSAGES),
    ("SEND_TTS_MESSAGES", 1 << 12),
    ("MANAGE_MESSAGES", dc_state::permissions::MANAGE_MESSAGES),
    ("EMBED_LINKS", dc_state::permissions::EMBED_LINKS),
    ("ATTACH_FILES", dc_state::permissions::ATTACH_FILES),
    ("READ_MESSAGE_HISTORY", dc_state::permissions::READ_MESSAGE_HISTORY),
    ("MENTION_EVERYONE", 1 << 17),
    ("USE_EXTERNAL_EMOJIS", dc_state::permissions::USE_EXTERNAL_EMOJIS),
    ("VIEW_GUILD_INSIGHTS", dc_state::permissions::VIEW_GUILD_ANALYTICS),
    ("CONNECT", dc_state::permissions::CONNECT),
    ("SPEAK", dc_state::permissions::SPEAK),
    ("MUTE_MEMBERS", dc_state::permissions::MUTE_MEMBERS),
    ("DEAFEN_MEMBERS", dc_state::permissions::DEAFEN_MEMBERS),
    ("MOVE_MEMBERS", dc_state::permissions::MOVE_MEMBERS),
    ("USE_VAD", 1 << 25),
    ("CHANGE_NICKNAME", dc_state::permissions::CHANGE_NICKNAME),
    ("MANAGE_NICKNAMES", dc_state::permissions::MANAGE_NICKNAMES),
    ("MANAGE_ROLES", dc_state::permissions::MANAGE_ROLES),
    ("MANAGE_WEBHOOKS", dc_state::permissions::MANAGE_WEBHOOKS),
    ("MANAGE_GUILD_EXPRESSIONS", dc_state::permissions::MANAGE_GUILD_EXPRESSIONS),
    ("USE_APPLICATION_COMMANDS", 1 << 31),
    ("REQUEST_TO_SPEAK", dc_state::permissions::REQUEST_TO_SPEAK),
    ("MANAGE_EVENTS", 1 << 33),
    ("MANAGE_THREADS", dc_state::permissions::MANAGE_THREADS),
    ("CREATE_PUBLIC_THREADS", dc_state::permissions::CREATE_PUBLIC_THREADS),
    ("CREATE_PRIVATE_THREADS", dc_state::permissions::CREATE_PRIVATE_THREADS),
    ("USE_EXTERNAL_STICKERS", dc_state::permissions::USE_EXTERNAL_STICKERS),
    ("SEND_MESSAGES_IN_THREADS", dc_state::permissions::SEND_MESSAGES_IN_THREADS),
    ("USE_EMBEDDED_ACTIVITIES", dc_state::permissions::USE_EMBEDDED_ACTIVITIES),
    ("MODERATE_MEMBERS", dc_state::permissions::MODERATE_MEMBERS),
    ("VIEW_CREATOR_MONETIZATION_ANALYTICS", 1 << 41),
    ("USE_SOUNDBOARD", dc_state::permissions::USE_SOUNDBOARD),
    ("CREATE_GUILD_EXPRESSIONS", dc_state::permissions::CREATE_GUILD_EXPRESSIONS),
    ("CREATE_EVENTS", dc_state::permissions::CREATE_EVENTS),
    ("USE_EXTERNAL_SOUNDS", dc_state::permissions::USE_EXTERNAL_SOUNDS),
    ("SEND_VOICE_MESSAGES", dc_state::permissions::SEND_VOICE_MESSAGES),
    ("SET_VOICE_CHANNEL_STATUS", dc_state::permissions::SET_VOICE_CHANNEL_STATUS),
    ("SEND_POLLS", dc_state::permissions::SEND_POLLS),
    ("USE_EXTERNAL_APPS", 1 << 50),
    ("PIN_MESSAGES", 1 << 51),
    ("BYPASS_SLOWMODE", dc_state::permissions::BYPASS_SLOWMODE),
];

fn permission_flag_bit(name: &str) -> Option<u64> {
    let upper = name.trim().to_ascii_uppercase();
    PERMISSION_FLAGS
        .iter()
        .find(|(flag, _)| *flag == upper)
        .map(|(_, bit)| *bit)
        .or_else(|| match upper.as_str() {
            "MANAGE_EMOJIS_AND_STICKERS" => Some(dc_state::permissions::MANAGE_GUILD_EXPRESSIONS),
            "VIEW_GUILD_ANALYTICS" => Some(dc_state::permissions::VIEW_GUILD_ANALYTICS),
            "CREATE_EXPRESSIONS" => Some(dc_state::permissions::CREATE_GUILD_EXPRESSIONS),
            _ => None,
        })
}

pub(crate) fn decode_permission_names(bits: u64) -> Vec<&'static str> {
    PERMISSION_FLAGS
        .iter()
        .filter(|(_, flag_bit)| bits & *flag_bit != 0)
        .map(|(name, _)| *name)
        .collect()
}

pub(crate) fn permission_flags_json() -> Value {
    let flags: Vec<Value> = PERMISSION_FLAGS
        .iter()
        .map(|(name, bit)| json!({ "name": name, "bit": bit.to_string() }))
        .collect();
    json!({ "flags": flags, "count": flags.len() })
}

fn parse_bitfield(val: &Value) -> Result<u64, String> {
    match val {
        Value::Null => Ok(0),
        Value::String(s) => {
            let trimmed = s.trim();
            if trimmed.is_empty() {
                return Ok(0);
            }
            if let Ok(bits) = trimmed.parse::<u64>() {
                return Ok(bits);
            }
            let mut total = 0u64;
            for part in trimmed.split(|c: char| c == ',' || c == '|' || c.is_whitespace()) {
                let p = part.trim();
                if p.is_empty() {
                    continue;
                }
                if let Ok(bits) = p.parse::<u64>() {
                    total |= bits;
                } else if let Some(bit) = permission_flag_bit(p) {
                    total |= bit;
                } else {
                    return Err(format!(
                        "unknown permission flag \"{p}\" (call list_permission_flags to see valid names)"
                    ));
                }
            }
            Ok(total)
        }
        Value::Number(n) => n
            .as_u64()
            .ok_or_else(|| "permission bitfield must be a non-negative integer".to_owned()),
        Value::Array(items) => {
            let mut total = 0u64;
            for item in items {
                total |= parse_bitfield(item)?;
            }
            Ok(total)
        }
        _ => Err("permission must be a bitfield string/integer, flag name, or array of flag names".to_owned()),
    }
}

fn combine_perm_args(args: &Value, primary: &str, alias: &str) -> Result<u64, String> {
    let mut bits = 0u64;
    if let Some(v) = args.get(primary) {
        bits |= parse_bitfield(v)?;
    }
    if let Some(v) = args.get(alias) {
        bits |= parse_bitfield(v)?;
    }
    Ok(bits)
}

pub(crate) fn merge_overwrite_bits(
    cur_allow: u64,
    cur_deny: u64,
    add_allow: u64,
    add_deny: u64,
    clear: u64,
) -> (u64, u64) {
    let next_allow = (cur_allow & !clear & !add_deny) | add_allow;
    let next_deny = (cur_deny & !clear & !add_allow) | add_deny;
    (next_allow, next_deny)
}

fn encode_emoji_path(raw: &str) -> String {
    let trimmed = raw.trim().trim_start_matches('<').trim_end_matches('>');
    let normalized = if let Some(rest) = trimmed.strip_prefix("a:") {
        rest
    } else if let Some(rest) = trimmed.strip_prefix(':') {
        rest
    } else {
        trimmed
    };
    crate::plugins::encode_query_component(normalized)
}

fn with_audit_reason(route: String, args: &Value) -> String {
    match args
        .get("reason")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        Some(reason) => {
            let sep = if route.contains('?') { '&' } else { '?' };
            format!(
                "{route}{sep}{}={}",
                dc_http::AUDIT_REASON_PARAM,
                dc_http::percent_encode(reason)
            )
        }
        None => route,
    }
}

async fn rest(
    ctx: &ToolCtx,
    method: Method,
    route: &str,
    body: Option<&Value>,
) -> Result<Value, String> {
    ctx.client
        .request(method, route, body)
        .await
        .map_err(|e| format!("Discord API error: {e}"))
}

// ---------------------------------------------------------------------------
// Guild folder helpers (pure logic, unit-tested)
// ---------------------------------------------------------------------------

fn folders_to_json(folders: &GuildFolders, guild_names: &HashMap<u64, String>) -> Value {
    let items: Vec<Value> = folders
        .roots()
        .iter()
        .enumerate()
        .map(|(index, item)| match item {
            Item::Guild(id) => json!({
                "index": index,
                "type": "guild",
                "id": id.to_string(),
                "name": guild_names.get(id),
            }),
            Item::Folder(folder) => json!({
                "index": index,
                "type": "folder",
                "id": folder.id.to_string(),
                "name": folder.name,
                "color": folder.color.map(|c| format!("#{c:06X}")),
                "color_int": folder.color,
                "guilds": folder.guilds.iter().map(|gid| json!({
                    "id": gid.to_string(),
                    "name": guild_names.get(gid),
                })).collect::<Vec<_>>(),
            }),
        })
        .collect();
    json!({
        "items": items,
        "count": items.len(),
    })
}

async fn fetch_folders_and_guilds(
    ctx: &ToolCtx,
) -> Result<(Vec<u8>, GuildFolders, HashMap<u64, String>), String> {
    let proto_resp = rest(ctx, Method::GET, "/users/@me/settings-proto/1", None).await?;
    let proto_b64 = proto_resp["settings"].as_str().unwrap_or("");
    let raw_bytes = decode_proto(proto_b64);
    let (entries, positions) = guild_folders(&raw_bytes);

    let guilds_resp = rest(ctx, Method::GET, "/users/@me/guilds", None).await?;
    let mut known = Vec::new();
    let mut guild_names = HashMap::new();
    if let Some(arr) = guilds_resp.as_array() {
        for g in arr {
            if let Some(id) = g["id"].as_str().and_then(|s| s.parse::<u64>().ok()) {
                known.push(id);
                if let Some(name) = g["name"].as_str() {
                    guild_names.insert(id, name.to_owned());
                }
            }
        }
    }

    let mut folders = GuildFolders::default();
    folders.rebuild(&entries, &positions, &known, &known);
    Ok((raw_bytes, folders, guild_names))
}

async fn save_folders(
    ctx: &ToolCtx,
    raw_bytes: &[u8],
    folders: &GuildFolders,
) -> Result<(), String> {
    let entries = folders.to_entries();
    let (patch, next_bytes) = set_guild_folders(raw_bytes, &entries);
    if patch.is_empty() {
        return Ok(());
    }
    rest(
        ctx,
        Method::PATCH,
        "/users/@me/settings-proto/1",
        Some(&json!({ "settings": patch })),
    )
    .await?;
    if ctx.is_active_account {
        let _ = ctx.updates.send(Update::Fetched {
            key: FOLDERS_UPDATED_KEY.to_owned(),
            body: json!({ "settings": STANDARD.encode(&next_bytes) }),
        });
    }
    Ok(())
}

pub(crate) fn apply_move_guild(
    folders: &mut GuildFolders,
    source_id: u64,
    position: Option<&str>,
    target_id: Option<u64>,
    folder_id: Option<u64>,
) -> Result<(), String> {
    if let Some(fid) = folder_id {
        if folders.folder(fid).is_none() {
            return Err(format!("folder {fid} not found"));
        }
        if !folders.move_by_id(source_id, fid, true, true) {
            return Err(format!(
                "could not move {source_id} into folder {fid} (folders cannot be nested)"
            ));
        }
        return Ok(());
    }

    match position.unwrap_or("after") {
        "first" => {
            if folders.roots().len() < 2 {
                return Ok(());
            }
            if !folders.move_guild(source_id, Placement::First) {
                return Err(format!("item {source_id} not found in server rail"));
            }
            Ok(())
        }
        "last" => {
            if folders.roots().len() < 2 {
                return Ok(());
            }
            if !folders.move_guild(source_id, Placement::Last) {
                return Err(format!("item {source_id} not found in server rail"));
            }
            Ok(())
        }
        "before" => {
            let target = target_id
                .ok_or_else(|| "target_id is required when position is \"before\"".to_owned())?;
            if !folders.move_by_id(source_id, target, false, false) {
                return Err(format!("could not move {source_id} before {target}"));
            }
            Ok(())
        }
        "after" => {
            let target = target_id
                .ok_or_else(|| "target_id is required when position is \"after\"".to_owned())?;
            if !folders.move_by_id(source_id, target, true, false) {
                return Err(format!("could not move {source_id} after {target}"));
            }
            Ok(())
        }
        other => Err(format!(
            "invalid position \"{other}\": expected first, last, before, or after"
        )),
    }
}

pub(crate) fn apply_group_guilds(
    folders: &mut GuildFolders,
    guild_ids: &[u64],
    folder_id: Option<u64>,
    name: Option<&str>,
    color: Option<u64>,
) -> Result<u64, String> {
    if guild_ids.is_empty() {
        return Err("guild_ids must contain at least one guild ID".to_owned());
    }
    if let Some(fid) = folder_id {
        if folders.folder(fid).is_none() {
            return Err(format!("folder {fid} not found"));
        }
        for gid in guild_ids {
            if !folders.move_by_id(*gid, fid, true, true) {
                return Err(format!("could not add guild {gid} to folder {fid}"));
            }
        }
        if name.is_some() || color.is_some() {
            let cur_name = name
                .map(str::to_owned)
                .or_else(|| folders.folder(fid).and_then(|f| f.name.clone()))
                .unwrap_or_default();
            let cur_color = color.or_else(|| folders.folder(fid).and_then(|f| f.color));
            folders.set_folder_look(fid, &cur_name, cur_color);
        }
        return Ok(fid);
    }

    // If the first guild is already inside a folder, move it out first so create_folder can wrap it cleanly.
    let first = guild_ids[0];
    if let Some(parent) = folders.folder_of(first).map(|f| f.id) {
        let remaining: Vec<u64> = folders
            .folder(parent)
            .map(|f| f.guilds.iter().copied().filter(|g| *g != first).collect())
            .unwrap_or_default();
        let parent_name = folders
            .folder(parent)
            .and_then(|f| f.name.clone())
            .unwrap_or_default();
        folders.edit_folder(parent, &remaining, &parent_name);
    }

    let created = folders
        .create_folder(guild_ids, name)
        .ok_or_else(|| "could not create folder from the specified guild_ids".to_owned())?;
    if color.is_some() {
        let cur_name = folders
            .folder(created)
            .and_then(|f| f.name.clone())
            .unwrap_or_default();
        folders.set_folder_look(created, &cur_name, color);
    }
    Ok(created)
}

pub(crate) fn apply_ungroup_guild(
    folders: &mut GuildFolders,
    guild_id: Option<u64>,
    folder_id: Option<u64>,
) -> Result<Value, String> {
    if let Some(gid) = guild_id {
        let Some(parent_id) = folders.folder_of(gid).map(|f| f.id) else {
            return Err(format!("guild {gid} is not inside any folder"));
        };
        let remaining: Vec<u64> = folders
            .folder(parent_id)
            .map(|f| f.guilds.iter().copied().filter(|g| *g != gid).collect())
            .unwrap_or_default();
        let parent_name = folders
            .folder(parent_id)
            .and_then(|f| f.name.clone())
            .unwrap_or_default();
        folders.edit_folder(parent_id, &remaining, &parent_name);
        return Ok(json!({
            "ungrouped_guild_id": gid.to_string(),
            "from_folder_id": parent_id.to_string(),
        }));
    }

    if let Some(fid) = folder_id {
        if !folders.delete_folder(fid) {
            return Err(format!("folder {fid} not found"));
        }
        return Ok(json!({
            "dissolved_folder_id": fid.to_string(),
        }));
    }

    Err("provide either guild_id (to remove one guild) or folder_id (to dissolve a folder)".to_owned())
}

// ---------------------------------------------------------------------------
// Message filtering helpers (pure logic, unit-tested)
// ---------------------------------------------------------------------------

pub(crate) fn message_matches_purge_filters(
    msg: &Value,
    is_bot: Option<bool>,
    user_id: Option<&str>,
    has_link: Option<bool>,
    has_embed: Option<bool>,
    has_attachment: Option<bool>,
) -> bool {
    if let Some(want_bot) = is_bot {
        let author_bot = msg["author"]["bot"].as_bool().unwrap_or(false);
        if author_bot != want_bot {
            return false;
        }
    }
    if let Some(want_user) = user_id
        && msg["author"]["id"].as_str() != Some(want_user)
    {
        return false;
    }
    if let Some(want_link) = has_link {
        let content = msg["content"].as_str().unwrap_or("");
        let found = content.contains("http://") || content.contains("https://");
        if found != want_link {
            return false;
        }
    }
    if let Some(want_embed) = has_embed {
        let found = msg["embeds"]
            .as_array()
            .is_some_and(|arr| !arr.is_empty());
        if found != want_embed {
            return false;
        }
    }
    if let Some(want_att) = has_attachment {
        let found = msg["attachments"]
            .as_array()
            .is_some_and(|arr| !arr.is_empty());
        if found != want_att {
            return false;
        }
    }
    true
}

fn build_embed(args: &Value) -> Result<Value, String> {
    let mut embed = Map::new();
    for field in ["title", "description", "url", "timestamp"] {
        if let Some(s) = args.get(field).and_then(Value::as_str) {
            embed.insert(field.to_owned(), Value::String(s.to_owned()));
        }
    }
    if let Some(color_val) = args.get("color")
        && let Some(c) = parse_color(color_val)?
    {
        embed.insert("color".to_owned(), json!(c));
    }
    if let Some(author) = args.get("author").and_then(Value::as_object) {
        let mut obj = Map::new();
        for k in ["name", "url", "icon_url"] {
            if let Some(v) = author.get(k).and_then(Value::as_str) {
                obj.insert(k.to_owned(), Value::String(v.to_owned()));
            }
        }
        if !obj.is_empty() {
            embed.insert("author".to_owned(), Value::Object(obj));
        }
    }
    if let Some(footer) = args.get("footer").and_then(Value::as_object) {
        let mut obj = Map::new();
        for k in ["text", "icon_url"] {
            if let Some(v) = footer.get(k).and_then(Value::as_str) {
                obj.insert(k.to_owned(), Value::String(v.to_owned()));
            }
        }
        if !obj.is_empty() {
            embed.insert("footer".to_owned(), Value::Object(obj));
        }
    }
    if let Some(img) = args.get("image") {
        if let Some(url) = img.as_str() {
            embed.insert("image".to_owned(), json!({ "url": url }));
        } else if img.is_object() {
            embed.insert("image".to_owned(), img.clone());
        }
    }
    if let Some(thumb) = args.get("thumbnail") {
        if let Some(url) = thumb.as_str() {
            embed.insert("thumbnail".to_owned(), json!({ "url": url }));
        } else if thumb.is_object() {
            embed.insert("thumbnail".to_owned(), thumb.clone());
        }
    }
    if let Some(fields) = args.get("fields").and_then(Value::as_array) {
        embed.insert("fields".to_owned(), Value::Array(fields.clone()));
    }
    Ok(Value::Object(embed))
}

// ---------------------------------------------------------------------------
// Schemas
// ---------------------------------------------------------------------------

fn schema_empty() -> Value {
    json!({ "type": "object", "properties": {}, "required": [] })
}

fn schema_account_only() -> Value {
    obj_schema(json!({}), &[])
}

fn schema_list_servers() -> Value {
    obj_schema(
        json!({
            "limit": { "type": "integer", "minimum": 1, "maximum": 200 },
            "with_counts": { "type": "boolean" }
        }),
        &[],
    )
}

fn schema_guild_id() -> Value {
    obj_schema(json!({ "guild_id": { "type": "string" } }), &["guild_id"])
}

fn schema_channel_id() -> Value {
    obj_schema(
        json!({ "channel_id": { "type": "string" } }),
        &["channel_id"],
    )
}

fn schema_category_id() -> Value {
    obj_schema(
        json!({ "category_id": { "type": "string" } }),
        &["category_id"],
    )
}

fn schema_list_relationships() -> Value {
    obj_schema(
        json!({
            "type": { "type": ["string", "integer"], "description": "Optional filter: friend (1), blocked (2), incoming (3), outgoing (4)." }
        }),
        &[],
    )
}

fn schema_send_friend_request() -> Value {
    obj_schema(
        json!({
            "user_id": { "type": "string", "description": "Target user ID (omit if using username)." },
            "username": { "type": "string", "description": "Target username (omit if using user_id)." }
        }),
        &[],
    )
}

fn schema_user_id() -> Value {
    obj_schema(json!({ "user_id": { "type": "string" } }), &["user_id"])
}

fn schema_move_guild() -> Value {
    obj_schema(
        json!({
            "guild_id": { "type": "string", "description": "ID of the guild or folder to move." },
            "position": { "type": "string", "enum": ["first", "last", "before", "after"], "description": "Placement relative to the rail or target_id." },
            "target_id": { "type": "string", "description": "Target guild or folder ID when position is before/after." },
            "folder_id": { "type": "string", "description": "If set, move the guild into this folder." }
        }),
        &["guild_id"],
    )
}

fn schema_group_guilds() -> Value {
    obj_schema(
        json!({
            "guild_ids": { "type": "array", "items": { "type": "string" }, "description": "Guild IDs to group together." },
            "folder_id": { "type": "string", "description": "Optional existing folder ID to add the guilds into." },
            "name": { "type": "string", "description": "Optional folder name." },
            "color": { "type": ["string", "integer"], "description": "Optional folder color (#RRGGBB or integer)." }
        }),
        &["guild_ids"],
    )
}

fn schema_ungroup_guild() -> Value {
    obj_schema(
        json!({
            "guild_id": { "type": "string", "description": "Remove this single guild from its folder." },
            "folder_id": { "type": "string", "description": "Dissolve this entire folder." }
        }),
        &[],
    )
}

fn schema_rename_guild_folder() -> Value {
    obj_schema(
        json!({
            "folder_id": { "type": "string" },
            "name": { "type": "string" },
            "color": { "type": ["string", "integer", "null"], "description": "Hex #RRGGBB, RGB integer, or null to clear." }
        }),
        &["folder_id"],
    )
}

fn schema_create_channel() -> Value {
    obj_schema(
        json!({
            "guild_id": { "type": "string" },
            "name": { "type": "string" },
            "type": { "type": "integer", "description": "Channel type (0 text, 2 voice, 4 category, 5 announcement, 13 stage, 15 forum)." },
            "parent_id": { "type": "string" },
            "topic": { "type": "string" },
            "nsfw": { "type": "boolean" },
            "rate_limit_per_user": { "type": "integer", "minimum": 0, "maximum": 21600 },
            "position": { "type": "integer" },
            "bitrate": { "type": "integer" },
            "user_limit": { "type": "integer" }
        }),
        &["guild_id", "name"],
    )
}

fn schema_rename_channel() -> Value {
    obj_schema(
        json!({
            "channel_id": { "type": "string" },
            "name": { "type": "string" }
        }),
        &["channel_id", "name"],
    )
}

fn schema_move_channel() -> Value {
    obj_schema(
        json!({
            "guild_id": { "type": "string" },
            "channel_id": { "type": "string" },
            "position": { "type": "integer" },
            "parent_id": { "type": ["string", "null"] },
            "lock_permissions": { "type": "boolean" }
        }),
        &["guild_id", "channel_id"],
    )
}

fn schema_update_channel() -> Value {
    obj_schema(
        json!({
            "channel_id": { "type": "string" },
            "name": { "type": "string" },
            "topic": { "type": ["string", "null"] },
            "nsfw": { "type": "boolean" },
            "rate_limit_per_user": { "type": "integer", "minimum": 0, "maximum": 21600, "description": "Slowmode in seconds (0-21600)." },
            "position": { "type": "integer" },
            "parent_id": { "type": ["string", "null"] }
        }),
        &["channel_id"],
    )
}

fn schema_create_category() -> Value {
    obj_schema(
        json!({
            "guild_id": { "type": "string" },
            "name": { "type": "string" },
            "position": { "type": "integer" }
        }),
        &["guild_id", "name"],
    )
}

fn schema_rename_category() -> Value {
    obj_schema(
        json!({
            "category_id": { "type": "string" },
            "name": { "type": "string" }
        }),
        &["category_id", "name"],
    )
}

fn schema_read_messages() -> Value {
    obj_schema(
        json!({
            "channel_id": { "type": "string" },
            "amount": { "type": "integer", "minimum": 1, "maximum": 500, "default": 50 },
            "offset": { "type": "integer", "minimum": 0, "default": 0 },
            "before": { "type": "string" },
            "after": { "type": "string" },
            "around": { "type": "string" }
        }),
        &["channel_id"],
    )
}

fn schema_search_messages() -> Value {
    obj_schema(
        json!({
            "guild_id": { "type": "string", "description": "Server ID to search (omit to search a DM channel_id)." },
            "channel_id": { "type": ["string", "array"], "items": { "type": "string" }, "description": "Channel ID(s) to filter within a guild, or a single DM channel ID." },
            "content": { "type": "string", "description": "Text query." },
            "author_id": { "type": ["string", "array"], "items": { "type": "string" }, "description": "User ID(s) (Discord from: filter)." },
            "mentions": { "type": ["string", "array"], "items": { "type": "string" }, "description": "Mentioned user ID(s) (Discord mentions: filter)." },
            "has": { "type": ["string", "array"], "items": { "type": "string" }, "description": "One or more has: filters (image, video, link, file, embed, sound, poll, sticker, snapshot; prefix with - to negate)." },
            "author_type": { "type": ["string", "array"], "items": { "type": "string", "enum": ["user", "bot", "webhook"] }, "description": "Filter by author type (user, bot, webhook)." },
            "pinned": { "type": "boolean", "description": "Filter pinned or unpinned messages." },
            "link_hostname": { "type": ["string", "array"], "items": { "type": "string" }, "description": "Filter links by hostname (e.g. github.com)." },
            "attachment_extension": { "type": ["string", "array"], "items": { "type": "string" }, "description": "Filter attachments by extension (e.g. png, pdf)." },
            "attachment_filename": { "type": ["string", "array"], "items": { "type": "string" }, "description": "Filter attachments by filename." },
            "include_nsfw": { "type": "boolean", "description": "Include NSFW channels in search results." },
            "before": { "type": "string", "description": "Date or ISO-8601 timestamp (YYYY, YYYY-MM, YYYY-MM-DD, or RFC3339) mapped to max_id." },
            "after": { "type": "string", "description": "Date or ISO-8601 timestamp (YYYY, YYYY-MM, YYYY-MM-DD, or RFC3339) mapped to min_id." },
            "during": { "type": "string", "description": "Day, month, or year (YYYY, YYYY-MM, or YYYY-MM-DD) mapped to min_id and max_id." },
            "min_id": { "type": "string", "description": "Lower-bound Discord snowflake ID (overrides after/during start)." },
            "max_id": { "type": "string", "description": "Upper-bound Discord snowflake ID (overrides before/during end)." },
            "sort_by": { "type": "string", "enum": ["timestamp", "relevance"] },
            "sort_order": { "type": "string", "enum": ["desc", "asc"] },
            "offset": { "type": "integer", "minimum": 0, "default": 0 }
        }),
        &[],
    )
}

fn schema_edit_message() -> Value {
    obj_schema(
        json!({
            "channel_id": { "type": "string" },
            "message_id": { "type": "string" },
            "content": { "type": "string" },
            "embeds": { "type": "array", "items": { "type": "object" } }
        }),
        &["channel_id", "message_id"],
    )
}

fn schema_create_thread() -> Value {
    obj_schema(
        json!({
            "channel_id": { "type": "string" },
            "name": { "type": "string" },
            "message_id": { "type": "string", "description": "Optional starter message ID." },
            "auto_archive_duration": { "type": "integer", "enum": [60, 1440, 4320, 10080] },
            "type": { "type": "integer", "description": "Thread type when creating without message_id (11 public, 12 private)." }
        }),
        &["channel_id", "name"],
    )
}

fn schema_list_bans() -> Value {
    obj_schema(
        json!({
            "guild_id": { "type": "string" },
            "limit": { "type": "integer", "minimum": 1, "maximum": 1000 },
            "before": { "type": "string" },
            "after": { "type": "string" }
        }),
        &["guild_id"],
    )
}

fn normalize_invite_code(raw: &str) -> Result<String, String> {
    let trimmed = raw.trim().trim_end_matches('/');
    let code = trimmed
        .rsplit('/')
        .next()
        .unwrap_or(trimmed)
        .split('?')
        .next()
        .unwrap_or(trimmed)
        .trim();
    if code.is_empty() || code.chars().any(|c| c.is_whitespace()) {
        return Err(format!("invalid invite code: {raw}"));
    }
    Ok(code.to_owned())
}

fn schema_create_server() -> Value {
    obj_schema(
        json!({
            "name": { "type": "string", "description": "Server name (2-100 characters)." },
            "icon": { "type": "string", "description": "Optional base64 data URI icon." }
        }),
        &["name"],
    )
}

fn schema_invite_code() -> Value {
    obj_schema(
        json!({
            "code": { "type": "string", "description": "Discord invite code or discord.gg URL." }
        }),
        &["code"],
    )
}

fn schema_list_invites() -> Value {
    obj_schema(
        json!({
            "guild_id": { "type": "string", "description": "Server ID (omit if using channel_id)." },
            "channel_id": { "type": "string", "description": "Channel ID (omit if using guild_id)." }
        }),
        &[],
    )
}

fn schema_create_invite() -> Value {
    obj_schema(
        json!({
            "channel_id": { "type": "string" },
            "max_age": { "type": "integer", "minimum": 0, "maximum": 604800, "description": "Seconds before expiration (0 = never)." },
            "max_uses": { "type": "integer", "minimum": 0, "maximum": 100, "description": "Max uses (0 = unlimited)." },
            "temporary": { "type": "boolean" },
            "unique": { "type": "boolean" }
        }),
        &["channel_id"],
    )
}

fn schema_get_audit_log() -> Value {
    obj_schema(
        json!({
            "guild_id": { "type": "string" },
            "user_id": { "type": "string" },
            "action_type": { "type": "integer" },
            "limit": { "type": "integer", "minimum": 1, "maximum": 100 },
            "before": { "type": "string" }
        }),
        &["guild_id"],
    )
}

fn schema_send_message() -> Value {
    obj_schema(
        json!({
            "channel_id": { "type": "string" },
            "content": { "type": "string" },
            "reply_to_message_id": { "type": "string" },
            "embeds": { "type": "array", "items": { "type": "object" } }
        }),
        &["channel_id"],
    )
}

fn schema_send_dm() -> Value {
    obj_schema(
        json!({
            "user_id": { "type": "string" },
            "content": { "type": "string" },
            "embeds": { "type": "array", "items": { "type": "object" } }
        }),
        &["user_id"],
    )
}

fn schema_send_embed() -> Value {
    obj_schema(
        json!({
            "channel_id": { "type": "string", "description": "Target channel ID (omit if sending DM with user_id)." },
            "user_id": { "type": "string", "description": "Target user ID for a DM (omit if sending to channel_id)." },
            "content": { "type": "string" },
            "title": { "type": "string" },
            "description": { "type": "string" },
            "url": { "type": "string" },
            "color": { "type": ["string", "integer"] },
            "timestamp": { "type": "string" },
            "author": { "type": "object" },
            "footer": { "type": "object" },
            "image": { "type": ["string", "object"] },
            "thumbnail": { "type": ["string", "object"] },
            "fields": { "type": "array", "items": { "type": "object" } }
        }),
        &[],
    )
}

fn schema_delete_message() -> Value {
    obj_schema(
        json!({
            "channel_id": { "type": "string" },
            "message_id": { "type": "string" }
        }),
        &["channel_id", "message_id"],
    )
}

fn schema_purge_messages() -> Value {
    obj_schema(
        json!({
            "channel_id": { "type": "string" },
            "scan_limit": { "type": "integer", "minimum": 1, "maximum": 500, "default": 100 },
            "is_bot": { "type": "boolean" },
            "user_id": { "type": "string" },
            "has_link": { "type": "boolean" },
            "has_embed": { "type": "boolean" },
            "has_attachment": { "type": "boolean" },
            "before": { "type": "string" },
            "dry_run": { "type": "boolean", "default": false }
        }),
        &["channel_id"],
    )
}

fn schema_reaction() -> Value {
    obj_schema(
        json!({
            "channel_id": { "type": "string" },
            "message_id": { "type": "string" },
            "emoji": { "type": "string", "description": "Unicode emoji or custom name:id." }
        }),
        &["channel_id", "message_id", "emoji"],
    )
}

fn schema_remove_reaction() -> Value {
    obj_schema(
        json!({
            "channel_id": { "type": "string" },
            "message_id": { "type": "string" },
            "emoji": { "type": "string" },
            "user_id": { "type": "string", "description": "Omit or pass @me to remove own reaction." }
        }),
        &["channel_id", "message_id", "emoji"],
    )
}

fn schema_clear_reactions() -> Value {
    obj_schema(
        json!({
            "channel_id": { "type": "string" },
            "message_id": { "type": "string" },
            "emoji": { "type": "string", "description": "Optional emoji to clear; omit to clear all reactions." }
        }),
        &["channel_id", "message_id"],
    )
}

fn schema_guild_role() -> Value {
    obj_schema(
        json!({
            "guild_id": { "type": "string" },
            "role_id": { "type": "string" }
        }),
        &["guild_id", "role_id"],
    )
}

fn schema_create_role() -> Value {
    obj_schema(
        json!({
            "guild_id": { "type": "string" },
            "name": { "type": "string" },
            "permissions": { "type": ["string", "integer"] },
            "color": { "type": ["string", "integer"] },
            "hoist": { "type": "boolean" },
            "mentionable": { "type": "boolean" }
        }),
        &["guild_id"],
    )
}

fn schema_rename_role() -> Value {
    obj_schema(
        json!({
            "guild_id": { "type": "string" },
            "role_id": { "type": "string" },
            "name": { "type": "string" }
        }),
        &["guild_id", "role_id", "name"],
    )
}

fn schema_edit_role() -> Value {
    obj_schema(
        json!({
            "guild_id": { "type": "string" },
            "role_id": { "type": "string" },
            "name": { "type": "string" },
            "permissions": { "type": ["string", "integer"] },
            "color": { "type": ["string", "integer", "null"] },
            "hoist": { "type": "boolean" },
            "mentionable": { "type": "boolean" }
        }),
        &["guild_id", "role_id"],
    )
}

fn schema_set_role_permissions() -> Value {
    obj_schema(
        json!({
            "guild_id": { "type": "string" },
            "role_id": { "type": "string" },
            "permissions": { "type": ["string", "integer"] }
        }),
        &["guild_id", "role_id", "permissions"],
    )
}

fn schema_member_role() -> Value {
    obj_schema(
        json!({
            "guild_id": { "type": "string" },
            "user_id": { "type": "string" },
            "role_id": { "type": "string" }
        }),
        &["guild_id", "user_id", "role_id"],
    )
}

fn schema_list_members() -> Value {
    obj_schema(
        json!({
            "guild_id": { "type": "string" },
            "search": { "type": "string" },
            "limit": { "type": "integer", "minimum": 1, "maximum": 1000, "default": 50 },
            "after": { "type": "string" }
        }),
        &["guild_id"],
    )
}

fn schema_guild_user() -> Value {
    obj_schema(
        json!({
            "guild_id": { "type": "string" },
            "user_id": { "type": "string" },
            "reason": { "type": "string", "description": "Optional audit log reason." }
        }),
        &["guild_id", "user_id"],
    )
}

fn schema_ban_member() -> Value {
    obj_schema(
        json!({
            "guild_id": { "type": "string" },
            "user_id": { "type": "string" },
            "delete_message_seconds": { "type": "integer", "minimum": 0, "maximum": 604800 },
            "reason": { "type": "string", "description": "Optional audit log reason." }
        }),
        &["guild_id", "user_id"],
    )
}

fn schema_set_nickname() -> Value {
    obj_schema(
        json!({
            "guild_id": { "type": "string" },
            "user_id": { "type": "string" },
            "nickname": { "type": ["string", "null"] }
        }),
        &["guild_id", "user_id"],
    )
}

fn schema_timeout_member() -> Value {
    obj_schema(
        json!({
            "guild_id": { "type": "string" },
            "user_id": { "type": "string" },
            "duration_seconds": { "type": "integer", "minimum": 0, "maximum": 2419200 },
            "until": { "type": ["string", "null"], "description": "ISO-8601 timestamp or null to clear timeout." },
            "reason": { "type": "string", "description": "Optional audit log reason." }
        }),
        &["guild_id", "user_id"],
    )
}

fn schema_channel_permission() -> Value {
    obj_schema(
        json!({
            "channel_id": { "type": "string" },
            "overwrite_id": { "type": "string", "description": "Role ID or member user ID." },
            "type": { "type": "integer", "enum": [0, 1], "description": "0 = role, 1 = member." },
            "allow": { "type": ["string", "integer", "array"], "items": { "type": "string" }, "description": "Bitfield or permission name(s) to allow (e.g. [\"VIEW_CHANNEL\", \"SEND_MESSAGES\"])." },
            "deny": { "type": ["string", "integer", "array"], "items": { "type": "string" }, "description": "Bitfield or permission name(s) to deny." },
            "clear": { "type": ["string", "integer", "array"], "items": { "type": "string" }, "description": "For add_channel_permission: bitfield or permission name(s) to reset back to neutral/inherit." },
            "allow_names": { "type": "array", "items": { "type": "string" }, "description": "Alias for allow using named permission flags." },
            "deny_names": { "type": "array", "items": { "type": "string" }, "description": "Alias for deny using named permission flags." },
            "clear_names": { "type": "array", "items": { "type": "string" }, "description": "Alias for clear using named permission flags." }
        }),
        &["channel_id", "overwrite_id", "type"],
    )
}

fn schema_thread_id() -> Value {
    obj_schema(
        json!({ "thread_id": { "type": "string" } }),
        &["thread_id"],
    )
}

fn schema_archive_thread() -> Value {
    obj_schema(
        json!({
            "thread_id": { "type": "string" },
            "archived": { "type": "boolean", "default": true },
            "locked": { "type": "boolean" }
        }),
        &["thread_id"],
    )
}

fn schema_create_webhook() -> Value {
    obj_schema(
        json!({
            "channel_id": { "type": "string" },
            "name": { "type": "string" }
        }),
        &["channel_id", "name"],
    )
}

fn schema_webhook_id() -> Value {
    obj_schema(
        json!({ "webhook_id": { "type": "string" } }),
        &["webhook_id"],
    )
}

fn schema_execute_webhook() -> Value {
    obj_schema(
        json!({
            "webhook_id": { "type": "string" },
            "token": { "type": "string" },
            "content": { "type": "string" },
            "username": { "type": "string" },
            "avatar_url": { "type": "string" },
            "embeds": { "type": "array", "items": { "type": "object" } }
        }),
        &["webhook_id", "token"],
    )
}

fn schema_rename_emoji() -> Value {
    obj_schema(
        json!({
            "guild_id": { "type": "string" },
            "emoji_id": { "type": "string" },
            "name": { "type": "string" }
        }),
        &["guild_id", "emoji_id", "name"],
    )
}

fn schema_guild_emoji() -> Value {
    obj_schema(
        json!({
            "guild_id": { "type": "string" },
            "emoji_id": { "type": "string" }
        }),
        &["guild_id", "emoji_id"],
    )
}

fn schema_create_scheduled_event() -> Value {
    obj_schema(
        json!({
            "guild_id": { "type": "string" },
            "name": { "type": "string" },
            "scheduled_start_time": { "type": "string", "description": "ISO-8601 start timestamp." },
            "scheduled_end_time": { "type": "string", "description": "ISO-8601 end timestamp (required for external events)." },
            "entity_type": { "type": "integer", "enum": [1, 2, 3], "description": "1 = stage, 2 = voice, 3 = external." },
            "channel_id": { "type": "string" },
            "location": { "type": "string", "description": "Location string for external events (entity_type = 3)." },
            "description": { "type": "string" },
            "privacy_level": { "type": "integer", "default": 2 }
        }),
        &["guild_id", "name", "scheduled_start_time", "entity_type"],
    )
}

fn schema_guild_event() -> Value {
    obj_schema(
        json!({
            "guild_id": { "type": "string" },
            "event_id": { "type": "string" }
        }),
        &["guild_id", "event_id"],
    )
}

fn schema_move_member_voice() -> Value {
    obj_schema(
        json!({
            "guild_id": { "type": "string" },
            "user_id": { "type": "string" },
            "channel_id": { "type": ["string", "null"], "description": "Target voice channel ID, or null to disconnect." }
        }),
        &["guild_id", "user_id"],
    )
}

fn schema_voice_mute() -> Value {
    obj_schema(
        json!({
            "guild_id": { "type": "string" },
            "user_id": { "type": "string" },
            "mute": { "type": "boolean" }
        }),
        &["guild_id", "user_id", "mute"],
    )
}

fn schema_voice_deafen() -> Value {
    obj_schema(
        json!({
            "guild_id": { "type": "string" },
            "user_id": { "type": "string" },
            "deaf": { "type": "boolean" }
        }),
        &["guild_id", "user_id", "deaf"],
    )
}

fn schema_set_user_note() -> Value {
    obj_schema(
        json!({
            "user_id": { "type": "string" },
            "note": { "type": "string", "description": "Note text (empty string clears)." }
        }),
        &["user_id"],
    )
}

fn schema_edit_server() -> Value {
    obj_schema(
        json!({
            "guild_id": { "type": "string" },
            "name": { "type": "string" },
            "description": { "type": ["string", "null"] },
            "verification_level": { "type": "integer", "minimum": 0, "maximum": 4 },
            "afk_channel_id": { "type": ["string", "null"] },
            "afk_timeout": { "type": "integer" }
        }),
        &["guild_id"],
    )
}

fn schema_remove_channel_permission() -> Value {
    obj_schema(
        json!({
            "channel_id": { "type": "string" },
            "overwrite_id": { "type": "string" }
        }),
        &["channel_id", "overwrite_id"],
    )
}

// ---------------------------------------------------------------------------
// Handlers
// ---------------------------------------------------------------------------

fn handle_list_servers(ctx: ToolCtx, args: Value) -> BoxToolFuture {
    Box::pin(async move {
        let mut params = Vec::new();
        if let Some(limit) = args.get("limit").and_then(Value::as_u64) {
            params.push(format!("limit={}", limit.clamp(1, 200)));
        }
        if args.get("with_counts").and_then(Value::as_bool).unwrap_or(true) {
            params.push("with_counts=true".to_owned());
        }
        let route = if params.is_empty() {
            "/users/@me/guilds".to_owned()
        } else {
            format!("/users/@me/guilds?{}", params.join("&"))
        };
        rest(&ctx, Method::GET, &route, None).await
    })
}

fn handle_get_server(ctx: ToolCtx, args: Value) -> BoxToolFuture {
    Box::pin(async move {
        let guild_id = req_id(&args, "guild_id")?;
        rest(
            &ctx,
            Method::GET,
            &format!("/guilds/{guild_id}?with_counts=true"),
            None,
        )
        .await
    })
}

fn handle_list_guild_folders(ctx: ToolCtx, _args: Value) -> BoxToolFuture {
    Box::pin(async move {
        let (_raw, folders, names) = fetch_folders_and_guilds(&ctx).await?;
        Ok(folders_to_json(&folders, &names))
    })
}

fn handle_move_guild(ctx: ToolCtx, args: Value) -> BoxToolFuture {
    Box::pin(async move {
        let source_id = req_id(&args, "guild_id")?;
        let position = args.get("position").and_then(Value::as_str);
        let target_id = opt_id(&args, "target_id")?;
        let folder_id = opt_id(&args, "folder_id")?;
        let (raw, mut folders, names) = fetch_folders_and_guilds(&ctx).await?;
        apply_move_guild(&mut folders, source_id, position, target_id, folder_id)?;
        save_folders(&ctx, &raw, &folders).await?;
        Ok(folders_to_json(&folders, &names))
    })
}

fn handle_group_guilds(ctx: ToolCtx, args: Value) -> BoxToolFuture {
    Box::pin(async move {
        let raw_ids = args
            .get("guild_ids")
            .and_then(Value::as_array)
            .ok_or_else(|| "missing required array argument: guild_ids".to_owned())?;
        let mut guild_ids = Vec::new();
        for item in raw_ids {
            if let Some(s) = item.as_str() {
                guild_ids.push(
                    s.trim()
                        .parse::<u64>()
                        .map_err(|_| format!("invalid guild_id: {s}"))?,
                );
            } else if let Some(n) = item.as_u64() {
                guild_ids.push(n);
            }
        }
        let folder_id = opt_id(&args, "folder_id")?;
        let name = args.get("name").and_then(Value::as_str);
        let color = match args.get("color") {
            Some(v) => parse_color(v)?,
            None => None,
        };
        let (raw, mut folders, names) = fetch_folders_and_guilds(&ctx).await?;
        let result_folder_id =
            apply_group_guilds(&mut folders, &guild_ids, folder_id, name, color)?;
        save_folders(&ctx, &raw, &folders).await?;
        Ok(json!({
            "folder_id": result_folder_id.to_string(),
            "rail": folders_to_json(&folders, &names),
        }))
    })
}

fn handle_ungroup_guild(ctx: ToolCtx, args: Value) -> BoxToolFuture {
    Box::pin(async move {
        let guild_id = opt_id(&args, "guild_id")?;
        let folder_id = opt_id(&args, "folder_id")?;
        let (raw, mut folders, names) = fetch_folders_and_guilds(&ctx).await?;
        let summary = apply_ungroup_guild(&mut folders, guild_id, folder_id)?;
        save_folders(&ctx, &raw, &folders).await?;
        Ok(json!({
            "result": summary,
            "rail": folders_to_json(&folders, &names),
        }))
    })
}

fn handle_rename_guild_folder(ctx: ToolCtx, args: Value) -> BoxToolFuture {
    Box::pin(async move {
        let folder_id = req_id(&args, "folder_id")?;
        let (raw, mut folders, names) = fetch_folders_and_guilds(&ctx).await?;
        let existing = folders
            .folder(folder_id)
            .ok_or_else(|| format!("folder {folder_id} not found"))?;
        let next_name = args
            .get("name")
            .and_then(Value::as_str)
            .map(str::to_owned)
            .unwrap_or_else(|| existing.name.clone().unwrap_or_default());
        let next_color = match args.get("color") {
            Some(v) => parse_color(v)?,
            None => existing.color,
        };
        folders.set_folder_look(folder_id, &next_name, next_color);
        save_folders(&ctx, &raw, &folders).await?;
        Ok(folders_to_json(&folders, &names))
    })
}

fn handle_list_channels(ctx: ToolCtx, args: Value) -> BoxToolFuture {
    Box::pin(async move {
        let guild_id = req_id(&args, "guild_id")?;
        let mut channels = rest(&ctx, Method::GET, &format!("/guilds/{guild_id}/channels"), None).await?;
        if let Some(arr) = channels.as_array_mut() {
            arr.sort_by_key(|c| c["position"].as_i64().unwrap_or(0));
        }
        Ok(channels)
    })
}

fn handle_create_channel(ctx: ToolCtx, args: Value) -> BoxToolFuture {
    Box::pin(async move {
        let guild_id = req_id(&args, "guild_id")?;
        let name = req_str(&args, "name")?;
        let mut body = Map::new();
        body.insert("name".to_owned(), Value::String(name));
        body.insert(
            "type".to_owned(),
            json!(args.get("type").and_then(Value::as_u64).unwrap_or(0)),
        );
        for key in ["parent_id", "topic"] {
            if let Some(v) = args.get(key)
                && !v.is_null()
            {
                body.insert(key.to_owned(), v.clone());
            }
        }
        for key in ["nsfw", "position", "bitrate", "user_limit"] {
            if let Some(v) = args.get(key) {
                body.insert(key.to_owned(), v.clone());
            }
        }
        if let Some(slow) = args.get("rate_limit_per_user").and_then(Value::as_u64) {
            if slow > 21600 {
                return Err("rate_limit_per_user must be between 0 and 21600 seconds".to_owned());
            }
            body.insert("rate_limit_per_user".to_owned(), json!(slow));
        }
        rest(
            &ctx,
            Method::POST,
            &format!("/guilds/{guild_id}/channels"),
            Some(&Value::Object(body)),
        )
        .await
    })
}

fn handle_delete_channel(ctx: ToolCtx, args: Value) -> BoxToolFuture {
    Box::pin(async move {
        let channel_id = req_id(&args, "channel_id")?;
        rest(&ctx, Method::DELETE, &format!("/channels/{channel_id}"), None).await
    })
}

fn handle_rename_channel(ctx: ToolCtx, args: Value) -> BoxToolFuture {
    Box::pin(async move {
        let channel_id = req_id(&args, "channel_id")?;
        let name = req_str(&args, "name")?;
        rest(
            &ctx,
            Method::PATCH,
            &format!("/channels/{channel_id}"),
            Some(&json!({ "name": name })),
        )
        .await
    })
}

fn handle_move_channel(ctx: ToolCtx, args: Value) -> BoxToolFuture {
    Box::pin(async move {
        let guild_id = req_id(&args, "guild_id")?;
        let channel_id = req_id(&args, "channel_id")?;
        let mut entry = Map::new();
        entry.insert("id".to_owned(), Value::String(channel_id.to_string()));
        if let Some(pos) = args.get("position") {
            entry.insert("position".to_owned(), pos.clone());
        }
        if let Some(parent) = args.get("parent_id") {
            entry.insert("parent_id".to_owned(), parent.clone());
        }
        if let Some(lock) = args.get("lock_permissions") {
            entry.insert("lock_permissions".to_owned(), lock.clone());
        }
        let body = Value::Array(vec![Value::Object(entry)]);
        rest(
            &ctx,
            Method::PATCH,
            &format!("/guilds/{guild_id}/channels"),
            Some(&body),
        )
        .await?;
        Ok(json!({ "moved": channel_id.to_string(), "guild_id": guild_id.to_string() }))
    })
}

fn handle_update_channel(ctx: ToolCtx, args: Value) -> BoxToolFuture {
    Box::pin(async move {
        let channel_id = req_id(&args, "channel_id")?;
        let mut body = Map::new();
        for key in ["name", "topic", "nsfw", "position", "parent_id"] {
            if let Some(v) = args.get(key) {
                body.insert(key.to_owned(), v.clone());
            }
        }
        if let Some(slow) = args.get("rate_limit_per_user").and_then(Value::as_u64) {
            if slow > 21600 {
                return Err("rate_limit_per_user must be between 0 and 21600 seconds".to_owned());
            }
            body.insert("rate_limit_per_user".to_owned(), json!(slow));
        }
        if body.is_empty() {
            return Err("no fields provided to update".to_owned());
        }
        rest(
            &ctx,
            Method::PATCH,
            &format!("/channels/{channel_id}"),
            Some(&Value::Object(body)),
        )
        .await
    })
}

fn handle_create_category(ctx: ToolCtx, args: Value) -> BoxToolFuture {
    Box::pin(async move {
        let guild_id = req_id(&args, "guild_id")?;
        let name = req_str(&args, "name")?;
        let mut body = json!({ "name": name, "type": 4 });
        if let Some(pos) = args.get("position") {
            body["position"] = pos.clone();
        }
        rest(
            &ctx,
            Method::POST,
            &format!("/guilds/{guild_id}/channels"),
            Some(&body),
        )
        .await
    })
}

fn handle_rename_category(ctx: ToolCtx, args: Value) -> BoxToolFuture {
    Box::pin(async move {
        let category_id = req_id(&args, "category_id")?;
        let name = req_str(&args, "name")?;
        rest(
            &ctx,
            Method::PATCH,
            &format!("/channels/{category_id}"),
            Some(&json!({ "name": name })),
        )
        .await
    })
}

fn handle_delete_category(ctx: ToolCtx, args: Value) -> BoxToolFuture {
    Box::pin(async move {
        let category_id = req_id(&args, "category_id")?;
        rest(
            &ctx,
            Method::DELETE,
            &format!("/channels/{category_id}"),
            None,
        )
        .await
    })
}

fn handle_list_dms(ctx: ToolCtx, _args: Value) -> BoxToolFuture {
    Box::pin(async move { rest(&ctx, Method::GET, "/users/@me/channels", None).await })
}

fn discord_snowflake(millis: i64) -> u64 {
    const DISCORD_EPOCH: i64 = 1_420_070_400_000;
    ((millis - DISCORD_EPOCH).max(0) as u64) << 22
}

fn date_to_snowflake(raw: &str, end_exclusive: bool) -> Result<u64, String> {
    use chrono::{DateTime, NaiveDate, TimeZone, Utc};
    let s = raw.trim();
    if let Ok(dt) = DateTime::parse_from_rfc3339(s) {
        return Ok(discord_snowflake(dt.timestamp_millis()));
    }
    if s.len() == 4 && s.bytes().all(|b| b.is_ascii_digit()) {
        let year = s.parse::<i32>().map_err(|_| format!("invalid year: {s}"))?;
        let (y, m) = if end_exclusive {
            (year + 1, 1)
        } else {
            (year, 1)
        };
        let date = NaiveDate::from_ymd_opt(y, m, 1)
            .ok_or_else(|| format!("invalid year: {s}"))?;
        let dt = Utc.from_utc_datetime(&date.and_hms_opt(0, 0, 0).unwrap());
        return Ok(discord_snowflake(dt.timestamp_millis()));
    }
    if s.len() == 7 && s.as_bytes()[4] == b'-' {
        let year = s[..4]
            .parse::<i32>()
            .map_err(|_| format!("invalid month: {s}"))?;
        let month = s[5..7]
            .parse::<u32>()
            .map_err(|_| format!("invalid month: {s}"))?;
        let (y, m) = if end_exclusive {
            if month == 12 {
                (year + 1, 1)
            } else {
                (year, month + 1)
            }
        } else {
            (year, month)
        };
        let date = NaiveDate::from_ymd_opt(y, m, 1)
            .ok_or_else(|| format!("invalid month: {s}"))?;
        let dt = Utc.from_utc_datetime(&date.and_hms_opt(0, 0, 0).unwrap());
        return Ok(discord_snowflake(dt.timestamp_millis()));
    }
    if let Ok(date) = NaiveDate::parse_from_str(s, "%Y-%m-%d") {
        let target = if end_exclusive {
            date.succ_opt()
                .ok_or_else(|| format!("date out of range: {s}"))?
        } else {
            date
        };
        let dt = Utc.from_utc_datetime(&target.and_hms_opt(0, 0, 0).unwrap());
        return Ok(discord_snowflake(dt.timestamp_millis()));
    }
    Err(format!(
        "invalid date \"{s}\": expected YYYY, YYYY-MM, YYYY-MM-DD, or RFC3339 timestamp"
    ))
}

fn push_str_or_array(args: &Value, key: &str, param: &str, q: &mut Vec<String>) {
    match args.get(key) {
        Some(Value::String(s)) => {
            let trimmed = s.trim();
            if !trimmed.is_empty() {
                q.push(format!(
                    "{param}={}",
                    crate::plugins::encode_query_component(trimmed)
                ));
            }
        }
        Some(Value::Array(items)) => {
            for item in items {
                if let Some(s) = item.as_str() {
                    let trimmed = s.trim();
                    if !trimmed.is_empty() {
                        q.push(format!(
                            "{param}={}",
                            crate::plugins::encode_query_component(trimmed)
                        ));
                    }
                }
            }
        }
        _ => {}
    }
}

pub(crate) fn build_search_route(args: &Value) -> Result<String, String> {
    let guild_id = opt_id(args, "guild_id")?;
    let mut q = Vec::new();
    if let Some(content) = args
        .get("content")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        q.push(format!(
            "content={}",
            crate::plugins::encode_query_component(content)
        ));
    }
    push_str_or_array(args, "author_id", "author_id", &mut q);
    push_str_or_array(args, "mentions", "mentions", &mut q);
    push_str_or_array(args, "has", "has", &mut q);
    push_str_or_array(args, "author_type", "author_type", &mut q);
    push_str_or_array(args, "link_hostname", "link_hostname", &mut q);
    push_str_or_array(args, "attachment_extension", "attachment_extension", &mut q);
    push_str_or_array(args, "attachment_filename", "attachment_filename", &mut q);

    if let Some(pinned) = args.get("pinned").and_then(Value::as_bool) {
        q.push(format!("pinned={pinned}"));
    }
    if let Some(nsfw) = args.get("include_nsfw").and_then(Value::as_bool) {
        q.push(format!("include_nsfw={nsfw}"));
    }

    let mut min_id = opt_id(args, "min_id")?;
    let mut max_id = opt_id(args, "max_id")?;
    if let Some(during) = args
        .get("during")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        if min_id.is_none() {
            min_id = Some(date_to_snowflake(during, false)?);
        }
        if max_id.is_none() {
            max_id = Some(date_to_snowflake(during, true)?);
        }
    }
    if let Some(after) = args
        .get("after")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        && min_id.is_none()
    {
        min_id = Some(date_to_snowflake(after, false)?);
    }
    if let Some(before) = args
        .get("before")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        && max_id.is_none()
    {
        max_id = Some(date_to_snowflake(before, false)?);
    }
    if let Some(id) = min_id {
        q.push(format!("min_id={id}"));
    }
    if let Some(id) = max_id {
        q.push(format!("max_id={id}"));
    }

    if let Some(sort_by) = args
        .get("sort_by")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        q.push(format!(
            "sort_by={}",
            crate::plugins::encode_query_component(sort_by)
        ));
    }
    if let Some(sort_order) = args
        .get("sort_order")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        q.push(format!(
            "sort_order={}",
            crate::plugins::encode_query_component(sort_order)
        ));
    }
    if let Some(offset) = args.get("offset").and_then(Value::as_u64)
        && offset > 0
    {
        q.push(format!("offset={offset}"));
    }

    let base = if let Some(gid) = guild_id {
        push_str_or_array(args, "channel_id", "channel_id", &mut q);
        format!("/guilds/{gid}/messages/search")
    } else if let Some(cid) = opt_id(args, "channel_id")? {
        format!("/channels/{cid}/messages/search")
    } else {
        return Err("provide guild_id or channel_id to search".to_owned());
    };
    Ok(if q.is_empty() {
        base
    } else {
        format!("{base}?{}", q.join("&"))
    })
}

fn handle_search_messages(ctx: ToolCtx, args: Value) -> BoxToolFuture {
    Box::pin(async move {
        let route = build_search_route(&args)?;
        rest(&ctx, Method::GET, &route, None).await
    })
}

fn handle_edit_message(ctx: ToolCtx, args: Value) -> BoxToolFuture {
    Box::pin(async move {
        let channel_id = req_id(&args, "channel_id")?;
        let message_id = req_id(&args, "message_id")?;
        let mut body = Map::new();
        if let Some(content) = args.get("content") {
            body.insert("content".to_owned(), content.clone());
        }
        if let Some(embeds) = args.get("embeds") {
            body.insert("embeds".to_owned(), embeds.clone());
        }
        if body.is_empty() {
            return Err("provide content and/or embeds to edit".to_owned());
        }
        rest(
            &ctx,
            Method::PATCH,
            &format!("/channels/{channel_id}/messages/{message_id}"),
            Some(&Value::Object(body)),
        )
        .await
    })
}

fn handle_list_pins(ctx: ToolCtx, args: Value) -> BoxToolFuture {
    Box::pin(async move {
        let channel_id = req_id(&args, "channel_id")?;
        rest(&ctx, Method::GET, &format!("/channels/{channel_id}/pins"), None).await
    })
}

fn handle_pin_message(ctx: ToolCtx, args: Value) -> BoxToolFuture {
    Box::pin(async move {
        let channel_id = req_id(&args, "channel_id")?;
        let message_id = req_id(&args, "message_id")?;
        rest(
            &ctx,
            Method::PUT,
            &format!("/channels/{channel_id}/pins/{message_id}"),
            None,
        )
        .await
    })
}

fn handle_unpin_message(ctx: ToolCtx, args: Value) -> BoxToolFuture {
    Box::pin(async move {
        let channel_id = req_id(&args, "channel_id")?;
        let message_id = req_id(&args, "message_id")?;
        rest(
            &ctx,
            Method::DELETE,
            &format!("/channels/{channel_id}/pins/{message_id}"),
            None,
        )
        .await
    })
}

fn handle_create_thread(ctx: ToolCtx, args: Value) -> BoxToolFuture {
    Box::pin(async move {
        let channel_id = req_id(&args, "channel_id")?;
        let name = req_str(&args, "name")?;
        let mut body = Map::new();
        body.insert("name".to_owned(), Value::String(name));
        if let Some(dur) = args.get("auto_archive_duration") {
            body.insert("auto_archive_duration".to_owned(), dur.clone());
        }
        let route = if let Some(message_id) = opt_id(&args, "message_id")? {
            format!("/channels/{channel_id}/messages/{message_id}/threads")
        } else {
            if let Some(t) = args.get("type") {
                body.insert("type".to_owned(), t.clone());
            }
            format!("/channels/{channel_id}/threads")
        };
        rest(&ctx, Method::POST, &route, Some(&Value::Object(body))).await
    })
}

fn handle_read_messages(ctx: ToolCtx, args: Value) -> BoxToolFuture {
    Box::pin(async move {
        let channel_id = req_id(&args, "channel_id")?;
        let amount = args
            .get("amount")
            .and_then(Value::as_u64)
            .unwrap_or(50)
            .clamp(1, 500) as usize;
        let offset = args
            .get("offset")
            .and_then(Value::as_u64)
            .unwrap_or(0)
            .min(2000) as usize;
        let mut before = args.get("before").and_then(Value::as_str).map(str::to_owned);
        let after = args.get("after").and_then(Value::as_str).map(str::to_owned);
        let around = args.get("around").and_then(Value::as_str).map(str::to_owned);

        if after.is_some() || around.is_some() {
            let mut q = vec![format!("limit={}", amount.min(100))];
            if let Some(a) = after {
                q.push(format!("after={a}"));
            }
            if let Some(a) = around {
                q.push(format!("around={a}"));
            }
            let msgs = rest(
                &ctx,
                Method::GET,
                &format!("/channels/{channel_id}/messages?{}", q.join("&")),
                None,
            )
            .await?;
            return Ok(json!({ "messages": msgs }));
        }

        let target = offset + amount;
        let mut collected = Vec::new();
        while collected.len() < target {
            let batch_limit = (target - collected.len()).min(100);
            let mut q = vec![format!("limit={batch_limit}")];
            if let Some(ref b) = before {
                q.push(format!("before={b}"));
            }
            let page = rest(
                &ctx,
                Method::GET,
                &format!("/channels/{channel_id}/messages?{}", q.join("&")),
                None,
            )
            .await?;
            let Some(arr) = page.as_array() else {
                break;
            };
            if arr.is_empty() {
                break;
            }
            before = arr
                .last()
                .and_then(|m| m["id"].as_str())
                .map(str::to_owned);
            collected.extend(arr.iter().cloned());
            if arr.len() < batch_limit || before.is_none() {
                break;
            }
        }
        let sliced: Vec<Value> = collected.into_iter().skip(offset).take(amount).collect();
        Ok(json!({
            "messages": sliced,
            "count": sliced.len(),
            "offset": offset,
        }))
    })
}

fn handle_send_message(ctx: ToolCtx, args: Value) -> BoxToolFuture {
    Box::pin(async move {
        let channel_id = req_id(&args, "channel_id")?;
        let mut body = Map::new();
        if let Some(content) = args.get("content").and_then(Value::as_str) {
            body.insert("content".to_owned(), Value::String(content.to_owned()));
        }
        if let Some(embeds) = args.get("embeds").and_then(Value::as_array) {
            body.insert("embeds".to_owned(), Value::Array(embeds.clone()));
        }
        if let Some(reply_id) = opt_id(&args, "reply_to_message_id")? {
            body.insert(
                "message_reference".to_owned(),
                json!({ "message_id": reply_id.to_string() }),
            );
        }
        if !body.contains_key("content") && !body.contains_key("embeds") {
            return Err("provide content and/or embeds".to_owned());
        }
        body.insert("nonce".to_owned(), Value::String(crate::net::nonce()));
        rest(
            &ctx,
            Method::POST,
            &format!("/channels/{channel_id}/messages"),
            Some(&Value::Object(body)),
        )
        .await
    })
}

fn handle_send_dm(ctx: ToolCtx, args: Value) -> BoxToolFuture {
    Box::pin(async move {
        let user_id = req_id(&args, "user_id")?;
        let dm = rest(
            &ctx,
            Method::POST,
            "/users/@me/channels",
            Some(&json!({ "recipients": [user_id.to_string()] })),
        )
        .await?;
        let channel_id = dm["id"]
            .as_str()
            .ok_or_else(|| "failed to open DM channel".to_owned())?;
        let mut body = Map::new();
        if let Some(content) = args.get("content").and_then(Value::as_str) {
            body.insert("content".to_owned(), Value::String(content.to_owned()));
        }
        if let Some(embeds) = args.get("embeds").and_then(Value::as_array) {
            body.insert("embeds".to_owned(), Value::Array(embeds.clone()));
        }
        if !body.contains_key("content") && !body.contains_key("embeds") {
            return Err("provide content and/or embeds".to_owned());
        }
        body.insert("nonce".to_owned(), Value::String(crate::net::nonce()));
        rest(
            &ctx,
            Method::POST,
            &format!("/channels/{channel_id}/messages"),
            Some(&Value::Object(body)),
        )
        .await
    })
}

fn handle_send_embed(ctx: ToolCtx, args: Value) -> BoxToolFuture {
    Box::pin(async move {
        let embed = build_embed(&args)?;
        let channel_id = if let Some(cid) = opt_id(&args, "channel_id")? {
            cid.to_string()
        } else if let Some(uid) = opt_id(&args, "user_id")? {
            let dm = rest(
                &ctx,
                Method::POST,
                "/users/@me/channels",
                Some(&json!({ "recipients": [uid.to_string()] })),
            )
            .await?;
            dm["id"]
                .as_str()
                .ok_or_else(|| "failed to open DM channel".to_owned())?
                .to_owned()
        } else {
            return Err("provide either channel_id or user_id".to_owned());
        };
        let mut body = json!({
            "embeds": [embed],
            "nonce": crate::net::nonce(),
        });
        if let Some(content) = args.get("content").and_then(Value::as_str) {
            body["content"] = Value::String(content.to_owned());
        }
        rest(
            &ctx,
            Method::POST,
            &format!("/channels/{channel_id}/messages"),
            Some(&body),
        )
        .await
    })
}

fn handle_delete_message(ctx: ToolCtx, args: Value) -> BoxToolFuture {
    Box::pin(async move {
        let channel_id = req_id(&args, "channel_id")?;
        let message_id = req_id(&args, "message_id")?;
        rest(
            &ctx,
            Method::DELETE,
            &format!("/channels/{channel_id}/messages/{message_id}"),
            None,
        )
        .await
    })
}

fn handle_purge_messages(ctx: ToolCtx, args: Value) -> BoxToolFuture {
    Box::pin(async move {
        let channel_id = req_id(&args, "channel_id")?;
        let scan_limit = args
            .get("scan_limit")
            .and_then(Value::as_u64)
            .unwrap_or(100)
            .clamp(1, 500) as usize;
        let is_bot = args.get("is_bot").and_then(Value::as_bool);
        let user_id = args.get("user_id").and_then(Value::as_str).map(str::to_owned);
        let has_link = args.get("has_link").and_then(Value::as_bool);
        let has_embed = args.get("has_embed").and_then(Value::as_bool);
        let has_attachment = args.get("has_attachment").and_then(Value::as_bool);
        let dry_run = args.get("dry_run").and_then(Value::as_bool).unwrap_or(false);
        let mut before = args.get("before").and_then(Value::as_str).map(str::to_owned);

        let mut scanned = 0usize;
        let mut matched_ids = Vec::new();
        let mut seen = BTreeSet::new();

        while scanned < scan_limit {
            let batch_limit = (scan_limit - scanned).min(100);
            let mut q = vec![format!("limit={batch_limit}")];
            if let Some(ref b) = before {
                q.push(format!("before={b}"));
            }
            let page = rest(
                &ctx,
                Method::GET,
                &format!("/channels/{channel_id}/messages?{}", q.join("&")),
                None,
            )
            .await?;
            let Some(arr) = page.as_array() else {
                break;
            };
            if arr.is_empty() {
                break;
            }
            for msg in arr {
                let Some(id) = msg["id"].as_str() else {
                    continue;
                };
                if !seen.insert(id.to_owned()) {
                    continue;
                }
                scanned += 1;
                if message_matches_purge_filters(
                    msg,
                    is_bot,
                    user_id.as_deref(),
                    has_link,
                    has_embed,
                    has_attachment,
                ) {
                    matched_ids.push(id.to_owned());
                }
            }
            before = arr
                .last()
                .and_then(|m| m["id"].as_str())
                .map(str::to_owned);
            if arr.len() < batch_limit || before.is_none() {
                break;
            }
        }

        if dry_run {
            return Ok(json!({
                "dry_run": true,
                "scanned": scanned,
                "matched": matched_ids.len(),
                "message_ids": matched_ids,
            }));
        }

        let mut deleted = Vec::new();
        let mut failed = Vec::new();
        for id in &matched_ids {
            match rest(
                &ctx,
                Method::DELETE,
                &format!("/channels/{channel_id}/messages/{id}"),
                None,
            )
            .await
            {
                Ok(_) => deleted.push(id.clone()),
                Err(err) => failed.push(json!({ "id": id, "error": err })),
            }
        }
        Ok(json!({
            "scanned": scanned,
            "matched": matched_ids.len(),
            "deleted": deleted.len(),
            "failed": failed,
        }))
    })
}

fn handle_add_reaction(ctx: ToolCtx, args: Value) -> BoxToolFuture {
    Box::pin(async move {
        let channel_id = req_id(&args, "channel_id")?;
        let message_id = req_id(&args, "message_id")?;
        let emoji = encode_emoji_path(&req_str(&args, "emoji")?);
        rest(
            &ctx,
            Method::PUT,
            &format!("/channels/{channel_id}/messages/{message_id}/reactions/{emoji}/@me"),
            None,
        )
        .await
    })
}

fn handle_remove_reaction(ctx: ToolCtx, args: Value) -> BoxToolFuture {
    Box::pin(async move {
        let channel_id = req_id(&args, "channel_id")?;
        let message_id = req_id(&args, "message_id")?;
        let emoji = encode_emoji_path(&req_str(&args, "emoji")?);
        let target = args
            .get("user_id")
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .unwrap_or("@me")
            .to_owned();
        rest(
            &ctx,
            Method::DELETE,
            &format!("/channels/{channel_id}/messages/{message_id}/reactions/{emoji}/{target}"),
            None,
        )
        .await
    })
}

fn handle_clear_reactions(ctx: ToolCtx, args: Value) -> BoxToolFuture {
    Box::pin(async move {
        let channel_id = req_id(&args, "channel_id")?;
        let message_id = req_id(&args, "message_id")?;
        let route = match args
            .get("emoji")
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|s| !s.is_empty())
        {
            Some(emoji) => format!(
                "/channels/{channel_id}/messages/{message_id}/reactions/{}",
                encode_emoji_path(emoji)
            ),
            None => format!("/channels/{channel_id}/messages/{message_id}/reactions"),
        };
        rest(&ctx, Method::DELETE, &route, None).await
    })
}

fn handle_list_roles(ctx: ToolCtx, args: Value) -> BoxToolFuture {
    Box::pin(async move {
        let guild_id = req_id(&args, "guild_id")?;
        rest(&ctx, Method::GET, &format!("/guilds/{guild_id}/roles"), None).await
    })
}

fn handle_get_role(ctx: ToolCtx, args: Value) -> BoxToolFuture {
    Box::pin(async move {
        let guild_id = req_id(&args, "guild_id")?;
        let role_id = req_id(&args, "role_id")?.to_string();
        let roles = rest(&ctx, Method::GET, &format!("/guilds/{guild_id}/roles"), None).await?;
        roles
            .as_array()
            .and_then(|arr| arr.iter().find(|r| r["id"].as_str() == Some(&role_id)))
            .cloned()
            .ok_or_else(|| format!("role {role_id} not found in guild {guild_id}"))
    })
}

fn handle_create_role(ctx: ToolCtx, args: Value) -> BoxToolFuture {
    Box::pin(async move {
        let guild_id = req_id(&args, "guild_id")?;
        let mut body = Map::new();
        if let Some(name) = args.get("name").and_then(Value::as_str) {
            body.insert("name".to_owned(), Value::String(name.to_owned()));
        }
        if let Some(perms) = args.get("permissions") {
            let bits = parse_bitfield(perms)?;
            body.insert("permissions".to_owned(), Value::String(bits.to_string()));
        }
        if let Some(color_val) = args.get("color")
            && let Some(c) = parse_color(color_val)?
        {
            body.insert("color".to_owned(), json!(c));
        }
        for key in ["hoist", "mentionable"] {
            if let Some(v) = args.get(key) {
                body.insert(key.to_owned(), v.clone());
            }
        }
        rest(
            &ctx,
            Method::POST,
            &format!("/guilds/{guild_id}/roles"),
            Some(&Value::Object(body)),
        )
        .await
    })
}

fn handle_delete_role(ctx: ToolCtx, args: Value) -> BoxToolFuture {
    Box::pin(async move {
        let guild_id = req_id(&args, "guild_id")?;
        let role_id = req_id(&args, "role_id")?;
        rest(
            &ctx,
            Method::DELETE,
            &format!("/guilds/{guild_id}/roles/{role_id}"),
            None,
        )
        .await
    })
}

fn handle_rename_role(ctx: ToolCtx, args: Value) -> BoxToolFuture {
    Box::pin(async move {
        let guild_id = req_id(&args, "guild_id")?;
        let role_id = req_id(&args, "role_id")?;
        let name = req_str(&args, "name")?;
        rest(
            &ctx,
            Method::PATCH,
            &format!("/guilds/{guild_id}/roles/{role_id}"),
            Some(&json!({ "name": name })),
        )
        .await
    })
}

fn handle_edit_role(ctx: ToolCtx, args: Value) -> BoxToolFuture {
    Box::pin(async move {
        let guild_id = req_id(&args, "guild_id")?;
        let role_id = req_id(&args, "role_id")?;
        let mut body = Map::new();
        if let Some(name) = args.get("name") {
            body.insert("name".to_owned(), name.clone());
        }
        if let Some(perms) = args.get("permissions") {
            let bits = parse_bitfield(perms)?;
            body.insert("permissions".to_owned(), Value::String(bits.to_string()));
        }
        if let Some(color_val) = args.get("color") {
            match parse_color(color_val)? {
                Some(c) => {
                    body.insert("color".to_owned(), json!(c));
                }
                None => {
                    body.insert("color".to_owned(), json!(0));
                }
            }
        }
        for key in ["hoist", "mentionable"] {
            if let Some(v) = args.get(key) {
                body.insert(key.to_owned(), v.clone());
            }
        }
        if body.is_empty() {
            return Err("no role fields provided to edit".to_owned());
        }
        rest(
            &ctx,
            Method::PATCH,
            &format!("/guilds/{guild_id}/roles/{role_id}"),
            Some(&Value::Object(body)),
        )
        .await
    })
}

fn handle_get_role_permissions(ctx: ToolCtx, args: Value) -> BoxToolFuture {
    Box::pin(async move {
        let guild_id = req_id(&args, "guild_id")?;
        let role_id = req_id(&args, "role_id")?.to_string();
        let roles = rest(&ctx, Method::GET, &format!("/guilds/{guild_id}/roles"), None).await?;
        let role = roles
            .as_array()
            .and_then(|arr| arr.iter().find(|r| r["id"].as_str() == Some(&role_id)))
            .ok_or_else(|| format!("role {role_id} not found in guild {guild_id}"))?;
        let perms = role["permissions"].as_str().unwrap_or("0");
        let bits = perms.parse::<u64>().unwrap_or(0);
        Ok(json!({
            "role_id": role_id,
            "name": role["name"],
            "permissions": perms,
            "permission_names": decode_permission_names(bits),
        }))
    })
}

fn handle_set_role_permissions(ctx: ToolCtx, args: Value) -> BoxToolFuture {
    Box::pin(async move {
        let guild_id = req_id(&args, "guild_id")?;
        let role_id = req_id(&args, "role_id")?;
        let bits = parse_bitfield(
            args.get("permissions")
                .ok_or_else(|| "missing required argument: permissions".to_owned())?,
        )?;
        rest(
            &ctx,
            Method::PATCH,
            &format!("/guilds/{guild_id}/roles/{role_id}"),
            Some(&json!({ "permissions": bits.to_string() })),
        )
        .await
    })
}

fn handle_assign_role(ctx: ToolCtx, args: Value) -> BoxToolFuture {
    Box::pin(async move {
        let guild_id = req_id(&args, "guild_id")?;
        let user_id = req_id(&args, "user_id")?;
        let role_id = req_id(&args, "role_id")?;
        rest(
            &ctx,
            Method::PUT,
            &format!("/guilds/{guild_id}/members/{user_id}/roles/{role_id}"),
            None,
        )
        .await
    })
}

fn handle_remove_role(ctx: ToolCtx, args: Value) -> BoxToolFuture {
    Box::pin(async move {
        let guild_id = req_id(&args, "guild_id")?;
        let user_id = req_id(&args, "user_id")?;
        let role_id = req_id(&args, "role_id")?;
        rest(
            &ctx,
            Method::DELETE,
            &format!("/guilds/{guild_id}/members/{user_id}/roles/{role_id}"),
            None,
        )
        .await
    })
}

fn handle_list_members(ctx: ToolCtx, args: Value) -> BoxToolFuture {
    Box::pin(async move {
        let guild_id = req_id(&args, "guild_id")?;
        let limit = args
            .get("limit")
            .and_then(Value::as_u64)
            .unwrap_or(50)
            .clamp(1, 1000);
        if let Some(search) = args
            .get("search")
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|s| !s.is_empty())
        {
            let q = crate::plugins::encode_query_component(search);
            let route = format!("/guilds/{guild_id}/members/search?query={q}&limit={limit}");
            return rest(&ctx, Method::GET, &route, None).await;
        }
        let mut q = vec![format!("limit={limit}")];
        if let Some(after) = opt_id(&args, "after")? {
            q.push(format!("after={after}"));
        }
        let route = format!("/guilds/{guild_id}/members?{}", q.join("&"));
        rest(&ctx, Method::GET, &route, None).await
    })
}

fn handle_get_member(ctx: ToolCtx, args: Value) -> BoxToolFuture {
    Box::pin(async move {
        let guild_id = req_id(&args, "guild_id")?;
        let user_id = req_id(&args, "user_id")?;
        rest(
            &ctx,
            Method::GET,
            &format!("/guilds/{guild_id}/members/{user_id}"),
            None,
        )
        .await
    })
}

fn handle_kick_member(ctx: ToolCtx, args: Value) -> BoxToolFuture {
    Box::pin(async move {
        let guild_id = req_id(&args, "guild_id")?;
        let user_id = req_id(&args, "user_id")?;
        let route = with_audit_reason(format!("/guilds/{guild_id}/members/{user_id}"), &args);
        rest(&ctx, Method::DELETE, &route, None).await
    })
}

fn handle_ban_member(ctx: ToolCtx, args: Value) -> BoxToolFuture {
    Box::pin(async move {
        let guild_id = req_id(&args, "guild_id")?;
        let user_id = req_id(&args, "user_id")?;
        let mut body = Map::new();
        if let Some(secs) = args.get("delete_message_seconds").and_then(Value::as_u64) {
            body.insert("delete_message_seconds".to_owned(), json!(secs.min(604_800)));
        }
        let route = with_audit_reason(format!("/guilds/{guild_id}/bans/{user_id}"), &args);
        rest(&ctx, Method::PUT, &route, Some(&Value::Object(body))).await
    })
}

fn handle_unban_member(ctx: ToolCtx, args: Value) -> BoxToolFuture {
    Box::pin(async move {
        let guild_id = req_id(&args, "guild_id")?;
        let user_id = req_id(&args, "user_id")?;
        let route = with_audit_reason(format!("/guilds/{guild_id}/bans/{user_id}"), &args);
        rest(&ctx, Method::DELETE, &route, None).await
    })
}

fn handle_set_member_nickname(ctx: ToolCtx, args: Value) -> BoxToolFuture {
    Box::pin(async move {
        let guild_id = req_id(&args, "guild_id")?;
        let user_id = req_id(&args, "user_id")?;
        let nick = match args.get("nickname") {
            Some(Value::String(s)) if !s.is_empty() => Value::String(s.clone()),
            _ => Value::Null,
        };
        let route = if user_id == ctx.account_id {
            format!("/guilds/{guild_id}/members/@me")
        } else {
            format!("/guilds/{guild_id}/members/{user_id}")
        };
        rest(&ctx, Method::PATCH, &route, Some(&json!({ "nick": nick }))).await
    })
}

fn handle_timeout_member(ctx: ToolCtx, args: Value) -> BoxToolFuture {
    Box::pin(async move {
        let guild_id = req_id(&args, "guild_id")?;
        let user_id = req_id(&args, "user_id")?;
        let until_val = if let Some(secs) = args.get("duration_seconds").and_then(Value::as_u64) {
            if secs == 0 {
                Value::Null
            } else {
                let ts = chrono::Utc::now() + chrono::Duration::seconds(secs.min(2_419_200) as i64);
                Value::String(ts.to_rfc3339())
            }
        } else if let Some(until) = args.get("until") {
            until.clone()
        } else {
            Value::Null
        };
        let route = with_audit_reason(format!("/guilds/{guild_id}/members/{user_id}"), &args);
        rest(
            &ctx,
            Method::PATCH,
            &route,
            Some(&json!({ "communication_disabled_until": until_val })),
        )
        .await
    })
}

fn handle_list_bans(ctx: ToolCtx, args: Value) -> BoxToolFuture {
    Box::pin(async move {
        let guild_id = req_id(&args, "guild_id")?;
        let mut q = Vec::new();
        if let Some(limit) = args.get("limit").and_then(Value::as_u64) {
            q.push(format!("limit={}", limit.clamp(1, 1000)));
        }
        if let Some(before) = opt_id(&args, "before")? {
            q.push(format!("before={before}"));
        }
        if let Some(after) = opt_id(&args, "after")? {
            q.push(format!("after={after}"));
        }
        let route = if q.is_empty() {
            format!("/guilds/{guild_id}/bans")
        } else {
            format!("/guilds/{guild_id}/bans?{}", q.join("&"))
        };
        rest(&ctx, Method::GET, &route, None).await
    })
}

fn handle_create_server(ctx: ToolCtx, args: Value) -> BoxToolFuture {
    Box::pin(async move {
        let name = req_str(&args, "name")?;
        let mut body = json!({ "name": name });
        if let Some(icon) = args.get("icon").and_then(Value::as_str)
            && !icon.trim().is_empty()
        {
            body["icon"] = Value::String(icon.trim().to_owned());
        }
        rest(&ctx, Method::POST, "/guilds", Some(&body)).await
    })
}

fn handle_delete_server(ctx: ToolCtx, args: Value) -> BoxToolFuture {
    Box::pin(async move {
        let guild_id = req_id(&args, "guild_id")?;
        rest(&ctx, Method::DELETE, &format!("/guilds/{guild_id}"), None).await
    })
}

fn handle_leave_server(ctx: ToolCtx, args: Value) -> BoxToolFuture {
    Box::pin(async move {
        let guild_id = req_id(&args, "guild_id")?;
        rest(
            &ctx,
            Method::DELETE,
            &format!("/users/@me/guilds/{guild_id}"),
            None,
        )
        .await
    })
}

fn handle_join_server(ctx: ToolCtx, args: Value) -> BoxToolFuture {
    Box::pin(async move {
        let code = normalize_invite_code(&req_str(&args, "code")?)?;
        rest(
            &ctx,
            Method::POST,
            &format!("/invites/{code}"),
            Some(&json!({})),
        )
        .await
    })
}

fn handle_get_invite(ctx: ToolCtx, args: Value) -> BoxToolFuture {
    Box::pin(async move {
        let code = normalize_invite_code(&req_str(&args, "code")?)?;
        rest(
            &ctx,
            Method::GET,
            &format!("/invites/{code}?with_counts=true&with_expiration=true"),
            None,
        )
        .await
    })
}

fn handle_list_invites(ctx: ToolCtx, args: Value) -> BoxToolFuture {
    Box::pin(async move {
        let route = if let Some(gid) = opt_id(&args, "guild_id")? {
            format!("/guilds/{gid}/invites")
        } else if let Some(cid) = opt_id(&args, "channel_id")? {
            format!("/channels/{cid}/invites")
        } else {
            return Err("provide guild_id or channel_id".to_owned());
        };
        rest(&ctx, Method::GET, &route, None).await
    })
}

fn handle_create_invite(ctx: ToolCtx, args: Value) -> BoxToolFuture {
    Box::pin(async move {
        let channel_id = req_id(&args, "channel_id")?;
        let mut body = Map::new();
        for key in ["max_age", "max_uses", "temporary", "unique"] {
            if let Some(v) = args.get(key) {
                body.insert(key.to_owned(), v.clone());
            }
        }
        rest(
            &ctx,
            Method::POST,
            &format!("/channels/{channel_id}/invites"),
            Some(&Value::Object(body)),
        )
        .await
    })
}

fn handle_delete_invite(ctx: ToolCtx, args: Value) -> BoxToolFuture {
    Box::pin(async move {
        let code = normalize_invite_code(&req_str(&args, "code")?)?;
        rest(&ctx, Method::DELETE, &format!("/invites/{code}"), None).await
    })
}

fn handle_get_audit_log(ctx: ToolCtx, args: Value) -> BoxToolFuture {
    Box::pin(async move {
        let guild_id = req_id(&args, "guild_id")?;
        let mut q = Vec::new();
        if let Some(uid) = opt_id(&args, "user_id")? {
            q.push(format!("user_id={uid}"));
        }
        if let Some(action) = args.get("action_type").and_then(Value::as_u64) {
            q.push(format!("action_type={action}"));
        }
        if let Some(limit) = args.get("limit").and_then(Value::as_u64) {
            q.push(format!("limit={}", limit.clamp(1, 100)));
        }
        if let Some(before) = opt_id(&args, "before")? {
            q.push(format!("before={before}"));
        }
        let route = if q.is_empty() {
            format!("/guilds/{guild_id}/audit-logs")
        } else {
            format!("/guilds/{guild_id}/audit-logs?{}", q.join("&"))
        };
        rest(&ctx, Method::GET, &route, None).await
    })
}

fn relationship_type_filter(val: &Value) -> Result<Option<u64>, String> {
    match val {
        Value::Null => Ok(None),
        Value::Number(n) => n
            .as_u64()
            .filter(|t| (1..=4).contains(t))
            .map(Some)
            .ok_or_else(|| "type must be 1 (friend), 2 (blocked), 3 (incoming), or 4 (outgoing)".to_owned()),
        Value::String(s) => match s.trim().to_ascii_lowercase().as_str() {
            "" => Ok(None),
            "1" | "friend" | "friends" => Ok(Some(1)),
            "2" | "blocked" => Ok(Some(2)),
            "3" | "incoming" | "pending_incoming" => Ok(Some(3)),
            "4" | "outgoing" | "pending_outgoing" => Ok(Some(4)),
            other => Err(format!(
                "invalid relationship type \"{other}\": expected friend, blocked, incoming, or outgoing"
            )),
        },
        _ => Err("invalid relationship type filter".to_owned()),
    }
}

fn handle_list_relationships(ctx: ToolCtx, args: Value) -> BoxToolFuture {
    Box::pin(async move {
        let filter = match args.get("type") {
            Some(v) => relationship_type_filter(v)?,
            None => None,
        };
        let list = rest(&ctx, Method::GET, "/users/@me/relationships", None).await?;
        if let Some(want) = filter
            && let Some(arr) = list.as_array()
        {
            let filtered: Vec<Value> = arr
                .iter()
                .filter(|r| r["type"].as_u64() == Some(want))
                .cloned()
                .collect();
            return Ok(Value::Array(filtered));
        }
        Ok(list)
    })
}

fn handle_send_friend_request(ctx: ToolCtx, args: Value) -> BoxToolFuture {
    Box::pin(async move {
        if let Some(user_id) = opt_id(&args, "user_id")? {
            return rest(
                &ctx,
                Method::PUT,
                &format!("/users/@me/relationships/{user_id}"),
                Some(&json!({})),
            )
            .await;
        }
        let username = req_str(&args, "username")?;
        rest(
            &ctx,
            Method::POST,
            "/users/@me/relationships",
            Some(&json!({ "username": username })),
        )
        .await
    })
}

fn handle_accept_friend_request(ctx: ToolCtx, args: Value) -> BoxToolFuture {
    Box::pin(async move {
        let user_id = req_id(&args, "user_id")?;
        rest(
            &ctx,
            Method::PUT,
            &format!("/users/@me/relationships/{user_id}"),
            Some(&json!({})),
        )
        .await
    })
}

fn handle_remove_relationship(ctx: ToolCtx, args: Value) -> BoxToolFuture {
    Box::pin(async move {
        let user_id = req_id(&args, "user_id")?;
        rest(
            &ctx,
            Method::DELETE,
            &format!("/users/@me/relationships/{user_id}"),
            None,
        )
        .await
    })
}

fn handle_block_user(ctx: ToolCtx, args: Value) -> BoxToolFuture {
    Box::pin(async move {
        let user_id = req_id(&args, "user_id")?;
        rest(
            &ctx,
            Method::PUT,
            &format!("/users/@me/relationships/{user_id}"),
            Some(&json!({ "type": 2 })),
        )
        .await
    })
}

fn handle_unblock_user(ctx: ToolCtx, args: Value) -> BoxToolFuture {
    Box::pin(async move {
        let user_id = req_id(&args, "user_id")?;
        rest(
            &ctx,
            Method::DELETE,
            &format!("/users/@me/relationships/{user_id}"),
            None,
        )
        .await
    })
}

fn handle_get_user(ctx: ToolCtx, args: Value) -> BoxToolFuture {
    Box::pin(async move {
        let user_id = req_id(&args, "user_id")?;
        rest(&ctx, Method::GET, &format!("/users/{user_id}"), None).await
    })
}

fn handle_get_channel_permissions(ctx: ToolCtx, args: Value) -> BoxToolFuture {
    Box::pin(async move {
        let channel_id = req_id(&args, "channel_id")?;
        let ch = rest(&ctx, Method::GET, &format!("/channels/{channel_id}"), None).await?;
        let overwrites: Vec<Value> = ch["permission_overwrites"]
            .as_array()
            .into_iter()
            .flatten()
            .map(|o| {
                let allow_str = o["allow"].as_str().unwrap_or("0");
                let deny_str = o["deny"].as_str().unwrap_or("0");
                let allow_bits = allow_str.parse::<u64>().unwrap_or(0);
                let deny_bits = deny_str.parse::<u64>().unwrap_or(0);
                json!({
                    "id": o["id"],
                    "type": o["type"],
                    "allow": allow_str,
                    "deny": deny_str,
                    "allow_names": decode_permission_names(allow_bits),
                    "deny_names": decode_permission_names(deny_bits),
                })
            })
            .collect();
        Ok(json!({
            "channel_id": channel_id.to_string(),
            "permission_overwrites": overwrites,
        }))
    })
}

fn handle_replace_channel_permission(ctx: ToolCtx, args: Value) -> BoxToolFuture {
    Box::pin(async move {
        let channel_id = req_id(&args, "channel_id")?;
        let overwrite_id = req_id(&args, "overwrite_id")?;
        let kind = args
            .get("type")
            .and_then(Value::as_u64)
            .filter(|t| *t == 0 || *t == 1)
            .ok_or_else(|| "type must be 0 (role) or 1 (member)".to_owned())?;
        let allow = combine_perm_args(&args, "allow", "allow_names")?;
        let deny = combine_perm_args(&args, "deny", "deny_names")?;
        rest(
            &ctx,
            Method::PUT,
            &format!("/channels/{channel_id}/permissions/{overwrite_id}"),
            Some(&json!({
                "type": kind,
                "allow": allow.to_string(),
                "deny": deny.to_string(),
            })),
        )
        .await?;
        Ok(json!({
            "channel_id": channel_id.to_string(),
            "overwrite_id": overwrite_id.to_string(),
            "type": kind,
            "allow": allow.to_string(),
            "deny": deny.to_string(),
            "allow_names": decode_permission_names(allow),
            "deny_names": decode_permission_names(deny),
        }))
    })
}

fn handle_add_channel_permission(ctx: ToolCtx, args: Value) -> BoxToolFuture {
    Box::pin(async move {
        let channel_id = req_id(&args, "channel_id")?;
        let overwrite_id = req_id(&args, "overwrite_id")?;
        let overwrite_str = overwrite_id.to_string();
        let kind = args
            .get("type")
            .and_then(Value::as_u64)
            .filter(|t| *t == 0 || *t == 1)
            .ok_or_else(|| "type must be 0 (role) or 1 (member)".to_owned())?;
        let add_allow = combine_perm_args(&args, "allow", "allow_names")?;
        let add_deny = combine_perm_args(&args, "deny", "deny_names")?;
        let clear = combine_perm_args(&args, "clear", "clear_names")?;

        let ch = rest(&ctx, Method::GET, &format!("/channels/{channel_id}"), None).await?;
        let (cur_allow, cur_deny) = ch["permission_overwrites"]
            .as_array()
            .and_then(|arr| arr.iter().find(|o| o["id"].as_str() == Some(&overwrite_str)))
            .map(|o| {
                let a = o["allow"].as_str().and_then(|s| s.parse::<u64>().ok()).unwrap_or(0);
                let d = o["deny"].as_str().and_then(|s| s.parse::<u64>().ok()).unwrap_or(0);
                (a, d)
            })
            .unwrap_or((0, 0));

        let (next_allow, next_deny) =
            merge_overwrite_bits(cur_allow, cur_deny, add_allow, add_deny, clear);

        rest(
            &ctx,
            Method::PUT,
            &format!("/channels/{channel_id}/permissions/{overwrite_id}"),
            Some(&json!({
                "type": kind,
                "allow": next_allow.to_string(),
                "deny": next_deny.to_string(),
            })),
        )
        .await?;
        Ok(json!({
            "channel_id": channel_id.to_string(),
            "overwrite_id": overwrite_id.to_string(),
            "type": kind,
            "allow": next_allow.to_string(),
            "deny": next_deny.to_string(),
            "allow_names": decode_permission_names(next_allow),
            "deny_names": decode_permission_names(next_deny),
        }))
    })
}

fn handle_remove_channel_permission(ctx: ToolCtx, args: Value) -> BoxToolFuture {
    Box::pin(async move {
        let channel_id = req_id(&args, "channel_id")?;
        let overwrite_id = req_id(&args, "overwrite_id")?;
        rest(
            &ctx,
            Method::DELETE,
            &format!("/channels/{channel_id}/permissions/{overwrite_id}"),
            None,
        )
        .await
    })
}

fn handle_list_threads(ctx: ToolCtx, args: Value) -> BoxToolFuture {
    Box::pin(async move {
        let guild_id = req_id(&args, "guild_id")?;
        rest(
            &ctx,
            Method::GET,
            &format!("/guilds/{guild_id}/threads/active"),
            None,
        )
        .await
    })
}

fn handle_archive_thread(ctx: ToolCtx, args: Value) -> BoxToolFuture {
    Box::pin(async move {
        let thread_id = req_id(&args, "thread_id")?;
        let mut body = json!({
            "archived": args.get("archived").and_then(Value::as_bool).unwrap_or(true)
        });
        if let Some(locked) = args.get("locked").and_then(Value::as_bool) {
            body["locked"] = Value::Bool(locked);
        }
        rest(
            &ctx,
            Method::PATCH,
            &format!("/channels/{thread_id}"),
            Some(&body),
        )
        .await
    })
}

fn handle_join_thread(ctx: ToolCtx, args: Value) -> BoxToolFuture {
    Box::pin(async move {
        let thread_id = req_id(&args, "thread_id")?;
        rest(
            &ctx,
            Method::PUT,
            &format!("/channels/{thread_id}/thread-members/@me"),
            None,
        )
        .await
    })
}

fn handle_leave_thread(ctx: ToolCtx, args: Value) -> BoxToolFuture {
    Box::pin(async move {
        let thread_id = req_id(&args, "thread_id")?;
        rest(
            &ctx,
            Method::DELETE,
            &format!("/channels/{thread_id}/thread-members/@me"),
            None,
        )
        .await
    })
}

fn handle_list_webhooks(ctx: ToolCtx, args: Value) -> BoxToolFuture {
    Box::pin(async move {
        let route = if let Some(gid) = opt_id(&args, "guild_id")? {
            format!("/guilds/{gid}/webhooks")
        } else if let Some(cid) = opt_id(&args, "channel_id")? {
            format!("/channels/{cid}/webhooks")
        } else {
            return Err("provide guild_id or channel_id".to_owned());
        };
        rest(&ctx, Method::GET, &route, None).await
    })
}

fn handle_create_webhook(ctx: ToolCtx, args: Value) -> BoxToolFuture {
    Box::pin(async move {
        let channel_id = req_id(&args, "channel_id")?;
        let name = req_str(&args, "name")?;
        rest(
            &ctx,
            Method::POST,
            &format!("/channels/{channel_id}/webhooks"),
            Some(&json!({ "name": name })),
        )
        .await
    })
}

fn handle_delete_webhook(ctx: ToolCtx, args: Value) -> BoxToolFuture {
    Box::pin(async move {
        let webhook_id = req_id(&args, "webhook_id")?;
        rest(
            &ctx,
            Method::DELETE,
            &format!("/webhooks/{webhook_id}"),
            None,
        )
        .await
    })
}

fn handle_execute_webhook(ctx: ToolCtx, args: Value) -> BoxToolFuture {
    Box::pin(async move {
        let webhook_id = req_id(&args, "webhook_id")?;
        let token = req_str(&args, "token")?;
        let mut body = Map::new();
        for key in ["content", "username", "avatar_url"] {
            if let Some(v) = args.get(key) {
                body.insert(key.to_owned(), v.clone());
            }
        }
        if let Some(embeds) = args.get("embeds") {
            body.insert("embeds".to_owned(), embeds.clone());
        }
        if !body.contains_key("content") && !body.contains_key("embeds") {
            return Err("provide content and/or embeds".to_owned());
        }
        rest(
            &ctx,
            Method::POST,
            &format!("/webhooks/{webhook_id}/{token}"),
            Some(&Value::Object(body)),
        )
        .await
    })
}

fn handle_list_emojis(ctx: ToolCtx, args: Value) -> BoxToolFuture {
    Box::pin(async move {
        let guild_id = req_id(&args, "guild_id")?;
        rest(&ctx, Method::GET, &format!("/guilds/{guild_id}/emojis"), None).await
    })
}

fn handle_list_stickers(ctx: ToolCtx, args: Value) -> BoxToolFuture {
    Box::pin(async move {
        let guild_id = req_id(&args, "guild_id")?;
        rest(&ctx, Method::GET, &format!("/guilds/{guild_id}/stickers"), None).await
    })
}

fn handle_rename_emoji(ctx: ToolCtx, args: Value) -> BoxToolFuture {
    Box::pin(async move {
        let guild_id = req_id(&args, "guild_id")?;
        let emoji_id = req_id(&args, "emoji_id")?;
        let name = req_str(&args, "name")?;
        rest(
            &ctx,
            Method::PATCH,
            &format!("/guilds/{guild_id}/emojis/{emoji_id}"),
            Some(&json!({ "name": name })),
        )
        .await
    })
}

fn handle_delete_emoji(ctx: ToolCtx, args: Value) -> BoxToolFuture {
    Box::pin(async move {
        let guild_id = req_id(&args, "guild_id")?;
        let emoji_id = req_id(&args, "emoji_id")?;
        rest(
            &ctx,
            Method::DELETE,
            &format!("/guilds/{guild_id}/emojis/{emoji_id}"),
            None,
        )
        .await
    })
}

fn handle_list_scheduled_events(ctx: ToolCtx, args: Value) -> BoxToolFuture {
    Box::pin(async move {
        let guild_id = req_id(&args, "guild_id")?;
        rest(
            &ctx,
            Method::GET,
            &format!("/guilds/{guild_id}/scheduled-events?with_user_count=true"),
            None,
        )
        .await
    })
}

fn handle_create_scheduled_event(ctx: ToolCtx, args: Value) -> BoxToolFuture {
    Box::pin(async move {
        let guild_id = req_id(&args, "guild_id")?;
        let name = req_str(&args, "name")?;
        let start = req_str(&args, "scheduled_start_time")?;
        let entity_type = args
            .get("entity_type")
            .and_then(Value::as_u64)
            .filter(|t| (1..=3).contains(t))
            .ok_or_else(|| "entity_type must be 1 (stage), 2 (voice), or 3 (external)".to_owned())?;
        let mut body = Map::new();
        body.insert("name".to_owned(), Value::String(name));
        body.insert("scheduled_start_time".to_owned(), Value::String(start));
        body.insert("entity_type".to_owned(), json!(entity_type));
        body.insert(
            "privacy_level".to_owned(),
            json!(args.get("privacy_level").and_then(Value::as_u64).unwrap_or(2)),
        );
        for key in ["scheduled_end_time", "channel_id", "description"] {
            if let Some(v) = args.get(key)
                && !v.is_null()
            {
                body.insert(key.to_owned(), v.clone());
            }
        }
        if let Some(location) = args.get("location").and_then(Value::as_str) {
            body.insert(
                "entity_metadata".to_owned(),
                json!({ "location": location }),
            );
        }
        rest(
            &ctx,
            Method::POST,
            &format!("/guilds/{guild_id}/scheduled-events"),
            Some(&Value::Object(body)),
        )
        .await
    })
}

fn handle_delete_scheduled_event(ctx: ToolCtx, args: Value) -> BoxToolFuture {
    Box::pin(async move {
        let guild_id = req_id(&args, "guild_id")?;
        let event_id = req_id(&args, "event_id")?;
        rest(
            &ctx,
            Method::DELETE,
            &format!("/guilds/{guild_id}/scheduled-events/{event_id}"),
            None,
        )
        .await
    })
}

fn handle_end_poll(ctx: ToolCtx, args: Value) -> BoxToolFuture {
    Box::pin(async move {
        let channel_id = req_id(&args, "channel_id")?;
        let message_id = req_id(&args, "message_id")?;
        rest(
            &ctx,
            Method::POST,
            &format!("/channels/{channel_id}/polls/{message_id}/expire"),
            None,
        )
        .await
    })
}

fn handle_move_member_voice(ctx: ToolCtx, args: Value) -> BoxToolFuture {
    Box::pin(async move {
        let guild_id = req_id(&args, "guild_id")?;
        let user_id = req_id(&args, "user_id")?;
        let channel_id = match args.get("channel_id") {
            Some(Value::String(s)) if !s.trim().is_empty() => Value::String(s.trim().to_owned()),
            _ => Value::Null,
        };
        rest(
            &ctx,
            Method::PATCH,
            &format!("/guilds/{guild_id}/members/{user_id}"),
            Some(&json!({ "channel_id": channel_id })),
        )
        .await
    })
}

fn handle_mute_member_voice(ctx: ToolCtx, args: Value) -> BoxToolFuture {
    Box::pin(async move {
        let guild_id = req_id(&args, "guild_id")?;
        let user_id = req_id(&args, "user_id")?;
        let mute = args
            .get("mute")
            .and_then(Value::as_bool)
            .ok_or_else(|| "missing required boolean argument: mute".to_owned())?;
        rest(
            &ctx,
            Method::PATCH,
            &format!("/guilds/{guild_id}/members/{user_id}"),
            Some(&json!({ "mute": mute })),
        )
        .await
    })
}

fn handle_deafen_member_voice(ctx: ToolCtx, args: Value) -> BoxToolFuture {
    Box::pin(async move {
        let guild_id = req_id(&args, "guild_id")?;
        let user_id = req_id(&args, "user_id")?;
        let deaf = args
            .get("deaf")
            .and_then(Value::as_bool)
            .ok_or_else(|| "missing required boolean argument: deaf".to_owned())?;
        rest(
            &ctx,
            Method::PATCH,
            &format!("/guilds/{guild_id}/members/{user_id}"),
            Some(&json!({ "deaf": deaf })),
        )
        .await
    })
}

fn handle_set_user_note(ctx: ToolCtx, args: Value) -> BoxToolFuture {
    Box::pin(async move {
        let user_id = req_id(&args, "user_id")?;
        let note = args.get("note").and_then(Value::as_str).unwrap_or("");
        rest(
            &ctx,
            Method::PUT,
            &format!("/users/@me/notes/{user_id}"),
            Some(&json!({ "note": note })),
        )
        .await
    })
}

fn handle_mark_read(ctx: ToolCtx, args: Value) -> BoxToolFuture {
    Box::pin(async move {
        let channel_id = req_id(&args, "channel_id")?;
        let message_id = req_id(&args, "message_id")?;
        rest(
            &ctx,
            Method::POST,
            &format!("/channels/{channel_id}/messages/{message_id}/ack"),
            Some(&json!({ "token": null })),
        )
        .await
    })
}

fn handle_edit_server(ctx: ToolCtx, args: Value) -> BoxToolFuture {
    Box::pin(async move {
        let guild_id = req_id(&args, "guild_id")?;
        let mut body = Map::new();
        for key in [
            "name",
            "description",
            "verification_level",
            "afk_channel_id",
            "afk_timeout",
        ] {
            if let Some(v) = args.get(key) {
                body.insert(key.to_owned(), v.clone());
            }
        }
        if body.is_empty() {
            return Err("no server fields provided to edit".to_owned());
        }
        rest(
            &ctx,
            Method::PATCH,
            &format!("/guilds/{guild_id}"),
            Some(&Value::Object(body)),
        )
        .await
    })
}

fn handle_list_integrations(ctx: ToolCtx, args: Value) -> BoxToolFuture {
    Box::pin(async move {
        let guild_id = req_id(&args, "guild_id")?;
        rest(
            &ctx,
            Method::GET,
            &format!("/guilds/{guild_id}/integrations"),
            None,
        )
        .await
    })
}

fn handle_list_automod_rules(ctx: ToolCtx, args: Value) -> BoxToolFuture {
    Box::pin(async move {
        let guild_id = req_id(&args, "guild_id")?;
        rest(
            &ctx,
            Method::GET,
            &format!("/guilds/{guild_id}/auto-moderation/rules"),
            None,
        )
        .await
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_folders() -> GuildFolders {
        let mut folders = GuildFolders::default();
        folders.rebuild(&[], &[10, 20, 30, 40], &[10, 20, 30, 40], &[]);
        folders
    }

    #[test]
    fn guild_folder_group_move_and_ungroup_work() {
        let mut folders = sample_folders();

        // Group 10 and 20 into a named folder.
        let fid = apply_group_guilds(&mut folders, &[10, 20], None, Some("Work"), Some(0x3366FF))
            .unwrap();
        assert_eq!(folders.folder(fid).unwrap().name.as_deref(), Some("Work"));
        assert_eq!(folders.folder(fid).unwrap().color, Some(0x3366FF));
        assert_eq!(folders.folder(fid).unwrap().guilds, vec![10, 20]);

        // Move 30 into the same folder.
        apply_move_guild(&mut folders, 30, None, None, Some(fid)).unwrap();
        assert_eq!(folders.folder(fid).unwrap().guilds, vec![10, 20, 30]);

        // Move 40 to first in rail.
        apply_move_guild(&mut folders, 40, Some("first"), None, None).unwrap();
        assert_eq!(folders.roots()[0].id(), 40);

        // Ungroup a single guild (20).
        apply_ungroup_guild(&mut folders, Some(20), None).unwrap();
        assert_eq!(folders.folder(fid).unwrap().guilds, vec![10, 30]);
        assert!(folders.folder_of(20).is_none());

        // Dissolve the remaining folder.
        apply_ungroup_guild(&mut folders, None, Some(fid)).unwrap();
        assert!(folders.folder(fid).is_none());
        assert_eq!(folders.roots().len(), 4);
    }

    #[test]
    fn purge_filters_match_expected_messages() {
        let bot_link = json!({
            "author": { "id": "10", "bot": true },
            "content": "check https://example.com",
            "embeds": [{ "title": "hi" }],
            "attachments": []
        });
        let user_att = json!({
            "author": { "id": "20", "bot": false },
            "content": "here is a file",
            "embeds": [],
            "attachments": [{ "id": "99" }]
        });

        assert!(message_matches_purge_filters(
            &bot_link,
            Some(true),
            Some("10"),
            Some(true),
            Some(true),
            Some(false)
        ));
        assert!(!message_matches_purge_filters(
            &bot_link,
            Some(false),
            None,
            None,
            None,
            None
        ));
        assert!(message_matches_purge_filters(
            &user_att,
            Some(false),
            Some("20"),
            Some(false),
            Some(false),
            Some(true)
        ));
    }

    #[test]
    fn color_and_embed_helpers_parse_hex_and_int() {
        assert_eq!(parse_color(&json!("#FF00AA")).unwrap(), Some(0xFF00AA));
        assert_eq!(parse_color(&json!(255)).unwrap(), Some(255));
        assert!(parse_color(&json!("not-a-color")).is_err());

        let embed = build_embed(&json!({
            "title": "Hello",
            "description": "World",
            "color": "#112233",
            "author": { "name": "Alice" },
            "footer": { "text": "Footer" },
            "image": "https://example.com/a.png",
            "fields": [{ "name": "K", "value": "V", "inline": true }]
        }))
        .unwrap();
        assert_eq!(embed["color"], 0x112233);
        assert_eq!(embed["image"]["url"], "https://example.com/a.png");
        assert_eq!(embed["author"]["name"], "Alice");
    }

    #[test]
    fn tool_registry_has_unique_names_and_valid_schemas() {
        let mut seen = BTreeSet::new();
        for spec in TOOLS {
            assert!(
                seen.insert(spec.name),
                "duplicate tool name: {}",
                spec.name
            );
            let schema = (spec.input_schema)();
            assert_eq!(schema["type"], "object");
        }
    }

    #[test]
    fn read_only_tool_preset_excludes_all_mutating_tools() {
        let read_only: Vec<&str> = TOOLS
            .iter()
            .filter(|spec| spec.read_only)
            .map(|spec| spec.name)
            .collect();
        assert_eq!(read_only.len(), 29);
        for name in &read_only {
            assert!(
                name.starts_with("list_")
                    || name.starts_with("get_")
                    || *name == "read_messages"
                    || *name == "search_messages",
                "unexpected read-only tool: {name}"
            );
        }
    }

    #[test]
    fn non_destructive_preset_excludes_deletes_leaves_and_punitive_actions() {
        for name in [
            "delete_server",
            "leave_server",
            "delete_channel",
            "delete_message",
            "purge_messages",
            "kick_member",
            "ban_member",
            "remove_relationship",
            "block_user",
        ] {
            assert!(is_destructive(name), "expected destructive: {name}");
        }
        for spec in TOOLS.iter().filter(|s| s.read_only) {
            assert!(!is_destructive(spec.name), "read-only tool marked destructive: {}", spec.name);
        }
        for name in ["send_message", "create_channel", "edit_message", "move_guild", "group_guilds"] {
            assert!(!is_destructive(name), "unexpectedly destructive: {name}");
        }
    }

    #[test]
    fn invite_code_normalization_handles_urls_and_query_params() {
        assert_eq!(normalize_invite_code("abc123").unwrap(), "abc123");
        assert_eq!(
            normalize_invite_code("https://discord.gg/abc123/?foo=bar").unwrap(),
            "abc123"
        );
        assert_eq!(
            normalize_invite_code("https://discord.com/invite/xyz").unwrap(),
            "xyz"
        );
        assert!(normalize_invite_code("   ").is_err());
    }

    #[test]
    fn named_permissions_parse_decode_and_merge_with_clear() {
        let bits = parse_bitfield(&json!(["VIEW_CHANNEL", "SEND_MESSAGES"])).unwrap();
        assert_eq!(bits, (1 << 10) | (1 << 11));
        assert_eq!(
            parse_bitfield(&json!("VIEW_CHANNEL | SEND_MESSAGES")).unwrap(),
            bits
        );
        assert_eq!(parse_bitfield(&json!(bits.to_string())).unwrap(), bits);
        assert!(parse_bitfield(&json!("NOT_A_REAL_PERMISSION")).is_err());

        let decoded = decode_permission_names(bits);
        assert!(decoded.contains(&"VIEW_CHANNEL"));
        assert!(decoded.contains(&"SEND_MESSAGES"));

        let (allow, deny) = merge_overwrite_bits(
            dc_state::permissions::VIEW_CHANNEL | dc_state::permissions::EMBED_LINKS,
            dc_state::permissions::SEND_MESSAGES,
            dc_state::permissions::SEND_MESSAGES,
            dc_state::permissions::ATTACH_FILES,
            dc_state::permissions::EMBED_LINKS,
        );
        assert_eq!(
            allow,
            dc_state::permissions::VIEW_CHANNEL | dc_state::permissions::SEND_MESSAGES
        );
        assert_eq!(deny, dc_state::permissions::ATTACH_FILES);
    }

    #[test]
    fn audit_reason_appends_encoded_query_param() {
        let out = with_audit_reason(
            "/guilds/1/bans/2".to_owned(),
            &json!({ "reason": "spam & links" }),
        );
        assert_eq!(out, "/guilds/1/bans/2?__audit_reason=spam%20%26%20links");
        assert_eq!(
            with_audit_reason("/guilds/1/bans/2".to_owned(), &json!({})),
            "/guilds/1/bans/2"
        );
    }

    #[test]
    fn search_route_encodes_all_discord_filters_and_dates() {
        let route = build_search_route(&json!({
            "guild_id": "123",
            "channel_id": ["10", "20"],
            "content": "hello world",
            "author_id": ["1", "2"],
            "mentions": "3",
            "has": ["link", "-embed", "snapshot"],
            "author_type": "user",
            "pinned": true,
            "link_hostname": "github.com",
            "attachment_extension": "png",
            "attachment_filename": "shot",
            "include_nsfw": false,
            "during": "2026-05-10",
            "sort_by": "timestamp",
            "sort_order": "asc",
            "offset": 25
        }))
        .unwrap();
        assert!(route.starts_with("/guilds/123/messages/search?"), "{route}");
        for expected in [
            "content=hello%20world",
            "author_id=1",
            "author_id=2",
            "mentions=3",
            "has=link",
            "has=-embed",
            "has=snapshot",
            "author_type=user",
            "pinned=true",
            "link_hostname=github.com",
            "attachment_extension=png",
            "attachment_filename=shot",
            "include_nsfw=false",
            "min_id=",
            "max_id=",
            "sort_by=timestamp",
            "sort_order=asc",
            "offset=25",
            "channel_id=10",
            "channel_id=20",
        ] {
            assert!(route.contains(expected), "missing {expected} in {route}");
        }
        assert!(date_to_snowflake("2026-05-10", true).unwrap() > date_to_snowflake("2026-05-10", false).unwrap());
    }
}
