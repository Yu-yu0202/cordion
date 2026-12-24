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

//! Wire-format tests for the channel model and its nested objects.

#![allow(clippy::unwrap_used)]

mod wire_common;
use cordion_model::channel::{
    ArchivedThreads, Channel, ChannelFlags, ChannelType, ForumLayout, ThreadMetadata,
};
use wire_common::*;

/// Tests the example thread channel from Discord's channel documentation.
#[test]
fn thread_metadata_matches_discord_example() {
    let metadata: ThreadMetadata = serde_json::from_str(
        r#"{
            "archived": false,
            "auto_archive_duration": 1440,
            "archive_timestamp": "2021-04-12T23:40:39.855793+00:00",
            "locked": false
        }"#,
    )
    .unwrap();

    assert!(!metadata.archived);
    assert_eq!(metadata.auto_archive_duration, 1440);
    assert_eq!(metadata.archive_timestamp, timestamp(1_618_270_839, 855_793_000));
    assert!(!metadata.locked);
    assert_eq!(metadata.invitable, None);
    assert_eq!(metadata.create_timestamp, None);

    let value = serde_json::to_value(metadata).unwrap();
    assert_eq!(
        value["archive_timestamp"],
        serde_json::json!("2021-04-12T23:40:39.855793+00:00")
    );
    assert!(value.get("invitable").is_none());
    assert!(value.get("create_timestamp").is_none());
}

/// Tests a forum channel with tags, overwrites, and required nullable fields.
#[test]
fn channel_decodes_forum_fields() {
    let channel: Channel = serde_json::from_str(
        r#"{
            "id": "1099032703076216842",
            "type": 15,
            "guild_id": "197038439483310086",
            "position": 4,
            "permission_overwrites": [{
                "id": "197038439483310086",
                "type": 0,
                "allow": "1024",
                "deny": "2048"
            }],
            "name": "forum",
            "topic": null,
            "nsfw": false,
            "last_message_id": null,
            "parent_id": "1099032703076216840",
            "rate_limit_per_user": 10,
            "flags": 131072,
            "available_tags": [{
                "id": "1099032703076216843",
                "name": "bug",
                "moderated": true,
                "emoji_id": null,
                "emoji_name": "🐛"
            }],
            "applied_tags": ["1099032703076216843"],
            "default_reaction_emoji": {
                "emoji_id": "989193655938064464",
                "emoji_name": null
            },
            "default_sort_order": 1,
            "default_forum_layout": 2
        }"#,
    )
    .unwrap();

    assert_eq!(channel.kind, ChannelType::GUILD_FORUM);
    assert!(channel.flags.unwrap().contains(ChannelFlags::CHANNEL_OBFUSCATED));
    assert_eq!(channel.last_message_id, None);
    assert_eq!(channel.name.as_deref(), Some("forum"));

    let overwrite = &channel.permission_overwrites.as_ref().unwrap()[0];
    assert_eq!(overwrite.allow.bits(), 1_024);
    assert_eq!(overwrite.deny.bits(), 2_048);

    let tags = channel.available_tags.as_ref().unwrap();
    assert_eq!(tags[0].name, "bug");
    assert!(tags[0].moderated);
    assert_eq!(tags[0].emoji_id, None);
    assert_eq!(tags[0].emoji_name.as_deref(), Some("🐛"));
    assert_eq!(channel.applied_tags.as_ref().unwrap()[0], tags[0].id);

    let reaction = channel.default_reaction_emoji.as_ref().unwrap();
    assert_eq!(reaction.emoji_id.unwrap().get(), 989_193_655_938_064_464);
    assert_eq!(reaction.emoji_name, None);
    assert_eq!(channel.default_forum_layout, Some(ForumLayout::GALLERY_VIEW));

    let value = serde_json::to_value(channel).unwrap();
    assert_eq!(value["type"], 15);
    assert_eq!(value["permission_overwrites"][0]["allow"], "1024");
    assert_eq!(value["default_reaction_emoji"]["emoji_id"], "989193655938064464");
    assert_eq!(value["default_reaction_emoji"]["emoji_name"], serde_json::Value::Null);
    assert!(value.get("topic").is_none());
}

/// Tests obfuscated gateway channels and unknown channel types.
#[test]
fn channel_supports_obfuscation_and_unknown_types() {
    let channel: Channel = serde_json::from_str(
        r#"{
            "id": "1099032703076216842",
            "type": 0,
            "position": 2,
            "parent_id": "1099032703076216840",
            "flags": 131072
        }"#,
    )
    .unwrap();

    assert_eq!(channel.kind, ChannelType::GUILD_TEXT);
    assert_eq!(channel.guild_id, None);
    assert_eq!(channel.name, None);
    assert_eq!(channel.permission_overwrites, None);
    assert!(channel.flags.unwrap().contains(ChannelFlags::CHANNEL_OBFUSCATED));

    let value = serde_json::to_value(channel).unwrap();
    assert_eq!(value["id"], "1099032703076216842");
    assert_eq!(value["type"], 0);
    assert_eq!(value["position"], 2);
    assert_eq!(value["parent_id"], "1099032703076216840");
    assert!(value.get("name").is_none());

    let unknown: Channel = serde_json::from_str(r#"{"id": "1", "type": 99}"#).unwrap();
    assert_eq!(serde_json::to_value(unknown).unwrap()["type"], 99);
}

/// Tests the archived thread list response.
#[test]
fn archived_threads_matches_documented_fields() {
    let archived: ArchivedThreads = serde_json::from_str(
        r#"{
            "threads": [
                {"id": "41771983429993001", "type": 11, "name": "old thread"}
            ],
            "members": [
                {"join_timestamp": "2023-09-01T14:48:02.222000+00:00", "flags": 0}
            ],
            "has_more": true
        }"#,
    )
    .unwrap();

    assert_eq!(archived.threads.len(), 1);
    assert_eq!(archived.members.len(), 1);
    assert!(archived.has_more);
    assert_eq!(serde_json::to_value(&archived).unwrap()["has_more"], true);
}
