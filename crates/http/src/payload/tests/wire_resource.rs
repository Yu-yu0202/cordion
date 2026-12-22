/*
 * Copyright (c) 2026 Yu-yu0202
 *
 * This Source Code Form is subject to the terms of the
 * Mozilla Public License, v. 2.0. If a copy of the MPL
 * was not distributed with this file, You can obtain one at
 * https://mozilla.org/MPL/2.0/.
 */

use std::borrow::Cow;

use cordion_model::auto_moderation::{
    AutoModerationAction, AutoModerationActionMetadata, AutoModerationActionType,
    AutoModerationEventType, AutoModerationTriggerMetadata, AutoModerationTriggerType,
    KeywordPresetType,
};
use serde_json::json;

use super::{EVERYONE_ROLE, request_channel_id};
use crate::payload::auto_moderation::{
    CreateAutoModerationRulePayload, ModifyAutoModerationRulePayload,
};
use crate::payload::webhook::{
    CreateWebhookPayload, EditWebhookMessagePayload, ModifyWebhookPayload,
    ModifyWebhookWithTokenPayload,
};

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
    assert_eq!(modify.avatar.as_deref(), Some("data:image/png;base64,BASE64"));
    assert_eq!(modify.channel_id.unwrap().get(), 41_771_983_423_143_937);

    let value = serde_json::to_value(&modify).unwrap();
    assert_eq!(value["name"], "Spooky Webhook");
    assert_eq!(value["channel_id"], "41771983423143937");

    let token: ModifyWebhookWithTokenPayload =
        serde_json::from_str(r#"{"name": "Renamed"}"#).unwrap();
    assert_eq!(token.name.as_deref(), Some("Renamed"));
    assert!(token.avatar.is_none());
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

    assert_eq!(request.content.as_deref(), Some("updated"));
    assert_eq!(request.flags.unwrap().bits(), 4);
    assert!(request.allowed_mentions.is_none());

    let value = serde_json::to_value(&request).unwrap();
    assert_eq!(value["content"], "updated");
    assert_eq!(value["flags"], 4);
    assert!(value.get("username").is_none());
    assert!(value.get("poll").is_none() || value["poll"].is_null());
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
