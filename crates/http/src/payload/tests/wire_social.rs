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

use cordion_model::social::identity_profile::{
    ApplicationIdentityList, ApplicationIdentityProfile, DynamicField, DynamicFieldType,
    DynamicFieldValue, Media, ProfileData, ProviderType,
};
use cordion_model::social::lobby::LobbyMemberFlags;

use crate::patch::Patch;
use crate::payload::social::identity_profile::{
    DeleteApplicationIdentityPayload, UpdateApplicationIdentityProfilePayload,
};
use crate::payload::social::lobby::{
    BulkLobbyMemberPayload, CreateLobbyPayload, CreateOrJoinLobbyPayload, LinkLobbyChannelPayload,
    ModifyLobbyPayload, SendLobbyMessagePayload, UpdateLobbyMessageModerationMetadataPayload,
    UpsertLobbyMemberPayload,
};

/// Tests the lobby request payloads used by the lobby endpoints.
#[test]
fn lobby_requests_omit_absent_fields() {
    let create: CreateLobbyPayload = serde_json::from_str(
        r#"{
            "metadata": {"topic": "redstone"},
            "members": [
                {"id": "41771983429993000", "flags": 1, "additional_name": "Twindly Shimmerleaf"}
            ],
            "idle_timeout_seconds": 3600
        }"#,
    )
    .unwrap();

    assert_eq!(create.metadata.as_ref().unwrap()["topic"], "redstone");
    assert_eq!(create.members.as_ref().unwrap().len(), 1);
    assert_eq!(
        create.members.as_ref().unwrap()[0].additional_name.get().map(|name| &**name),
        Some("Twindly Shimmerleaf")
    );
    assert_eq!(create.idle_timeout_seconds, Some(3600));

    let value = serde_json::to_value(&create).unwrap();
    assert_eq!(value["metadata"]["topic"], "redstone");
    assert_eq!(value["members"][0]["id"], "41771983429993000");
    assert_eq!(value["idle_timeout_seconds"], 3600);

    let join: CreateOrJoinLobbyPayload =
        serde_json::from_str(r#"{"secret": "matchmaking-secret"}"#).unwrap();
    assert_eq!(join.secret, "matchmaking-secret");
    assert!(join.lobby_metadata.is_none());
    let value = serde_json::to_value(&join).unwrap();
    assert_eq!(value["secret"], "matchmaking-secret");
    assert!(value.get("lobby_metadata").is_none());
    assert!(value.get("member_metadata").is_none());

    let modify: ModifyLobbyPayload =
        serde_json::from_str(r#"{"metadata": {"topic": "more redstone"}}"#).unwrap();
    assert_eq!(modify.metadata.as_ref().unwrap()["topic"], "more redstone");

    let upsert: UpsertLobbyMemberPayload =
        serde_json::from_str(r#"{"metadata": null, "flags": 1, "additional_name": null}"#).unwrap();
    assert!(upsert.metadata.is_none());
    assert_eq!(upsert.flags, Some(LobbyMemberFlags::CAN_LINK_LOBBY));
    assert_eq!(upsert.additional_name, Patch::Null);
    assert_eq!(
        serde_json::to_value(&upsert).unwrap(),
        serde_json::json!({"flags": 1, "additional_name": null})
    );

    let bulk: BulkLobbyMemberPayload =
        serde_json::from_str(r#"{"id": "41771983429993000", "remove_member": true}"#).unwrap();
    assert_eq!(bulk.remove_member, Some(true));
    assert!(bulk.metadata.is_none());
    assert!(bulk.additional_name.is_unchanged());

    let link: LinkLobbyChannelPayload =
        serde_json::from_str(r#"{"channel_id": "96008815106887111"}"#).unwrap();
    assert_eq!(link.channel_id.unwrap().get(), 96_008_815_106_887_111);
    assert_eq!(
        serde_json::to_value(LinkLobbyChannelPayload { channel_id: None }).unwrap(),
        serde_json::json!({})
    );

    let send: SendLobbyMessagePayload = serde_json::from_str(r#"{"content": "hello"}"#).unwrap();
    assert_eq!(send.content, "hello");
    assert!(send.metadata.is_none());
    assert!(send.flags.is_none());
}

/// Tests the application identity profile example from Discord's documentation.
#[test]
fn identity_profile_matches_discord_example() {
    let profile: ApplicationIdentityProfile = serde_json::from_str(
        r#"{
            "username": "johndoe123",
            "metadata": null,
            "data": {
                "primary": {
                    "season": "Season 3",
                    "rank_name": "Silver",
                    "rank_image": {"url": "https://example.com/assets/rank-images/silver.png"},
                    "highest_rank": "Platinum",
                    "highest_rank_image": {"url": "https://example.com/assets/rank-images/platinum.png"},
                    "featured_played_character": "John Doe",
                    "featured_played_character_image": {"url": "https://example.com/assets/character-images/john-doe.png"},
                    "playtime_hours": 69.41,
                    "total_wins": 57,
                    "current_period_wins": 8,
                    "total_games": 100,
                    "current_period_games": 10,
                    "total_kills": 253,
                    "current_period_kills": 35,
                    "total_assists": 478,
                    "current_period_assists": 68,
                    "total_deaths": 561,
                    "current_period_deaths": 21
                },
                "dynamic": [
                    {"type": 1, "name": "my_string", "value": "hello"},
                    {"type": 2, "name": "my_number", "value": 123.45},
                    {"type": 3, "name": "my_media", "value": {"url": "https://example.com/some-media.png"}}
                ]
            }
        }"#,
    )
    .unwrap();

    assert_eq!(profile.username.as_deref(), Some("johndoe123"));
    assert!(profile.metadata.is_none());

    let data = profile.data.as_ref().unwrap();
    let primary = data.primary.as_ref().unwrap();
    assert_eq!(primary.season.as_deref(), Some("Season 3"));
    assert_eq!(primary.rank_name.as_deref(), Some("Silver"));
    assert_eq!(
        primary.rank_image.as_ref().unwrap().url,
        "https://example.com/assets/rank-images/silver.png"
    );
    assert_eq!(primary.highest_rank.as_deref(), Some("Platinum"));
    assert_eq!(primary.playtime_hours, Some(69.41));
    assert_eq!(primary.total_wins, Some(57));
    assert_eq!(primary.current_period_wins, Some(8));
    assert_eq!(primary.total_games, Some(100));
    assert_eq!(primary.current_period_games, Some(10));
    assert_eq!(primary.total_kills, Some(253));
    assert_eq!(primary.current_period_kills, Some(35));
    assert_eq!(primary.total_assists, Some(478));
    assert_eq!(primary.current_period_assists, Some(68));
    assert_eq!(primary.total_deaths, Some(561));
    assert_eq!(primary.current_period_deaths, Some(21));
    assert!(primary.featured_played_character_image.is_some());

    let dynamic = data.dynamic.as_ref().unwrap();
    assert_eq!(dynamic[0].kind, DynamicFieldType::STRING);
    assert_eq!(dynamic[0].name, "my_string");
    assert_eq!(dynamic[0].value, DynamicFieldValue::String("hello".to_string()));
    assert_eq!(dynamic[1].kind, DynamicFieldType::NUMBER);
    assert_eq!(dynamic[1].value, DynamicFieldValue::Number(123.45));
    assert_eq!(dynamic[2].kind, DynamicFieldType::MEDIA);
    assert_eq!(
        dynamic[2].value,
        DynamicFieldValue::Media(Media {
            url: "https://example.com/some-media.png".to_string(),
        })
    );

    let request = UpdateApplicationIdentityProfilePayload {
        username: None,
        data: Some(Cow::Owned(ProfileData {
            primary: None,
            dynamic: Some(vec![DynamicField {
                kind: DynamicFieldType::NUMBER,
                name: "wins".to_string(),
                value: DynamicFieldValue::Number(3.0),
            }]),
        })),
    };
    let value = serde_json::to_value(&request).unwrap();
    assert!(value.get("username").is_none());
    assert_eq!(value["data"]["dynamic"][0]["type"], 2);
    assert_eq!(value["data"]["dynamic"][0]["name"], "wins");
    assert_eq!(value["data"]["dynamic"][0]["value"], 3.0);
}

/// Tests the application identity list response.
#[test]
fn application_identity_list_matches_documented_fields() {
    let list: ApplicationIdentityList = serde_json::from_str(
        r#"{
            "identities": [
                {
                    "user_id": "41771983429993000",
                    "provider_type": "NONE",
                    "provider_issued_user_id": "external-user-1"
                },
                {
                    "user_id": "41771983429993001",
                    "provider_type": "STEAM",
                    "provider_id": "provider-id",
                    "provider_issued_user_id": "external-user-2"
                }
            ]
        }"#,
    )
    .unwrap();

    assert_eq!(list.identities.len(), 2);
    let identity = &list.identities[0];
    assert_eq!(identity.user_id.unwrap().get(), 41_771_983_429_993_000);
    assert_eq!(identity.provider_type, ProviderType::NONE);
    assert_eq!(identity.provider_issued_user_id, "external-user-1");
    assert!(identity.provider_id.is_none());
    assert_eq!(list.identities[1].provider_id.as_deref(), Some("provider-id"));

    let value = serde_json::to_value(&list).unwrap();
    assert_eq!(value["identities"][0]["provider_type"], "NONE");
    assert!(value["identities"][0].get("provider_id").is_none());

    let update = UpdateApplicationIdentityProfilePayload {
        username: Some(Cow::Owned("new-name".to_string())),
        data: None,
    };
    let value = serde_json::to_value(&update).unwrap();
    assert_eq!(value["username"], "new-name");
    assert!(value.get("data").is_none());
}

/// Tests the lobby message moderation metadata request body.
#[test]
fn update_lobby_message_moderation_metadata_matches_documented_fields() {
    let request: UpdateLobbyMessageModerationMetadataPayload =
        serde_json::from_str(r#"{"decision": "allow", "reason": "reviewed"}"#).unwrap();

    assert_eq!(request.metadata.len(), 2);
    assert_eq!(request.metadata["decision"], "allow");
    assert_eq!(
        serde_json::to_value(&request).unwrap(),
        serde_json::json!({"decision": "allow", "reason": "reviewed"})
    );

    assert_eq!(
        serde_json::to_value(UpdateLobbyMessageModerationMetadataPayload::default()).unwrap(),
        serde_json::json!({})
    );
}

/// Tests the delete application identity request body.
#[test]
fn delete_application_identity_request_matches_documented_fields() {
    let request: DeleteApplicationIdentityPayload =
        serde_json::from_str(r#"{"provider_id": "provider-id"}"#).unwrap();

    assert_eq!(request.provider_id.as_deref(), Some("provider-id"));
    assert_eq!(
        serde_json::to_value(&request).unwrap(),
        serde_json::json!({"provider_id": "provider-id"})
    );

    let empty: DeleteApplicationIdentityPayload = serde_json::from_str("{}").unwrap();
    assert!(empty.provider_id.is_none());
    assert_eq!(serde_json::to_value(&empty).unwrap(), serde_json::json!({}));
}
