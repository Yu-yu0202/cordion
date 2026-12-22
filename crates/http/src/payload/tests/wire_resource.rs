/*
 * Copyright (c) 2026 Yu-yu0202
 *
 * This Source Code Form is subject to the terms of the
 * Mozilla Public License, v. 2.0. If a copy of the MPL
 * was not distributed with this file, You can obtain one at
 * https://mozilla.org/MPL/2.0/.
 */

use serde_json::json;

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
