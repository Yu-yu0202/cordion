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

//! Wire-format tests for the message model and its nested objects.

#![allow(clippy::unwrap_used)]

mod wire_common;

use cordion_model::channel::{ChannelId, ChannelType};
use cordion_model::component::{ButtonStyle, Component};
use cordion_model::event::webhook_event::{WebhookEventBodyData, WebhookEventPayload};
use cordion_model::guild::GuildId;
use cordion_model::interaction::{InteractionType, MessageInteractionMetadata};
use cordion_model::message::{
    BaseTheme, Embed, GetChannelPinsResponse, Message, MessageFlags, MessageId, MessagePin,
    MessageReference, MessageReferenceType, MessageType, SharedClientTheme,
};
use serde_json::{Value, json};
use wire_common::*;

/// Tests the message object with components, reactions, a reply reference, a
/// forward snapshot, and interaction metadata.
#[test]
fn message_decodes_components_reactions_and_forward_snapshot() {
    let message: Message = serde_json::from_str(
        r#"{
            "id": "1081000000000000001",
            "channel_id": "1081000000000000002",
            "author": {
                "id": "1081000000000000003",
                "username": "Cordion",
                "discriminator": "0",
                "global_name": "Cordion",
                "avatar": null,
                "bot": true,
                "public_flags": 0
            },
            "content": "Hello",
            "timestamp": "2026-01-02T03:04:05.006000+00:00",
            "edited_timestamp": null,
            "tts": false,
            "mention_everyone": false,
            "mentions": [
                {"id": "53908232506183680", "username": "Mason", "discriminator": "1337"}
            ],
            "mention_roles": ["1081000000000000004"],
            "attachments": [
                {
                    "id": "1081000000000000005",
                    "filename": "image.png",
                    "title": "Image",
                    "description": "A test image",
                    "content_type": "image/png",
                    "size": 12345,
                    "url": "https://cdn.discordapp.com/attachments/1081000000000000002/1081000000000000005/image.png",
                    "proxy_url": "https://media.discordapp.net/attachments/1081000000000000002/1081000000000000005/image.png",
                    "height": 720,
                    "width": 1280,
                    "placeholder": "abc",
                    "placeholder_version": 1,
                    "flags": 16
                }
            ],
            "embeds": [
                {
                    "title": "Embed",
                    "type": "rich",
                    "description": "Description",
                    "color": 16711680,
                    "footer": {"text": "Footer"},
                    "image": {
                        "url": "https://example.com/image.png",
                        "width": 10,
                        "height": 20
                    },
                    "fields": [{"name": "Field", "value": "Value", "inline": true}]
                }
            ],
            "reactions": [
                {
                    "count": 2,
                    "count_details": {"burst": 0, "normal": 2},
                    "me": true,
                    "me_burst": false,
                    "emoji": {"id": null, "name": "🔥", "animated": false},
                    "burst_colors": []
                }
            ],
            "pinned": false,
            "type": 19,
            "flags": 32768,
            "message_reference": {
                "type": 0,
                "message_id": "1081000000000000006",
                "channel_id": "1081000000000000002",
                "guild_id": "1081000000000000007",
                "fail_if_not_exists": false
            },
            "referenced_message": null,
            "message_snapshots": [
                {
                    "message": {
                        "type": 0,
                        "content": "Forwarded",
                        "embeds": [],
                        "attachments": [],
                        "timestamp": "2026-01-02T03:00:00+00:00",
                        "edited_timestamp": null,
                        "flags": 0,
                        "mentions": [],
                        "mention_roles": [],
                        "stickers": [],
                        "sticker_items": [],
                        "components": []
                    }
                }
            ],
            "interaction_metadata": {
                "id": "1081000000000000008",
                "type": 2,
                "user": {
                    "id": "53908232506183680",
                    "username": "Mason",
                    "discriminator": "1337"
                },
                "authorizing_integration_owners": {"0": "1081000000000000007"},
                "original_response_message_id": "1081000000000000009"
            },
            "components": [
                {
                    "type": 1,
                    "components": [
                        {"type": 2, "style": 1, "custom_id": "click", "label": "Click"}
                    ]
                }
            ],
            "sticker_items": [
                {"id": "1081000000000000010", "name": "wave", "format_type": 1}
            ]
        }"#,
    )
    .unwrap();

    assert_eq!(message.kind, MessageType::REPLY);
    assert_eq!(message.timestamp, timestamp(1_767_323_045, 6_000_000));
    assert_eq!(message.edited_timestamp, None);
    assert!(message.flags.unwrap().contains(MessageFlags::IS_COMPONENTS_V2));

    assert_eq!(message.attachments[0].filename, "image.png");
    assert_eq!(message.attachments[0].flags.unwrap().bits(), 16);
    assert_eq!(message.embeds[0].footer.as_ref().unwrap().text, "Footer");
    assert_eq!(message.reactions.as_ref().unwrap()[0].count, 2);
    assert_eq!(message.reactions.as_ref().unwrap()[0].emoji.name.as_deref(), Some("🔥"));

    let reference = message.message_reference.unwrap();
    assert_eq!(reference.kind, Some(MessageReferenceType::DEFAULT));
    assert_eq!(reference.message_id.unwrap().get(), 1_081_000_000_000_000_006);
    assert_eq!(reference.fail_if_not_exists, Some(false));

    let snapshot = &message.message_snapshots.as_ref().unwrap()[0];
    assert_eq!(snapshot.message.content, "Forwarded");
    assert_eq!(snapshot.message.kind, MessageType::DEFAULT);
    assert_eq!(snapshot.message.flags.unwrap(), MessageFlags::NONE);

    let MessageInteractionMetadata::ApplicationCommand(metadata) =
        message.interaction_metadata.as_ref().unwrap()
    else {
        panic!("expected application command interaction metadata");
    };
    assert_eq!(metadata.kind, InteractionType::APPLICATION_COMMAND);
    assert_eq!(metadata.original_response_message_id.unwrap().get(), 1_081_000_000_000_000_009);

    let Component::ActionRow(row) = &message.components.as_ref().unwrap()[0] else {
        panic!("expected an action row");
    };
    let Component::Button(button) = &row.components[0] else {
        panic!("expected a button");
    };
    assert_eq!(button.style, ButtonStyle::PRIMARY);
    assert_eq!(button.custom_id.as_deref(), Some("click"));

    assert_eq!(message.sticker_items.as_ref().unwrap()[0].name, "wave");

    let value = serde_json::to_value(&message).unwrap();
    assert_eq!(value["id"], "1081000000000000001");
    assert_eq!(value["type"], 19);
    assert_eq!(value["edited_timestamp"], Value::Null);
    assert_eq!(value["message_snapshots"][0]["message"]["content"], "Forwarded");
    assert_eq!(value["interaction_metadata"]["type"], 2);
    assert_eq!(value["components"][0]["components"][0]["type"], 2);
    assert!(value.get("referenced_message").is_none());
}

