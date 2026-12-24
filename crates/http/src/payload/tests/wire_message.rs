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

use cordion_model::channel::ChannelId;
use cordion_model::component::Component;
use cordion_model::guild::GuildId;
use cordion_model::message::{
    AttachmentId, BaseTheme, Embed, Message, MessageFlags, MessageId, MessageNonce,
    MessageReferenceType, PollAnswer, PollLayoutType, PollMedia,
};
use cordion_model::sticker::StickerId;
use serde_json::{Value, json};

use crate::patch::Patch;
use crate::payload::interaction::callback::{InteractionCallbackData, InteractionResponse};
use crate::payload::interaction::{CreateFollowupMessagePayload, EditFollowupMessagePayload};
use crate::payload::message::attachment::{AttachmentRequest, AttachmentRequestId};
use crate::payload::message::mentions::AllowedMentions;
use crate::payload::message::poll::PollCreatePayload;
use crate::payload::message::{
    BulkDeleteMessagesPayload, CreateMessagePayload, EditMessagePayload,
};
use crate::payload::webhook::ExecuteWebhookPayload;

/// Tests the poll object attached to a message and the poll create request
/// object used in interaction callback message data.
#[test]
fn poll_objects_distinguish_expiry_and_duration() {
    let message: Message = serde_json::from_str(
        r#"{
            "id": "1081000000000000100",
            "channel_id": "1081000000000000101",
            "author": {
                "id": "53908232506183680",
                "username": "Mason",
                "discriminator": "1337"
            },
            "content": "",
            "timestamp": "2026-02-01T00:00:00+00:00",
            "edited_timestamp": null,
            "tts": false,
            "mention_everyone": false,
            "mentions": [],
            "mention_roles": [],
            "attachments": [],
            "embeds": [],
            "pinned": false,
            "type": 0,
            "poll": {
                "question": {"text": "Which option?"},
                "answers": [
                    {
                        "answer_id": 1,
                        "poll_media": {"text": "A", "emoji": {"id": null, "name": "🅰️"}}
                    },
                    {"answer_id": 2, "poll_media": {"text": "B"}}
                ],
                "expiry": null,
                "allow_multiselect": false,
                "layout_type": 1,
                "results": {
                    "is_finalized": true,
                    "answer_counts": [
                        {"id": 1, "count": 3, "me_voted": true},
                        {"id": 2, "count": 0, "me_voted": false}
                    ]
                }
            }
        }"#,
    )
    .unwrap();

    let poll = message.poll.as_ref().unwrap();
    assert_eq!(poll.question.text.as_deref(), Some("Which option?"));
    assert_eq!(poll.expiry, None);
    assert_eq!(poll.layout_type, PollLayoutType::DEFAULT);
    assert_eq!(poll.answers[0].answer_id, Some(1));
    assert_eq!(poll.answers[0].poll_media.emoji.as_ref().unwrap().name.as_deref(), Some("🅰️"));
    let results = poll.results.as_ref().unwrap();
    assert!(results.is_finalized);
    assert_eq!(results.answer_counts[0].count, 3);
    assert!(results.answer_counts[0].me_voted);

    let value = serde_json::to_value(&message).unwrap();
    assert_eq!(value["poll"]["expiry"], Value::Null);
    assert_eq!(value["poll"]["answers"][0]["answer_id"], 1);
    assert_eq!(value["poll"]["results"]["answer_counts"][0]["count"], 3);

    let response: InteractionResponse = serde_json::from_str(
        r#"{
            "type": 4,
            "data": {
                "poll": {
                    "question": {"text": "Lunch?"},
                    "answers": [
                        {"poll_media": {"text": "Pizza"}},
                        {"poll_media": {"text": "Sushi"}}
                    ],
                    "duration": 48,
                    "allow_multiselect": true,
                    "layout_type": 1
                }
            }
        }"#,
    )
    .unwrap();

    let Some(InteractionCallbackData::Message(message)) = &response.data else {
        panic!("expected message callback data");
    };
    let poll = message.poll.as_ref().unwrap();
    assert_eq!(poll.duration, Some(48));
    assert_eq!(poll.allow_multiselect, Some(true));
    assert_eq!(poll.layout_type, Some(PollLayoutType::DEFAULT));
    assert_eq!(poll.answers[0].answer_id, None);

    let value = serde_json::to_value(&response).unwrap();
    assert_eq!(value["data"]["poll"]["duration"], 48);
    assert_eq!(value["data"]["poll"]["layout_type"], 1);
    assert!(value["data"]["poll"].get("expiry").is_none());
    assert!(value["data"]["poll"]["answers"][0].get("answer_id").is_none());
}

