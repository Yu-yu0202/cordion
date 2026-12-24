/*
 * SPDX-License-Identifier: MPL-2.0
 *
 * Copyright (c) 2026 Yu-yu0202
 *
 * This Source Code Form is subject to the terms of the
 * Mozilla Public License, v. 2.0. If a copy of the MPL
 * was not distributed with this file, You can obtain one at
 * https://mozilla.org/MPL/2.0/.
 */

//! Wire-format tests for channel and thread request payloads.

use std::borrow::Cow;

use cordion_http::patch::Patch;
use cordion_http::payload::channel::modify::{
    CreateGuildChannelPayload, ModifyGroupDmChannelPayload, ModifyGuildChannelPayload,
    ModifyThreadChannelPayload,
};
use cordion_http::payload::channel::thread::{
    ForumAndMediaThreadMessageParams, StartThreadFromMessagePayload,
    StartThreadInForumOrMediaChannelPayload, StartThreadWithoutMessagePayload,
};
use cordion_http::payload::message::attachment::{AttachmentRequest, AttachmentRequestId};
use cordion_http::payload::message::mentions::{AllowedMentionType, AllowedMentions};
use cordion_model::channel::{
    ChannelFlags, ChannelId, ChannelType, DefaultReaction, ForumLayout, ForumTag, ForumTagId,
    Overwrite, OverwriteId, OverwriteType, SortOrderMode, VideoQualityMode,
};
use cordion_model::component::Component;
use cordion_model::emoji::EmojiId;
use cordion_model::message::{Embed, MessageFlags};
use cordion_model::permission::Permission;
use cordion_model::sticker::StickerId;
use serde_json::json;

const OVERWRITE: Overwrite = Overwrite {
    id: OverwriteId::new(41_771_983_423_143_937),
    kind: OverwriteType::ROLE,
    allow: Permission::VIEW_CHANNEL,
    deny: Permission::NONE,
};
const TAG_ID: ForumTagId = ForumTagId::new(41_771_983_423_143_938);

#[test]
fn create_guild_channel_serializes_nullable_fields() -> serde_json::Result<()> {
    let name = String::from("general");
    let minimal = CreateGuildChannelPayload {
        name: Cow::Borrowed(&name),
        kind: None,
        topic: None,
        bitrate: None,
        user_limit: None,
        rate_limit_per_user: None,
        position: None,
        permission_overwrites: None,
        parent_id: None,
        nsfw: None,
        rtc_region: None,
        video_quality_mode: None,
        default_auto_archive_duration: None,
        default_reaction_emoji: None,
        available_tags: None,
        default_sort_order: None,
        default_forum_layout: None,
        default_thread_rate_limit_per_user: None,
        flags: None,
    };

    assert_eq!(
        serde_json::to_value(minimal)?,
        json!({
            "name": "general",
            "type": null,
            "topic": null,
            "bitrate": null,
            "user_limit": null,
            "rate_limit_per_user": null,
            "position": null,
            "permission_overwrites": null,
            "parent_id": null,
            "nsfw": null,
            "rtc_region": null,
            "video_quality_mode": null,
            "default_auto_archive_duration": null,
            "default_reaction_emoji": null,
            "available_tags": null,
            "default_sort_order": null,
            "default_forum_layout": null,
            "default_thread_rate_limit_per_user": null,
            "flags": null,
        })
    );
    Ok(())
}

#[test]
fn create_guild_channel_serializes_borrowed_and_owned_fields() -> serde_json::Result<()> {
    let overwrites = [OVERWRITE];
    let tags = [ForumTag {
        id: TAG_ID,
        name: String::from("tag"),
        moderated: false,
        emoji_id: Some(EmojiId::new(41_771_983_423_143_939)),
        emoji_name: None,
    }];
    let reaction = DefaultReaction {
        emoji_id: None,
        emoji_name: Some(String::from("🔥")),
    };
    let payload = CreateGuildChannelPayload {
        name: Cow::Owned(String::from("new-channel")),
        kind: Some(ChannelType::GUILD_TEXT),
        topic: Some(Cow::Borrowed("channel topic")),
        bitrate: Some(64_000),
        user_limit: Some(10),
        rate_limit_per_user: Some(2),
        position: Some(6),
        permission_overwrites: Some(Cow::Borrowed(&overwrites)),
        parent_id: Some(ChannelId::new(399_942_396_007_890_945)),
        nsfw: Some(true),
        rtc_region: Some(Cow::Borrowed("us-west")),
        video_quality_mode: Some(VideoQualityMode::AUTO),
        default_auto_archive_duration: Some(1440),
        default_reaction_emoji: Some(Cow::Borrowed(&reaction)),
        available_tags: Some(Cow::Borrowed(&tags)),
        default_sort_order: Some(SortOrderMode::CREATION_DATE),
        default_forum_layout: Some(ForumLayout::LIST_VIEW),
        default_thread_rate_limit_per_user: Some(0),
        flags: Some(ChannelFlags::NONE),
    };

    assert_eq!(
        serde_json::to_value(payload)?,
        json!({
            "name": "new-channel",
            "type": 0,
            "topic": "channel topic",
            "bitrate": 64000,
            "user_limit": 10,
            "rate_limit_per_user": 2,
            "position": 6,
            "permission_overwrites": [
                {"id": "41771983423143937", "type": 0, "allow": "1024", "deny": "0"}
            ],
            "parent_id": "399942396007890945",
            "nsfw": true,
            "rtc_region": "us-west",
            "video_quality_mode": 1,
            "default_auto_archive_duration": 1440,
            "default_reaction_emoji": {"emoji_id": null, "emoji_name": "🔥"},
            "available_tags": [{
                "id": "41771983423143938", "name": "tag", "moderated": false,
                "emoji_id": "41771983423143939", "emoji_name": null
            }],
            "default_sort_order": 1,
            "default_forum_layout": 1,
            "default_thread_rate_limit_per_user": 0,
            "flags": 0,
        })
    );
    Ok(())
}

