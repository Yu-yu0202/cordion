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

use std::borrow::Cow;
use std::time::{Duration, UNIX_EPOCH};

use cordion_model::auto_moderation::{
    AutoModerationAction, AutoModerationActionMetadata, AutoModerationActionType,
    AutoModerationEventType, AutoModerationTriggerMetadata, AutoModerationTriggerType,
    KeywordPresetType,
};
use cordion_model::channel::Channel;
use cordion_model::id::Id;
use cordion_model::sticker::StickerPackList;
use cordion_model::user::User;
use serde_json::json;

use super::{EVERYONE_ROLE, request_channel_id};
use crate::patch::Patch;
use crate::payload::auto_moderation::{
    CreateAutoModerationRulePayload, ModifyAutoModerationRulePayload,
};
use crate::payload::emoji::{
    CreateApplicationEmojiPayload, CreateGuildEmojiPayload, ModifyApplicationEmojiPayload,
    ModifyGuildEmojiPayload,
};
use crate::payload::sticker::{CreateGuildStickerPayload, ModifyGuildStickerPayload};
use crate::payload::user::{CreateDmPayload, CreateGroupDmPayload, ModifyCurrentUserPayload};
use crate::payload::voice::{ModifyCurrentUserVoiceStatePayload, ModifyUserVoiceStatePayload};
use crate::payload::webhook::{
    CreateWebhookPayload, EditWebhookMessagePayload, ModifyWebhookPayload,
    ModifyWebhookWithTokenPayload,
};

/// Tests the direct message and group DM request payloads.
#[test]
fn channel_dm_requests_match_documented_fields() {
    let create_dm = CreateDmPayload {
        recipient_id: Id::<User>::new(1_088_605_110_638_227_537),
    };
    assert_eq!(
        serde_json::to_value(create_dm).unwrap(),
        serde_json::json!({"recipient_id": "1088605110638227537"})
    );

    let create_group: CreateGroupDmPayload = serde_json::from_str(
        r#"{
            "access_tokens": ["token-a", "token-b"],
            "nicks": {"41771983429993000": "Nelly"}
        }"#,
    )
    .unwrap();
    assert_eq!(create_group.access_tokens.len(), 2);
    assert_eq!(create_group.nicks.as_ref().unwrap().len(), 1);

    let value = serde_json::to_value(&create_group).unwrap();
    assert_eq!(value["access_tokens"][1], "token-b");
    assert_eq!(value["nicks"]["41771983429993000"], "Nelly");
}

/// Tests the voice state modification request payloads.
#[test]
fn voice_state_requests_match_documented_fields() {
    let current: ModifyCurrentUserVoiceStatePayload =
        serde_json::from_str(r#"{"channel_id": "96008815106887111", "suppress": false}"#).unwrap();
    assert_eq!(current.channel_id.unwrap().get(), 96_008_815_106_887_111);
    assert_eq!(current.suppress, Some(false));
    assert!(current.request_to_speak_timestamp.is_none());
    assert_eq!(
        serde_json::to_value(current).unwrap(),
        serde_json::json!({
            "channel_id": "96008815106887111",
            "suppress": false
        })
    );

    let user = ModifyUserVoiceStatePayload { channel_id: None, suppress: Some(true) };
    assert_eq!(serde_json::to_value(user).unwrap(), serde_json::json!({"suppress": true}));

    let speaking = ModifyCurrentUserVoiceStatePayload {
        channel_id: Some(Id::<Channel>::new(96_008_815_106_887_111)),
        suppress: None,
        request_to_speak_timestamp: Some(UNIX_EPOCH + Duration::from_secs(1_693_579_682)),
    };
    assert_eq!(
        serde_json::to_value(speaking).unwrap()["request_to_speak_timestamp"],
        "2023-09-01T14:48:02+00:00"
    );
}

/// Tests the sticker pack list response and guild sticker creation request.
#[test]
fn sticker_pack_list_and_create_request_match_documented_fields() {
    let list: StickerPackList = serde_json::from_str(
        r#"{
            "sticker_packs": [
                {
                    "id": "847199849233514549",
                    "stickers": [],
                    "name": "Wumpus Beyond",
                    "sku_id": "847199849233514547",
                    "cover_sticker_id": "749053689419006003",
                    "description": "Say hello to Wumpus!",
                    "banner_asset_id": "761773777976819732"
                }
            ]
        }"#,
    )
    .unwrap();

    assert_eq!(list.sticker_packs.len(), 1);
    assert_eq!(list.sticker_packs[0].name, "Wumpus Beyond");
    assert_eq!(list.sticker_packs[0].stickers.len(), 0);
    let value = serde_json::to_value(&list).unwrap();
    assert_eq!(value["sticker_packs"][0]["id"], "847199849233514549");

    let create: CreateGuildStickerPayload = serde_json::from_str(
        r#"{"name": "Wave", "description": "Wumpus waves hello", "tags": "wumpus, wave"}"#,
    )
    .unwrap();
    assert_eq!(create.name, "Wave");
    assert_eq!(create.tags, "wumpus, wave");
    let value = serde_json::to_value(&create).unwrap();
    assert_eq!(value["description"], "Wumpus waves hello");
}