/// Tests the message pin object and the Get Channel Pins response.
#[test]
fn message_pins_response_round_trips() {
    let pins: GetChannelPinsResponse = serde_json::from_str(
        r#"{
            "items": [
                {
                    "pinned_at": "2026-01-02T03:04:05.006000+00:00",
                    "message": {
                        "id": "1081000000000000001",
                        "channel_id": "1081000000000000002",
                        "author": {
                            "id": "1081000000000000003",
                            "username": "Cordion",
                            "discriminator": "0",
                            "bot": true
                        },
                        "content": "Pinned",
                        "timestamp": "2026-01-01T00:00:00+00:00",
                        "edited_timestamp": null,
                        "tts": false,
                        "mention_everyone": false,
                        "mentions": [],
                        "mention_roles": [],
                        "attachments": [],
                        "embeds": [],
                        "pinned": true,
                        "type": 0
                    }
                }
            ],
            "has_more": true
        }"#,
    )
    .unwrap();

    assert_eq!(pins.items.len(), 1);
    assert_eq!(pins.items[0].pinned_at, timestamp(1_767_323_045, 6_000_000));
    assert_eq!(pins.items[0].message.id.get(), 1_081_000_000_000_000_001);
    assert!(pins.items[0].message.pinned);
    assert_eq!(pins.items[0].message.guild_id, None);
    assert!(pins.has_more);

    let value = serde_json::to_value(&pins).unwrap();
    assert_eq!(value["items"][0]["pinned_at"], "2026-01-02T03:04:05.006+00:00");
    assert_eq!(value["items"][0]["message"]["id"], "1081000000000000001");
    assert_eq!(value["has_more"], true);

    let single: MessagePin = serde_json::from_str(
        r#"{
            "pinned_at": "2023-09-01T14:48:02.222000+00:00",
            "message": {
                "id": "1",
                "channel_id": "2",
                "author": {"id": "3", "username": "Mason", "discriminator": "0"},
                "content": "",
                "timestamp": "2023-09-01T14:48:02.222000+00:00",
                "edited_timestamp": null,
                "tts": false,
                "mention_everyone": false,
                "mentions": [],
                "mention_roles": [],
                "attachments": [],
                "embeds": [],
                "pinned": true,
                "type": 0
            }
        }"#,
    )
    .unwrap();

    assert_eq!(single.pinned_at, timestamp(1_693_579_682, 222_000_000));
    assert_eq!(single.message.id.get(), 1);
}