#[test]
fn modify_guild_channel_distinguishes_null_omission_and_empty_lists() -> serde_json::Result<()> {
    let overwrites = [OVERWRITE];
    let payload = ModifyGuildChannelPayload {
        name: Some(Cow::Borrowed("renamed")),
        kind: None,
        position: Patch::Null,
        topic: Patch::Set(Cow::Borrowed("new topic")),
        nsfw: Patch::Set(false),
        rate_limit_per_user: Patch::Null,
        bitrate: Patch::Set(64_000),
        user_limit: Patch::Null,
        permission_overwrites: Patch::Set(Cow::Borrowed(&overwrites)),
        parent_id: Patch::Null,
        rtc_region: Patch::Null,
        video_quality_mode: Patch::Null,
        default_auto_archive_duration: Patch::Null,
        flags: Some(ChannelFlags::PINNED),
        available_tags: Some(Cow::Borrowed(&[])),
        default_reaction_emoji: Patch::Null,
        default_thread_rate_limit_per_user: None,
        default_sort_order: Patch::Null,
        default_forum_layout: Some(ForumLayout::LIST_VIEW),
    };

    assert_eq!(
        serde_json::to_value(payload)?,
        json!({
            "name": "renamed",
            "topic": "new topic",
            "nsfw": false,
            "bitrate": 64000,
            "position": null,
            "rate_limit_per_user": null,
            "user_limit": null,
            "permission_overwrites": [
                {"id": "41771983423143937", "type": 0, "allow": "1024", "deny": "0"}
            ],
            "parent_id": null,
            "rtc_region": null,
            "video_quality_mode": null,
            "default_auto_archive_duration": null,
            "default_reaction_emoji": null,
            "default_sort_order": null,
            "flags": 2,
            "available_tags": [],
            "default_forum_layout": 1,
        })
    );

    let minimal = ModifyGuildChannelPayload {
        name: None,
        kind: None,
        position: Patch::Unchanged,
        topic: Patch::Unchanged,
        nsfw: Patch::Unchanged,
        rate_limit_per_user: Patch::Unchanged,
        bitrate: Patch::Unchanged,
        user_limit: Patch::Unchanged,
        permission_overwrites: Patch::Unchanged,
        parent_id: Patch::Unchanged,
        rtc_region: Patch::Unchanged,
        video_quality_mode: Patch::Unchanged,
        default_auto_archive_duration: Patch::Unchanged,
        flags: None,
        available_tags: None,
        default_reaction_emoji: Patch::Unchanged,
        default_thread_rate_limit_per_user: None,
        default_sort_order: Patch::Unchanged,
        default_forum_layout: None,
    };
    assert_eq!(serde_json::to_value(minimal)?, json!({}));
    Ok(())
}

#[test]
fn modify_group_dm_omits_unset_fields() -> serde_json::Result<()> {
    let icon = String::from("data:image/png;base64,aGVsbG8=");
    let payload = ModifyGroupDmChannelPayload {
        name: Some("Renamed".into()),
        icon: Some(icon.as_str().into()),
    };
    assert_eq!(serde_json::to_value(payload)?, json!({"name": "Renamed", "icon": icon}));
    assert_eq!(serde_json::to_value(ModifyGroupDmChannelPayload::default())?, json!({}));
    Ok(())
}

#[test]
fn modify_thread_serializes_slowmode_clear_and_tags() -> serde_json::Result<()> {
    let tags = [TAG_ID];
    let payload = ModifyThreadChannelPayload {
        name: Some("thread".into()),
        archived: Some(false),
        auto_archive_duration: Some(1440),
        locked: Some(false),
        invitable: Some(true),
        rate_limit_per_user: Patch::Null,
        flags: Some(ChannelFlags::PINNED),
        applied_tags: Some(Cow::Borrowed(&tags)),
    };
    assert_eq!(
        serde_json::to_value(&payload)?,
        json!({
            "name": "thread",
            "archived": false,
            "auto_archive_duration": 1440,
            "locked": false,
            "invitable": true,
            "rate_limit_per_user": null,
            "flags": 2,
            "applied_tags": ["41771983423143938"],
        })
    );
    let minimal = ModifyThreadChannelPayload {
        archived: None,
        auto_archive_duration: None,
        locked: None,
        invitable: None,
        flags: None,
        applied_tags: None,
        rate_limit_per_user: Patch::Unchanged,
        ..payload
    };
    assert_eq!(serde_json::to_value(minimal)?, json!({"name": "thread"}));
    Ok(())
}