/// Tests that webhook modification bodies omit absent fields and accept a
/// channel move.
#[test]
fn webhook_modification_requests_omit_absent_fields() {
    assert_eq!(
        serde_json::to_value(ModifyWebhookPayload::default()).unwrap(),
        serde_json::json!({})
    );
    assert_eq!(
        serde_json::to_value(ModifyWebhookWithTokenPayload::default()).unwrap(),
        serde_json::json!({})
    );

    let modify: ModifyWebhookPayload = serde_json::from_str(
        r#"{
            "name": "Spooky Webhook",
            "avatar": "data:image/png;base64,BASE64",
            "channel_id": "41771983423143937"
        }"#,
    )
    .unwrap();

    assert_eq!(modify.name.as_deref(), Some("Spooky Webhook"));
    assert_eq!(
        modify.avatar.get().map(|avatar| &**avatar),
        Some("data:image/png;base64,BASE64")
    );
    assert_eq!(modify.channel_id.unwrap().get(), 41_771_983_423_143_937);

    let value = serde_json::to_value(&modify).unwrap();
    assert_eq!(value["name"], "Spooky Webhook");
    assert_eq!(value["avatar"], "data:image/png;base64,BASE64");
    assert_eq!(value["channel_id"], "41771983423143937");

    let cleared: ModifyWebhookPayload = serde_json::from_str(r#"{"avatar": null}"#).unwrap();
    assert_eq!(cleared.avatar, Patch::Null);
    assert_eq!(serde_json::to_value(cleared).unwrap(), serde_json::json!({"avatar": null}));

    let token: ModifyWebhookWithTokenPayload =
        serde_json::from_str(r#"{"name": "Renamed"}"#).unwrap();
    assert_eq!(token.name.as_deref(), Some("Renamed"));
    assert!(token.avatar.is_unchanged());
}

/// Tests the edit webhook message body.
#[test]
fn edit_webhook_message_request_matches_documented_fields() {
    let request: EditWebhookMessagePayload = serde_json::from_str(
        r#"{
            "content": "updated",
            "embeds": [],
            "flags": 4,
            "components": [],
            "attachments": []
        }"#,
    )
    .unwrap();

    assert_eq!(request.content.get().map(|content| &**content), Some("updated"));
    assert_eq!(request.flags.get().unwrap().bits(), 4);
    assert!(request.allowed_mentions.is_unchanged());

    let value = serde_json::to_value(&request).unwrap();
    assert_eq!(value["content"], "updated");
    assert_eq!(value["flags"], 4);
    assert!(value.get("username").is_none());
    assert!(value.get("poll").is_none() || value["poll"].is_null());
}