/// Tests that a game direct message without `channel_id` decodes into the SDK
/// DM message variant.
#[test]
fn webhook_event_game_direct_message_sdk_variant() {
    let payload: WebhookEventPayload = serde_json::from_str(
        r#"{
            "version": 1,
            "application_id": "1234567765431056709",
            "type": 1,
            "event": {
                "type": "GAME_DIRECT_MESSAGE_CREATE",
                "timestamp": "2025-08-20T17:01:50.099204+00:00",
                "data": {
                    "id": "1407771600643686503",
                    "type": 0,
                    "content": "cant make it in time",
                    "author": {
                        "id": "1407771600643686504",
                        "username": "Mason",
                        "discriminator": "0"
                    },
                    "flags": 0,
                    "application_id": "1234567765431056709",
                    "channel": {
                        "id": "1407771600643686505",
                        "type": 1,
                        "recipients": [
                            {"id": "1407771600643686504", "username": "Mason", "discriminator": "0"}
                        ]
                    }
                }
            }
        }"#,
    )
    .unwrap();

    let Some(event) = payload.event.as_ref() else {
        panic!("expected an event body");
    };

    let Some(WebhookEventBodyData::GameDirectMessageSdk(data)) = event.data.as_ref() else {
        panic!("expected an SDK DM message");
    };
    assert_eq!(data.id.get(), 1_407_771_600_643_686_503);
    assert_eq!(data.kind, Some(MessageType::DEFAULT));
    assert_eq!(data.content, "cant make it in time");
    assert_eq!(data.author.username, "Mason");
    assert_eq!(data.flags, MessageFlags::NONE);
    assert_eq!(data.application_id.get(), 1_234_567_765_431_056_709);
    assert_eq!(data.channel.id.get(), 1_407_771_600_643_686_505);
    assert_eq!(data.activity, None);
    assert_eq!(data.application, None);
}

