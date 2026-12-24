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

//! Wire-format tests for Discord Social SDK lobbies and application identity profiles.

#![allow(clippy::unwrap_used)]

use cordion_model::social::identity_profile::{DynamicField, DynamicFieldValue, ProviderType};
use cordion_model::social::lobby::{Lobby, LobbyInvite, LobbyMemberFlags, LobbyMessage};

#[test]
fn lobby_matches_discord_example() {
    let lobby: Lobby = serde_json::from_str(
        r#"{
            "id": "96008815106887111",
            "application_id": "41771983429993937",
            "metadata": {"topic": "we need more redstone"},
            "members": [
                {
                    "id": "41771983429993000",
                    "metadata": null,
                    "flags": 1,
                    "additional_name": "Twindly Shimmerleaf"
                }
            ]
        }"#,
    )
    .unwrap();

    assert_eq!(lobby.id.get(), 96_008_815_106_887_111);
    assert_eq!(lobby.application_id.get(), 41_771_983_429_993_937);
    assert_eq!(lobby.metadata.as_ref().unwrap()["topic"], "we need more redstone");
    assert!(lobby.linked_channel.is_none());

    let member = &lobby.members[0];
    assert_eq!(member.id.get(), 41_771_983_429_993_000);
    assert!(member.metadata.is_none());
    assert_eq!(member.flags, Some(LobbyMemberFlags::CAN_LINK_LOBBY));
    assert_eq!(member.additional_name.as_deref(), Some("Twindly Shimmerleaf"));

    let value = serde_json::to_value(&lobby).unwrap();
    assert_eq!(value["id"], "96008815106887111");
    assert!(value["members"][0]["metadata"].is_null());
    assert_eq!(value["members"][0]["flags"], 1);
    assert!(value.get("linked_channel").is_none());
}

/// Tests that lobby metadata and flags omit or emit `null` as documented.
#[test]
fn lobby_nullable_and_optional_fields() {
    let lobby: Lobby =
        serde_json::from_str(r#"{"id": "1", "application_id": "2", "members": []}"#).unwrap();

    assert!(lobby.metadata.is_none());
    assert_eq!(serde_json::to_value(&lobby).unwrap()["metadata"], serde_json::Value::Null);

    let flags: LobbyMemberFlags = serde_json::from_str("9223372036854775809").unwrap();
    assert_eq!(flags.raw(), 9_223_372_036_854_775_809);
    assert_eq!(LobbyMemberFlags::from_raw(1), LobbyMemberFlags::CAN_LINK_LOBBY);
}

/// Tests the lobby message object from Discord's lobby resource.
#[test]
fn lobby_message_matches_documented_fields() {
    let message: LobbyMessage = serde_json::from_str(
        r#"{
            "id": "98139515623658496",
            "type": 0,
            "content": "hello",
            "lobby_id": "96008815106887111",
            "channel_id": "96008815106887111",
            "author": {
                "id": "41771983429993000",
                "username": "Nelly",
                "discriminator": "0001"
            },
            "lobby_member": {"additional_name": "Twindly Shimmerleaf"},
            "metadata": null,
            "moderation_metadata": null,
            "flags": 0,
            "application_id": "41771983429993937"
        }"#,
    )
    .unwrap();

    assert_eq!(message.id.get(), 98_139_515_623_658_496);
    assert_eq!(message.content, "hello");
    assert_eq!(message.lobby_id.get(), 96_008_815_106_887_111);
    assert_eq!(message.channel_id.get(), 96_008_815_106_887_111);
    assert_eq!(message.author.username, "Nelly");
    assert_eq!(message.lobby_member.as_ref().unwrap().additional_name, "Twindly Shimmerleaf");
    assert!(message.metadata.is_none());
    assert!(message.moderation_metadata.is_none());
    assert_eq!(message.flags.bits(), 0);

    let value = serde_json::to_value(&message).unwrap();
    assert_eq!(value["type"], 0);
    assert_eq!(value["channel_id"], "96008815106887111");
    assert!(value["metadata"].is_null());
}

/// Tests the lobby invite object from Discord's lobby resource.
#[test]
fn lobby_invite_matches_documented_fields() {
    let invite: LobbyInvite = serde_json::from_str(r#"{"code": "abcdefg"}"#).unwrap();

    assert_eq!(invite.code, "abcdefg");
    assert_eq!(serde_json::to_value(&invite).unwrap(), serde_json::json!({"code": "abcdefg"}));
}

/// Tests that unknown provider types and dynamic field types are preserved.
#[test]
fn identity_profile_preserves_unknown_values() {
    let provider: ProviderType = serde_json::from_str("\"unknown_provider\"").unwrap();
    assert_eq!(provider.as_str(), "unknown_provider");

    let field: DynamicField =
        serde_json::from_str(r#"{"type": 9, "name": "mystery", "value": "text"}"#).unwrap();
    assert_eq!(field.kind.raw(), 9);
    assert_eq!(field.value, DynamicFieldValue::String("text".to_string()));
}
