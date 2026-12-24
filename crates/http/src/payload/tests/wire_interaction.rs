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

use cordion_model::interaction::InteractionCallbackType;
use cordion_model::message::MessageFlags;

use crate::payload::interaction::callback::{InteractionCallbackData, InteractionResponse};

/// Tests the three interaction callback data shapes.
#[test]
fn interaction_response_variants_match_documented_shapes() {
    let message_response: InteractionResponse = serde_json::from_str(
        r#"{
            "type": 4,
            "data": {
                "content": "Hello from Cordion",
                "flags": 64,
                "components": [
                    {
                        "type": 1,
                        "components": [
                            {"type": 2, "style": 1, "custom_id": "click", "label": "Click"}
                        ]
                    }
                ]
            }
        }"#,
    )
    .unwrap();

    assert_eq!(message_response.kind, InteractionCallbackType::CHANNEL_MESSAGE_WITH_SOURCE);
    let Some(InteractionCallbackData::Message(message)) = &message_response.data else {
        panic!("expected message callback data");
    };
    assert_eq!(message.content.as_deref(), Some("Hello from Cordion"));
    assert_eq!(message.flags.unwrap(), MessageFlags::EPHEMERAL);
    assert_eq!(message.components.as_ref().unwrap().len(), 1);

    let value = serde_json::to_value(&message_response).unwrap();
    assert_eq!(value["type"], 4);
    assert_eq!(value["data"]["content"], "Hello from Cordion");
    assert!(value["data"].get("custom_id").is_none());

    let modal_response: InteractionResponse = serde_json::from_str(
        r#"{
            "type": 9,
            "data": {
                "custom_id": "feedback_modal",
                "title": "Feedback",
                "components": [
                    {
                        "type": 18,
                        "label": "Name",
                        "component": {"type": 4, "custom_id": "name", "style": 1}
                    }
                ]
            }
        }"#,
    )
    .unwrap();

    assert_eq!(modal_response.kind, InteractionCallbackType::MODAL);
    let Some(InteractionCallbackData::Modal { custom_id, title, components }) =
        &modal_response.data
    else {
        panic!("expected modal callback data");
    };
    assert_eq!(custom_id, "feedback_modal");
    assert_eq!(title, "Feedback");
    assert_eq!(components.len(), 1);

    let autocomplete_response: InteractionResponse = serde_json::from_str(
        r#"{
            "type": 8,
            "data": {"choices": [{"name": "The Gitrog Monster", "value": "gitrog"}]}
        }"#,
    )
    .unwrap();

    assert_eq!(
        autocomplete_response.kind,
        InteractionCallbackType::APPLICATION_COMMAND_AUTOCOMPLETE_RESULT
    );
    let Some(InteractionCallbackData::Autocomplete { choices }) = &autocomplete_response.data
    else {
        panic!("expected autocomplete callback data");
    };
    assert_eq!(choices[0].name, "The Gitrog Monster");
    assert_eq!(
        choices[0].value,
        cordion_model::application_command::CommandOptionChoiceValue::String("gitrog".into())
    );
}