/// Tests the gateway-only extra fields of `MESSAGE_CREATE`.
#[test]
fn message_create_extra_fields_decode() {
    let message: Message = serde_json::from_str(
        r#"{
            "id": "1081000000000000001",
            "channel_id": "1081000000000000002",
            "guild_id": "1081000000000000007",
            "channel_type": 0,
            "author": {
                "id": "1081000000000000003",
                "username": "Mason",
                "discriminator": "1337"
            },
            "content": "Hello",
            "timestamp": "2026-01-02T03:04:05.006000+00:00",
            "edited_timestamp": null,
            "tts": false,
            "mention_everyone": false,
            "mention_roles": [],
            "mentions": [
                {
                    "id": "1081000000000000004",
                    "username": "Nelly",
                    "discriminator": "0",
                    "member": {
                        "roles": ["1081000000000000005"],
                        "joined_at": "2021-02-12T18:25:07.972000+00:00",
                        "nick": "Nelly"
                    }
                }
            ],
            "attachments": [],
            "embeds": [],
            "pinned": false,
            "type": 0,
            "member": {
                "roles": [],
                "joined_at": "2015-04-26T06:26:56.936000+00:00",
                "deaf": false,
                "mute": false
            }
        }"#,
    )
    .unwrap();

    assert_eq!(message.guild_id.unwrap().get(), 1_081_000_000_000_000_007);
    assert_eq!(message.channel_type, Some(ChannelType::GUILD_TEXT));
    let author_member = message.member.as_ref().unwrap();
    assert_eq!(author_member.joined_at, Some(timestamp(1_430_029_616, 936_000_000)));

    let mentioned = &message.mentions[0];
    let mentioned_member = mentioned.member.as_ref().unwrap();
    assert_eq!(mentioned_member.nick.as_deref(), Some("Nelly"));
    assert_eq!(mentioned_member.roles[0].get(), 1_081_000_000_000_000_005);

    let value = serde_json::to_value(&message).unwrap();
    assert_eq!(value["guild_id"], "1081000000000000007");
    assert_eq!(value["channel_type"], 0);
    assert_eq!(value["member"]["joined_at"], "2015-04-26T06:26:56.936+00:00");
    assert_eq!(value["mentions"][0]["member"]["nick"], "Nelly");

    let round_tripped: Message =
        serde_json::from_str(&serde_json::to_string(&message).unwrap()).unwrap();

    assert_eq!(round_tripped, message);
}

/// Tests that the gateway-only message fields are absent in REST payloads.
#[test]
fn message_rest_payloads_omit_gateway_fields() {
    let message: Message = serde_json::from_str(
        r#"{
            "id": "1",
            "channel_id": "2",
            "author": {"id": "3", "username": "Mason", "discriminator": "0"},
            "content": "",
            "timestamp": "2023-09-01T14:48:02.222000+00:00",
            "edited_timestamp": null,
            "tts": false,
            "mention_everyone": false,
            "mention_roles": [],
            "mentions": [],
            "attachments": [],
            "embeds": [],
            "pinned": false,
            "type": 0
        }"#,
    )
    .unwrap();

    assert_eq!(message.guild_id, None);
    assert_eq!(message.member, None);
    assert_eq!(message.channel_type, None);
    assert!(message.mentions.is_empty());

    let value = serde_json::to_value(&message).unwrap();
    assert!(value.get("guild_id").is_none());
    assert!(value.get("member").is_none());
    assert!(value.get("channel_type").is_none());
}

/// Tests that an embed keeps unknown future fields out of the round-trip.
#[test]
fn embed_round_trips_partial_object() {
    let embed: Embed = serde_json::from_value(json!({"title": "Hello, Embed!"})).unwrap();

    assert_eq!(embed.title.as_deref(), Some("Hello, Embed!"));
    assert_eq!(embed.description, None);
    assert_eq!(serde_json::to_value(&embed).unwrap(), json!({"title": "Hello, Embed!"}));
}

/// Tests that a shared client theme keeps its documented example shape.
#[test]
fn shared_client_theme_round_trips() {
    let theme = SharedClientTheme {
        colors: vec!["5865F2".to_owned(), "7258F2".to_owned()],
        gradient_angle: 0,
        base_mix: 58,
        base_theme: Some(BaseTheme::DARK),
    };

    assert_eq!(
        serde_json::to_value(&theme).unwrap(),
        json!({
            "colors": ["5865F2", "7258F2"],
            "gradient_angle": 0,
            "base_mix": 58,
            "base_theme": 1
        })
    );
}