#[test]
fn start_thread_matches_wire_format_with_and_without_source_message() -> serde_json::Result<()> {
    let name = String::from("new thread");
    let from_message = StartThreadFromMessagePayload {
        name: name.as_str().into(),
        auto_archive_duration: Some(1440),
        rate_limit_per_user: None,
    };
    assert_eq!(
        serde_json::to_value(&from_message)?,
        json!({"name": "new thread", "auto_archive_duration": 1440, "rate_limit_per_user": null})
    );
    let minimal = StartThreadFromMessagePayload {
        auto_archive_duration: None,
        ..from_message
    };
    assert_eq!(
        serde_json::to_value(minimal)?,
        json!({"name": "new thread", "rate_limit_per_user": null})
    );

    let without_message = StartThreadWithoutMessagePayload {
        name: name.into(),
        auto_archive_duration: Some(60),
        kind: Some(ChannelType::PUBLIC_THREAD),
        invitable: Some(true),
        rate_limit_per_user: Some(0),
    };
    assert_eq!(
        serde_json::to_value(&without_message)?,
        json!({"name": "new thread", "auto_archive_duration": 60, "type": 11, "invitable": true, "rate_limit_per_user": 0})
    );
    let minimal = StartThreadWithoutMessagePayload {
        auto_archive_duration: None,
        kind: None,
        invitable: None,
        rate_limit_per_user: None,
        ..without_message
    };
    assert_eq!(
        serde_json::to_value(minimal)?,
        json!({"name": "new thread", "rate_limit_per_user": null})
    );
    Ok(())
}

#[test]
fn start_forum_thread_serializes_nested_message_and_omits_optional_fields() -> serde_json::Result<()>
{
    let minimal = StartThreadInForumOrMediaChannelPayload {
        name: "First post".into(),
        auto_archive_duration: None,
        rate_limit_per_user: None,
        message: ForumAndMediaThreadMessageParams::default(),
        applied_tags: None,
    };
    assert_eq!(
        serde_json::to_value(&minimal)?,
        json!({"name": "First post", "rate_limit_per_user": null, "message": {}})
    );

    let embed = json!({"title": "Hello, Embed!", "description": "This is an embedded message."});
    let mentions = json!({"parse": ["users", "roles", "everyone"]});
    let component = json!({
        "type": 1,
        "components": [{"type": 2, "style": 1, "custom_id": "click", "label": "Click"}]
    });
    let attachment = json!({"id": 0, "filename": "file.png", "is_spoiler": false});
    let embeds: [Embed; 1] = [serde_json::from_value(embed.clone())?];
    let mention_types = [
        AllowedMentionType::USERS,
        AllowedMentionType::ROLES,
        AllowedMentionType::EVERYONE,
    ];
    let allowed_mentions = AllowedMentions {
        parse: Some(Cow::Borrowed(&mention_types)),
        ..AllowedMentions::default()
    };
    let components: [Component; 1] = [serde_json::from_value(component.clone())?];
    let attachments = [AttachmentRequest {
        id: AttachmentRequestId::Index(0),
        filename: Some("file.png".into()),
        title: None,
        description: None,
        duration_secs: None,
        waveform: None,
        is_spoiler: Some(false),
    }];
    let tags = [TAG_ID];
    let stickers = [StickerId::new(41_771_983_423_143_940)];
    let content = String::from("Hello, forum!");
    let populated = StartThreadInForumOrMediaChannelPayload {
        auto_archive_duration: Some(1440),
        message: ForumAndMediaThreadMessageParams {
            content: Some(content.as_str().into()),
            embeds: Some(Cow::Borrowed(&embeds)),
            allowed_mentions: Some(Cow::Borrowed(&allowed_mentions)),
            components: Some(Cow::Borrowed(&components)),
            sticker_ids: Some(Cow::Borrowed(&stickers)),
            attachments: Some(Cow::Borrowed(&attachments)),
            flags: Some(MessageFlags::SUPPRESS_NOTIFICATIONS),
        },
        applied_tags: Some(Cow::Borrowed(&tags)),
        ..minimal
    };
    assert_eq!(
        serde_json::to_value(populated)?,
        json!({
            "name": "First post",
            "auto_archive_duration": 1440,
            "rate_limit_per_user": null,
            "message": {
                "content": "Hello, forum!",
                "embeds": [embed],
                "allowed_mentions": mentions,
                "components": [component],
                "sticker_ids": ["41771983423143940"],
                "attachments": [attachment],
                "flags": 4096,
            },
            "applied_tags": ["41771983423143938"],
        })
    );
    Ok(())
}
