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

use cordion_model::component::{Component, ComponentType};

use crate::payload::interaction::callback::{InteractionCallbackData, InteractionResponse};

/// Tests the request shapes of the modal-only components introduced with
/// components v2.
#[test]
fn modal_request_components_round_trip() {
    let response: InteractionResponse = serde_json::from_str(
        r#"{
            "type": 9,
            "data": {
                "custom_id": "onboarding_modal",
                "title": "Onboarding",
                "components": [
                    {
                        "type": 18,
                        "label": "Attachments",
                        "description": "Add a screenshot",
                        "component": {
                            "type": 19,
                            "id": 1,
                            "custom_id": "files",
                            "min_values": 1,
                            "max_values": 10,
                            "required": true,
                            "file_types": ["image", ".pdf"]
                        }
                    },
                    {
                        "type": 18,
                        "label": "Class",
                        "component": {
                            "type": 21,
                            "id": 2,
                            "custom_id": "class",
                            "options": [
                                {"value": "warrior", "label": "Warrior", "default": true},
                                {"value": "rogue", "label": "Rogue", "description": "Stealthy"}
                            ],
                            "required": true
                        }
                    },
                    {
                        "type": 18,
                        "label": "Days",
                        "component": {
                            "type": 22,
                            "id": 3,
                            "custom_id": "days",
                            "options": [
                                {"value": "mon", "label": "Monday"},
                                {"value": "tue", "label": "Tuesday"}
                            ],
                            "min_values": 1,
                            "max_values": 2,
                            "required": false
                        }
                    },
                    {
                        "type": 18,
                        "label": "Agree",
                        "component": {
                            "type": 23,
                            "id": 4,
                            "custom_id": "agree",
                            "default": true
                        }
                    }
                ]
            }
        }"#,
    )
    .unwrap();

    let Some(InteractionCallbackData::Modal { components, .. }) = &response.data else {
        panic!("expected modal callback data");
    };
    assert_eq!(components.len(), 4);

    let Component::Label(label) = &components[0] else {
        panic!("expected a label");
    };
    assert_eq!(label.label, "Attachments");
    assert_eq!(label.description.as_deref(), Some("Add a screenshot"));
    let Component::FileUpload(upload) = label.component.as_ref() else {
        panic!("expected a file upload");
    };
    assert_eq!(upload.kind, ComponentType::FILE_UPLOAD);
    assert_eq!(upload.id, Some(1));
    assert_eq!(upload.custom_id, "files");
    assert_eq!(upload.min_values, Some(1));
    assert_eq!(upload.max_values, Some(10));
    assert_eq!(upload.required, Some(true));
    assert_eq!(upload.file_types.as_ref().unwrap(), &["image", ".pdf"]);

    let Component::Label(label) = &components[1] else {
        panic!("expected a label");
    };
    let Component::RadioGroup(group) = label.component.as_ref() else {
        panic!("expected a radio group");
    };
    assert_eq!(group.kind, ComponentType::RADIO_GROUP);
    assert_eq!(group.options.len(), 2);
    assert_eq!(group.options[0].default, Some(true));
    assert_eq!(group.options[1].description.as_deref(), Some("Stealthy"));
    assert_eq!(group.required, Some(true));

    let Component::Label(label) = &components[2] else {
        panic!("expected a label");
    };
    let Component::CheckboxGroup(group) = label.component.as_ref() else {
        panic!("expected a checkbox group");
    };
    assert_eq!(group.kind, ComponentType::CHECKBOX_GROUP);
    assert_eq!(group.min_values, Some(1));
    assert_eq!(group.max_values, Some(2));
    assert_eq!(group.required, Some(false));

    let Component::Label(label) = &components[3] else {
        panic!("expected a label");
    };
    let Component::Checkbox(checkbox) = label.component.as_ref() else {
        panic!("expected a checkbox");
    };
    assert_eq!(checkbox.kind, ComponentType::CHECKBOX);
    assert_eq!(checkbox.default, Some(true));

    let value = serde_json::to_value(&response).unwrap();
    assert_eq!(value["data"]["components"][0]["component"]["type"], 19);
    assert_eq!(value["data"]["components"][0]["component"]["file_types"][1], ".pdf");
    assert_eq!(value["data"]["components"][1]["component"]["type"], 21);
    assert_eq!(
        value["data"]["components"][1]["component"]["options"][1]["description"],
        "Stealthy"
    );
    assert_eq!(value["data"]["components"][2]["component"]["type"], 22);
    assert_eq!(value["data"]["components"][2]["component"]["max_values"], 2);
    assert_eq!(value["data"]["components"][3]["component"]["type"], 23);
    assert_eq!(value["data"]["components"][3]["component"]["default"], true);
}