/// Tests the documented create message example body.
#[test]
fn create_message_request_matches_documented_example() {
    let embed = json!({"title": "Hello, Embed!", "description": "This is an embedded message."});
    let embeds: [Embed; 1] = [serde_json::from_value(embed.clone()).unwrap()];
    let content = String::from("Hello, World!");
    let mut request: CreateMessagePayload = serde_json::from_str("{}").unwrap();
    request.content = Some(Cow::Borrowed(&content));
    request.tts = Some(false);
    request.embeds = Some(Cow::Borrowed(&embeds));

    let payload = json!({
        "content": "Hello, World!",
        "tts": false,
        "embeds": [embed]
    });
    assert_eq!(serde_json::to_value(&request).unwrap(), payload);
}

/// Tests that every field of a create message request round-trips.
#[test]
fn create_message_request_round_trips() {
    let payload = json!({
        "content": "Hello, World!",
        "nonce": 12345,
        "tts": false,
        "embeds": [
            {"title": "Hello, Embed!", "description": "This is an embedded message."}
        ],
        "allowed_mentions": {"parse": []},
        "message_reference": {
            "type": 0,
            "message_id": "334385199974967042",
            "channel_id": "290926798629997250",
            "guild_id": "290926798629997250",
            "fail_if_not_exists": true
        },
        "components": [
            {
                "type": 1,
                "components": [
                    {"type": 2, "style": 1, "custom_id": "click", "label": "Click"}
                ]
            }
        ],
        "sticker_ids": ["41771983423143940"],
        "attachments": [{"id": "41771983423143941", "description": "kept"}],
        "flags": 4096,
        "enforce_nonce": true,
        "poll": {
            "question": {"text": "What is your favorite bug?"},
            "answers": [
                {"poll_media": {"text": "Ant"}},
                {"poll_media": {"text": "Bee"}}
            ],
            "duration": 24,
            "allow_multiselect": false,
            "layout_type": 1
        },
        "shared_client_theme": {
            "colors": ["5865F2", "7258F2"],
            "gradient_angle": 0,
            "base_mix": 58,
            "base_theme": 1
        }
    });

    let request: CreateMessagePayload = serde_json::from_value(payload.clone()).unwrap();

    assert_eq!(request.nonce, Some(MessageNonce::Integer(12345)));
    assert_eq!(request.flags, Some(MessageFlags::SUPPRESS_NOTIFICATIONS));
    assert_eq!(request.enforce_nonce, Some(true));

    let allowed_mentions = request.allowed_mentions.as_ref().unwrap();
    assert_eq!(allowed_mentions.parse.as_deref(), Some([].as_slice()));

    let reference = request.message_reference.as_ref().unwrap();
    assert_eq!(reference.kind, Some(MessageReferenceType::DEFAULT));
    assert_eq!(reference.message_id, Some(MessageId::from(334385199974967042)));
    assert_eq!(reference.channel_id, Some(ChannelId::from(290926798629997250)));
    assert_eq!(reference.guild_id, Some(GuildId::from(290926798629997250)));
    assert_eq!(reference.fail_if_not_exists, Some(true));

    let components = request.components.as_ref().unwrap();
    assert_eq!(components.len(), 1);
    assert!(matches!(components[0], Component::ActionRow(_)));

    let sticker_ids = request.sticker_ids.as_ref().unwrap();
    assert_eq!(sticker_ids.len(), 1);
    assert_eq!(sticker_ids[0], StickerId::from(41771983423143940));

    let attachments = request.attachments.as_ref().unwrap();
    assert_eq!(attachments.len(), 1);
    assert_eq!(
        attachments[0].id,
        AttachmentRequestId::Snowflake(AttachmentId::from(41771983423143941))
    );
    assert_eq!(attachments[0].description.as_deref(), Some("kept"));

    let poll = request.poll.as_ref().unwrap();
    assert_eq!(
        poll.question.as_ref(),
        &PollMedia {
            text: Some("What is your favorite bug?".to_owned()),
            emoji: None
        }
    );
    assert_eq!(poll.answers.len(), 2);
    assert_eq!(
        poll.answers[1],
        PollAnswer {
            answer_id: None,
            poll_media: PollMedia {
                text: Some("Bee".to_owned()),
                emoji: None
            }
        }
    );
    assert_eq!(poll.duration, Some(24));
    assert_eq!(poll.allow_multiselect, Some(false));
    assert_eq!(poll.layout_type, Some(PollLayoutType::DEFAULT));

    let theme = request.shared_client_theme.as_ref().unwrap();
    assert_eq!(theme.colors, vec!["5865F2".to_owned(), "7258F2".to_owned()]);
    assert_eq!(theme.gradient_angle, 0);
    assert_eq!(theme.base_mix, 58);
    assert_eq!(theme.base_theme, Some(BaseTheme::DARK));

    assert_eq!(serde_json::to_value(&request).unwrap(), payload);
}