/// Tests that the emoji request bodies round-trip their documented fields,
/// including the base64 128x128 image data.
#[test]
fn emoji_requests_round_trip_fields() {
    let create = CreateGuildEmojiPayload {
        name: Cow::Owned("LUL".to_string()),
        image: Cow::Owned("data:image/png;base64,aW1hZ2UtZGF0YQ==".to_string()),
        roles: Some(Cow::Owned(vec![EVERYONE_ROLE])),
    };
    let value = serde_json::to_value(&create).unwrap();
    assert_eq!(value["name"], "LUL");
    assert_eq!(value["image"], "data:image/png;base64,aW1hZ2UtZGF0YQ==");
    assert_eq!(value["roles"], json!(["41771983429993937"]));
    let decoded: CreateGuildEmojiPayload = serde_json::from_value(value).unwrap();
    assert_eq!(decoded, create);

    let without_roles = CreateGuildEmojiPayload {
        name: Cow::Owned("LUL".to_string()),
        image: Cow::Owned("data:image/png;base64,aW1hZ2UtZGF0YQ==".to_string()),
        roles: None,
    };
    assert_eq!(
        serde_json::to_value(&without_roles).unwrap(),
        json!({"name": "LUL", "image": "data:image/png;base64,aW1hZ2UtZGF0YQ=="})
    );
    assert!(serde_json::from_str::<CreateGuildEmojiPayload>(r#"{"name": "LUL"}"#).is_err());

    let modify = ModifyGuildEmojiPayload {
        name: Some(Cow::Owned("LOL".to_string())),
        roles: Patch::Unchanged,
    };
    let value = serde_json::to_value(&modify).unwrap();
    assert_eq!(value["name"], "LOL");
    assert!(value.get("roles").is_none());
    let decoded: ModifyGuildEmojiPayload = serde_json::from_value(value).unwrap();
    assert_eq!(decoded, modify);

    let modify_roles = ModifyGuildEmojiPayload {
        name: None,
        roles: Patch::Set(Cow::Owned(vec![])),
    };
    assert_eq!(serde_json::to_value(&modify_roles).unwrap(), json!({"roles": []}));

    let cleared_roles = ModifyGuildEmojiPayload { name: None, roles: Patch::Null };
    assert_eq!(serde_json::to_value(&cleared_roles).unwrap(), json!({"roles": null}));

    let empty = ModifyGuildEmojiPayload { name: None, roles: Patch::Unchanged };
    assert_eq!(serde_json::to_value(&empty).unwrap(), json!({}));

    let create_app = CreateApplicationEmojiPayload {
        name: Cow::Owned("LUL".to_string()),
        image: Cow::Owned("data:image/png;base64,aW1hZ2UtZGF0YQ==".to_string()),
    };
    let value = serde_json::to_value(&create_app).unwrap();
    assert_eq!(value["name"], "LUL");
    assert_eq!(value["image"], "data:image/png;base64,aW1hZ2UtZGF0YQ==");
    let decoded: CreateApplicationEmojiPayload = serde_json::from_value(value).unwrap();
    assert_eq!(decoded, create_app);
    assert!(
        serde_json::from_str::<CreateApplicationEmojiPayload>(
            r#"{"name": "LUL", "image": "data:image/png;base64,"}"#
        )
        .is_ok()
    );

    let modify_app = ModifyApplicationEmojiPayload {
        name: Some(Cow::Owned("LOL".to_string())),
    };
    assert_eq!(serde_json::to_value(&modify_app).unwrap(), json!({"name": "LOL"}));
    assert_eq!(
        serde_json::from_str::<ModifyApplicationEmojiPayload>(r#"{"name": "LOL"}"#).unwrap(),
        modify_app
    );

    let empty_app = ModifyApplicationEmojiPayload { name: None };
    assert_eq!(serde_json::to_value(&empty_app).unwrap(), json!({}));
}

/// Tests that the Auto Moderation rule request bodies round-trip their
/// documented fields, including trigger metadata and actions.
#[test]
fn auto_moderation_rule_requests_round_trip_fields() {
    let create = CreateAutoModerationRulePayload {
        name: Cow::Owned("Keyword Filter 1".to_string()),
        event_type: AutoModerationEventType::MESSAGE_SEND,
        trigger_type: AutoModerationTriggerType::KEYWORD,
        trigger_metadata: Some(Cow::Owned(AutoModerationTriggerMetadata {
            keyword_filter: Some(vec!["cat*".to_string(), "*dog".to_string()]),
            regex_patterns: Some(vec!["(b|c)at".to_string()]),
            presets: None,
            allow_list: None,
            mention_total_limit: None,
            mention_raid_protection_enabled: None,
        })),
        actions: Cow::Owned(vec![
            AutoModerationAction {
                kind: AutoModerationActionType::BLOCK_MESSAGE,
                metadata: Some(AutoModerationActionMetadata {
                    custom_message: Some(
                        "Please keep financial discussions limited to the #finance channel"
                            .to_string(),
                    ),
                    ..Default::default()
                }),
            },
            AutoModerationAction {
                kind: AutoModerationActionType::SEND_ALERT_MESSAGE,
                metadata: Some(AutoModerationActionMetadata {
                    channel_id: Some(request_channel_id(123_456_789_123_456_789)),
                    ..Default::default()
                }),
            },
        ]),
        enabled: Some(true),
        exempt_roles: Some(Cow::Owned(vec![EVERYONE_ROLE])),
        exempt_channels: Some(Cow::Owned(vec![request_channel_id(523_456_789_123_456_789)])),
    };

    let value = serde_json::to_value(&create).unwrap();
    assert_eq!(value["name"], "Keyword Filter 1");
    assert_eq!(value["event_type"], 1);
    assert_eq!(value["trigger_type"], 1);
    assert_eq!(value["trigger_metadata"]["keyword_filter"], json!(["cat*", "*dog"]));
    assert_eq!(value["trigger_metadata"]["regex_patterns"], json!(["(b|c)at"]));
    assert_eq!(value["actions"][0]["type"], 1);
    assert_eq!(
        value["actions"][0]["metadata"]["custom_message"],
        "Please keep financial discussions limited to the #finance channel"
    );
    assert_eq!(value["actions"][1]["type"], 2);
    assert_eq!(value["actions"][1]["metadata"]["channel_id"], "123456789123456789");
    assert_eq!(value["enabled"], true);
    assert_eq!(value["exempt_roles"], json!(["41771983429993937"]));
    assert_eq!(value["exempt_channels"], json!(["523456789123456789"]));

    let decoded: CreateAutoModerationRulePayload = serde_json::from_value(value).unwrap();
    assert_eq!(decoded, create);

    let minimal = CreateAutoModerationRulePayload {
        name: Cow::Owned("Spam Filter".to_string()),
        event_type: AutoModerationEventType::MESSAGE_SEND,
        trigger_type: AutoModerationTriggerType::SPAM,
        trigger_metadata: None,
        actions: Cow::Owned(vec![]),
        enabled: None,
        exempt_roles: None,
        exempt_channels: None,
    };
    assert_eq!(
        serde_json::to_value(&minimal).unwrap(),
        json!({
            "name": "Spam Filter",
            "event_type": 1,
            "trigger_type": 3,
            "actions": []
        })
    );
    assert!(
        serde_json::from_str::<CreateAutoModerationRulePayload>(
            r#"{"event_type": 1, "trigger_type": 3, "actions": []}"#
        )
        .is_err()
    );

    let preset = CreateAutoModerationRulePayload {
        name: Cow::Owned("Preset Filter".to_string()),
        event_type: AutoModerationEventType::MESSAGE_SEND,
        trigger_type: AutoModerationTriggerType::KEYWORD_PRESET,
        trigger_metadata: Some(Cow::Owned(AutoModerationTriggerMetadata {
            presets: Some(vec![KeywordPresetType::PROFANITY, KeywordPresetType::SLURS]),
            ..Default::default()
        })),
        actions: Cow::Owned(vec![]),
        enabled: None,
        exempt_roles: None,
        exempt_channels: None,
    };
    let value = serde_json::to_value(&preset).unwrap();
    assert_eq!(value["trigger_metadata"]["presets"], json!([1, 3]));
    assert!(value["trigger_metadata"].get("keyword_filter").is_none());

    let modify = ModifyAutoModerationRulePayload {
        name: Some(Cow::Owned("Renamed Filter".to_string())),
        event_type: Some(AutoModerationEventType::MEMBER_UPDATE),
        trigger_metadata: None,
        actions: None,
        enabled: Some(false),
        exempt_roles: None,
        exempt_channels: None,
    };
    let value = serde_json::to_value(&modify).unwrap();
    assert_eq!(value["name"], "Renamed Filter");
    assert_eq!(value["event_type"], 2);
    assert_eq!(value["enabled"], false);
    assert!(value.get("trigger_type").is_none());
    let decoded: ModifyAutoModerationRulePayload = serde_json::from_value(value).unwrap();
    assert_eq!(decoded, modify);

    let empty = ModifyAutoModerationRulePayload {
        name: None,
        event_type: None,
        trigger_metadata: None,
        actions: None,
        enabled: None,
        exempt_roles: None,
        exempt_channels: None,
    };
    assert_eq!(serde_json::to_value(&empty).unwrap(), json!({}));
    assert_eq!(serde_json::from_str::<ModifyAutoModerationRulePayload>("{}").unwrap(), empty);
}

/// Tests the create webhook request body.
#[test]
fn create_webhook_request_matches_documented_fields() {
    let request: CreateWebhookPayload = serde_json::from_str(
        r#"{"name": "Test Webhook", "avatar": "data:image/png;base64,BASE64"}"#,
    )
    .unwrap();

    assert_eq!(request.name.as_deref(), Some("Test Webhook"));
    assert_eq!(request.avatar.as_deref(), Some("data:image/png;base64,BASE64"));
    assert_eq!(
        serde_json::to_value(&request).unwrap(),
        serde_json::json!({"name": "Test Webhook", "avatar": "data:image/png;base64,BASE64"})
    );

    assert_eq!(
        serde_json::to_value(CreateWebhookPayload { name: None, avatar: None }).unwrap(),
        serde_json::json!({})
    );
}

/// Tests the modify guild sticker request body.
#[test]
fn modify_guild_sticker_request_matches_documented_fields() {
    let request: ModifyGuildStickerPayload = serde_json::from_str(
        r#"{"name": "Wave", "description": "Wumpus waves hello", "tags": "wumpus, wave"}"#,
    )
    .unwrap();

    assert_eq!(request.name.as_deref(), Some("Wave"));
    assert_eq!(request.tags.as_deref(), Some("wumpus, wave"));
    assert_eq!(
        request.description.get().map(|description| &**description),
        Some("Wumpus waves hello")
    );

    assert_eq!(
        serde_json::to_value(&request).unwrap(),
        serde_json::json!({
            "name": "Wave",
            "description": "Wumpus waves hello",
            "tags": "wumpus, wave"
        })
    );
    assert_eq!(
        serde_json::to_value(ModifyGuildStickerPayload {
            name: None,
            description: Patch::Unchanged,
            tags: None,
        })
        .unwrap(),
        serde_json::json!({})
    );
    assert_eq!(
        serde_json::to_value(ModifyGuildStickerPayload {
            name: None,
            description: Patch::Null,
            tags: None,
        })
        .unwrap(),
        serde_json::json!({"description": null})
    );
}

/// Tests the modify current user request body.
#[test]
fn modify_current_user_request_matches_documented_fields() {
    let request: ModifyCurrentUserPayload = serde_json::from_str(
        r#"{"username": "new-name", "avatar": "data:image/png;base64,BASE64", "banner": null}"#,
    )
    .unwrap();

    assert_eq!(request.username.as_deref(), Some("new-name"));
    assert_eq!(
        request.avatar.get().map(|avatar| &**avatar),
        Some("data:image/png;base64,BASE64")
    );
    assert_eq!(request.banner, Patch::Null);

    let value = serde_json::to_value(&request).unwrap();
    assert_eq!(value["username"], "new-name");
    assert_eq!(value["banner"], serde_json::Value::Null);
    assert_eq!(
        serde_json::to_value(ModifyCurrentUserPayload {
            username: None,
            avatar: Patch::Unchanged,
            banner: Patch::Unchanged,
        })
        .unwrap(),
        serde_json::json!({})
    );
}