/// Tests that a message reference round-trips its optional forward fields.
#[test]
fn message_reference_round_trips() {
    let reference = MessageReference {
        kind: Some(MessageReferenceType::DEFAULT),
        message_id: Some(MessageId::from(334385199974967042)),
        channel_id: Some(ChannelId::from(290926798629997250)),
        guild_id: Some(GuildId::from(290926798629997250)),
        fail_if_not_exists: Some(true),
    };

    assert_eq!(
        serde_json::to_value(reference).unwrap(),
        json!({
            "type": 0,
            "message_id": "334385199974967042",
            "channel_id": "290926798629997250",
            "guild_id": "290926798629997250",
            "fail_if_not_exists": true
        })
    );
}

use cordion_model::message::{PollAnswerVoters, SearchGuildMessagesResponse};

/// Tests the poll answer voters response.
#[test]
fn poll_answer_voters_matches_documented_fields() {
    let voters: PollAnswerVoters = serde_json::from_str(
        r#"{
            "users": [
                {"id": "41771983429993000", "username": "Nelly", "discriminator": "0001"}
            ]
        }"#,
    )
    .unwrap();

    assert_eq!(voters.users.len(), 1);
    assert_eq!(voters.users[0].username, "Nelly");
    assert_eq!(serde_json::to_value(&voters).unwrap()["users"][0]["id"], "41771983429993000");
}

/// Tests the guild message search response, including the channel grouping.
#[test]
fn search_guild_messages_response_matches_documented_fields() {
    let response: SearchGuildMessagesResponse = serde_json::from_str(
        r#"{
            "doing_deep_historical_index": false,
            "documents_indexed": 100,
            "total_results": 1,
            "messages": [
                [
                    {
                        "id": "41771983429993002",
                        "channel_id": "41771983429993001",
                        "author": {"id": "41771983429993000", "username": "Nelly", "discriminator": "0001"},
                        "content": "hello",
                        "timestamp": "2023-09-01T14:48:02.222000+00:00",
                        "edited_timestamp": null,
                        "tts": false,
                        "mention_everyone": false,
                        "mentions": [],
                        "mention_roles": [],
                        "attachments": [],
                        "embeds": [],
                        "pinned": false,
                        "type": 0
                    }
                ]
            ],
            "threads": [
                {"id": "41771983429993001", "type": 0, "name": "general"}
            ],
            "members": [
                {"join_timestamp": "2023-09-01T14:48:02.222000+00:00", "flags": 0}
            ]
        }"#,
    )
    .unwrap();

    assert!(!response.doing_deep_historical_index);
    assert_eq!(response.documents_indexed, Some(100));
    assert_eq!(response.total_results, 1);
    assert_eq!(response.messages.len(), 1);
    assert_eq!(response.messages[0].len(), 1);
    assert_eq!(response.messages[0][0].content, "hello");
    assert_eq!(response.threads.as_ref().unwrap().len(), 1);
    assert_eq!(response.members.as_ref().unwrap().len(), 1);

    let value = serde_json::to_value(&response).unwrap();
    assert_eq!(value["total_results"], 1);
    assert_eq!(value["messages"][0][0]["content"], "hello");
    assert_eq!(value["threads"][0]["name"], "general");

    let minimal: SearchGuildMessagesResponse = serde_json::from_str(
        r#"{"doing_deep_historical_index": true, "total_results": 0, "messages": []}"#,
    )
    .unwrap();
    assert!(minimal.doing_deep_historical_index);
    assert!(minimal.documents_indexed.is_none());
    assert!(minimal.threads.is_none());
    assert!(minimal.members.is_none());
    let value = serde_json::to_value(&minimal).unwrap();
    assert!(value.get("documents_indexed").is_none());
    assert!(value.get("threads").is_none());
    assert!(value.get("members").is_none());
}