/// Tests that a create message request with no fields sends an empty body.
#[test]
fn create_message_request_serializes_empty_body() {
    let request: CreateMessagePayload = serde_json::from_value(json!({})).unwrap();

    assert_eq!(request.content, None);
    assert_eq!(serde_json::to_value(&request).unwrap(), json!({}));
}

/// Tests that the edit message request distinguishes explicit `null`, values,
/// and empty lists.
#[test]
fn edit_message_request_round_trips() {
    let payload = json!({
        "content": null,
        "embeds": [],
        "flags": 4,
        "allowed_mentions": {"parse": []},
        "components": [],
        "attachments": [{"id": "41771983423143941", "description": "kept"}]
    });

    let request: EditMessagePayload = serde_json::from_value(payload.clone()).unwrap();

    assert_eq!(request.content, Patch::Null);
    assert!(request.embeds.get().unwrap().is_empty());
    assert_eq!(request.flags, Patch::Set(MessageFlags::SUPPRESS_EMBEDS));

    let allowed_mentions = request.allowed_mentions.get().unwrap();
    assert_eq!(allowed_mentions.parse.as_deref(), Some([].as_slice()));

    assert!(request.components.get().unwrap().is_empty());

    let attachments = request.attachments.get().unwrap();
    assert_eq!(attachments.len(), 1);
    assert_eq!(
        attachments[0].id,
        AttachmentRequestId::Snowflake(AttachmentId::from(41771983423143941))
    );
    assert_eq!(attachments[0].description.as_deref(), Some("kept"));

    assert_eq!(serde_json::to_value(&request).unwrap(), payload);
}

/// Tests that an edit message request without fields omits every key.
#[test]
fn edit_message_request_omits_unchanged_fields() {
    let request: EditMessagePayload = serde_json::from_value(json!({})).unwrap();

    assert!(request.content.is_unchanged());
    assert!(request.embeds.is_unchanged());
    assert!(request.flags.is_unchanged());
    assert!(request.allowed_mentions.is_unchanged());
    assert!(request.components.is_unchanged());
    assert!(request.attachments.is_unchanged());
    assert_eq!(serde_json::to_value(&request).unwrap(), json!({}));
}

/// Tests the bulk delete message request body.
#[test]
fn bulk_delete_messages_request_round_trips() {
    let payload = json!({"messages": ["334385199974967042", "334385199974967043"]});

    let request: BulkDeleteMessagesPayload = serde_json::from_value(payload.clone()).unwrap();

    assert_eq!(request.messages.len(), 2);
    assert_eq!(request.messages[0], MessageId::from(334385199974967042));
    assert_eq!(request.messages[1], MessageId::from(334385199974967043));
    assert_eq!(serde_json::to_value(&request).unwrap(), payload);

    assert!(serde_json::from_str::<BulkDeleteMessagesPayload>("{}").is_err());
}

/// Tests that an allowed mentions object suppresses mentions with an empty
/// parse list.
#[test]
fn allowed_mentions_suppresses_mentions_with_empty_parse_list() {
    let mentions: AllowedMentions = serde_json::from_value(json!({"parse": []})).unwrap();

    assert_eq!(mentions.parse.as_deref(), Some([].as_slice()));
    assert_eq!(mentions.roles, None);
    assert_eq!(serde_json::to_value(&mentions).unwrap(), json!({"parse": []}));
}

/// Tests that a poll create request keeps its request-only fields.
#[test]
fn poll_create_request_round_trips() {
    let poll = PollCreatePayload {
        question: Cow::Owned(PollMedia {
            text: Some("What is your favorite bug?".to_owned()),
            emoji: None,
        }),
        answers: Cow::Owned(vec![
            PollAnswer {
                answer_id: None,
                poll_media: PollMedia {
                    text: Some("Ant".to_owned()),
                    emoji: None,
                },
            },
            PollAnswer {
                answer_id: None,
                poll_media: PollMedia {
                    text: Some("Bee".to_owned()),
                    emoji: None,
                },
            },
        ]),
        duration: Some(24),
        allow_multiselect: Some(false),
        layout_type: Some(PollLayoutType::DEFAULT),
    };

    assert_eq!(
        serde_json::to_value(&poll).unwrap(),
        json!({
            "question": {"text": "What is your favorite bug?"},
            "answers": [
                {"poll_media": {"text": "Ant"}},
                {"poll_media": {"text": "Bee"}}
            ],
            "duration": 24,
            "allow_multiselect": false,
            "layout_type": 1
        })
    );
}

/// Tests that an attachment request models both snowflake and upload index IDs.
#[test]
fn attachment_request_round_trips() {
    let attachment = AttachmentRequest {
        id: AttachmentRequestId::Index(0),
        filename: Some(Cow::Owned("file.png".to_owned())),
        title: None,
        description: None,
        duration_secs: None,
        waveform: None,
        is_spoiler: Some(false),
    };

    assert_eq!(
        serde_json::to_value(&attachment).unwrap(),
        json!({"id": 0, "filename": "file.png", "is_spoiler": false})
    );
}

/// Tests the execute webhook body with poll, attachments, and forum thread
/// fields.
#[test]
fn execute_webhook_request_matches_documented_fields() {
    let request: ExecuteWebhookPayload = serde_json::from_str(
        r#"{
            "content": "hello",
            "username": "Spooky",
            "avatar_url": "https://example.com/avatar.png",
            "tts": false,
            "embeds": [],
            "allowed_mentions": {"parse": ["users"]},
            "components": [],
            "attachments": [{"id": 0, "filename": "file.png"}],
            "flags": 4,
            "thread_name": "New thread",
            "applied_tags": ["41771983423143937"],
            "poll": {
                "question": {"text": "Best pet?"},
                "answers": [{"poll_media": {"text": "Cat"}}],
                "duration": 24,
                "allow_multiselect": true,
                "layout_type": 1
            }
        }"#,
    )
    .unwrap();

    assert_eq!(request.content.as_deref(), Some("hello"));
    assert_eq!(request.username.as_deref(), Some("Spooky"));
    assert_eq!(request.avatar_url.as_deref(), Some("https://example.com/avatar.png"));
    assert_eq!(request.tts, Some(false));
    assert_eq!(request.embeds.as_ref().unwrap().len(), 0);
    assert_eq!(request.attachments.as_ref().unwrap().len(), 1);
    assert_eq!(request.flags.unwrap().bits(), 4);
    assert_eq!(request.thread_name.as_deref(), Some("New thread"));
    assert_eq!(request.applied_tags.as_ref().unwrap().len(), 1);
    assert_eq!(
        request.poll.as_ref().unwrap().question.as_ref(),
        &PollMedia {
            text: Some("Best pet?".to_string()),
            emoji: None,
        }
    );
    assert_eq!(request.poll.as_ref().unwrap().duration, Some(24));
    assert_eq!(request.poll.as_ref().unwrap().layout_type, Some(PollLayoutType::DEFAULT));

    let value = serde_json::to_value(&request).unwrap();
    assert_eq!(value["content"], "hello");
    assert_eq!(value["attachments"][0]["id"], 0);
    assert_eq!(value["applied_tags"][0], "41771983423143937");
    assert_eq!(value["poll"]["answers"][0]["poll_media"]["text"], "Cat");
    assert_eq!(value["poll"]["layout_type"], 1);

    assert_eq!(
        serde_json::to_value(ExecuteWebhookPayload::default()).unwrap(),
        serde_json::json!({})
    );
}

/// Tests the interaction followup request bodies.
#[test]
fn interaction_followup_requests_match_documented_fields() {
    let create: CreateFollowupMessagePayload = serde_json::from_str(
        r#"{
            "content": "followup",
            "tts": false,
            "embeds": [],
            "allowed_mentions": {"parse": []},
            "components": [],
            "attachments": [{"id": 0, "filename": "chart.png"}],
            "flags": 64,
            "thread_name": "Thread",
            "applied_tags": ["41771983423143937"],
            "poll": {
                "question": {"text": "Pick one"},
                "answers": [{"poll_media": {"text": "A"}}],
                "duration": 1
            }
        }"#,
    )
    .unwrap();

    assert_eq!(create.content.as_deref(), Some("followup"));
    assert_eq!(create.flags.unwrap().bits(), 64);
    assert_eq!(create.attachments.as_ref().unwrap()[0].filename.as_deref(), Some("chart.png"));
    assert_eq!(create.poll.as_ref().unwrap().answers[0].poll_media.text.as_deref(), Some("A"));

    let value = serde_json::to_value(&create).unwrap();
    assert_eq!(value["content"], "followup");
    assert_eq!(value["attachments"][0]["id"], 0);
    assert_eq!(value["poll"]["duration"], 1);

    assert_eq!(
        serde_json::to_value(CreateFollowupMessagePayload {
            content: None,
            tts: None,
            embeds: None,
            allowed_mentions: None,
            components: None,
            attachments: None,
            flags: None,
            thread_name: None,
            applied_tags: None,
            poll: None,
        })
        .unwrap(),
        serde_json::json!({})
    );

    let edit: EditFollowupMessagePayload =
        serde_json::from_str(r#"{"content": "edited", "components": []}"#).unwrap();
    assert_eq!(edit.content.get().map(|content| &**content), Some("edited"));
    assert!(edit.flags.is_unchanged());
    assert_eq!(
        serde_json::to_value(&edit).unwrap(),
        serde_json::json!({"content": "edited", "components": []})
    );

    let poll = PollCreatePayload {
        question: Cow::Owned(PollMedia {
            text: Some("Pick one".to_string()),
            emoji: None,
        }),
        answers: Cow::Owned(vec![PollAnswer {
            answer_id: Some(1),
            poll_media: PollMedia { text: Some("A".to_string()), emoji: None },
        }]),
        duration: Some(1),
        allow_multiselect: None,
        layout_type: None,
    };
    assert_eq!(serde_json::to_value(&poll).unwrap()["answers"][0]["answer_id"], 1);
    let _ = UNIX_EPOCH + Duration::from_secs(0);
}
