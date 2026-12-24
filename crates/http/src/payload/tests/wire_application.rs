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

use cordion_model::application::{ApplicationEventWebhookStatus, ApplicationFlags};
use cordion_model::interaction::InteractionContextType;

use crate::patch::Patch;
use crate::payload::application::EditCurrentApplicationPayload;
use crate::payload::application_command::{
    BulkOverwriteApplicationCommand, BulkOverwriteApplicationCommandsPayload,
    CreateGlobalApplicationCommandPayload, CreateGuildApplicationCommandPayload,
    EditApplicationCommandPermissionsPayload, EditGlobalApplicationCommandPayload,
    EditGuildApplicationCommandPayload,
};

/// Tests the application command create and edit request bodies.
#[test]
fn application_command_requests_omit_response_only_fields() {
    let create: CreateGlobalApplicationCommandPayload = serde_json::from_str(
        r#"{
            "name": "blep",
            "name_localizations": {"fr": "bêler"},
            "description": "Send a random adorable animal photo",
            "description_localizations": {"fr": "Envoyer une photo d'animal"},
            "options": [
                {
                    "type": 3,
                    "name": "animal",
                    "description": "The type of animal",
                    "required": true
                }
            ],
            "default_member_permissions": "2048",
            "dm_permission": false,
            "default_permission": true,
            "integration_types": [0, 1],
            "contexts": [0, 1, 2],
            "type": 1,
            "nsfw": false,
            "handler": 1
        }"#,
    )
    .unwrap();

    assert_eq!(create.name, "blep");
    assert_eq!(create.name_localizations.get().unwrap()["fr"], "bêler");
    assert_eq!(create.default_member_permissions.get().unwrap().bits(), 2048);
    assert_eq!(create.options.as_ref().unwrap().len(), 1);
    assert_eq!(create.contexts.as_ref().unwrap()[2], InteractionContextType::PRIVATE_CHANNEL);

    let value = serde_json::to_value(&create).unwrap();
    assert_eq!(value["type"], 1);
    assert_eq!(value["handler"], 1);
    assert!(value.get("id").is_none());
    assert!(value.get("application_id").is_none());
    assert!(value.get("version").is_none());

    let edit: EditGlobalApplicationCommandPayload =
        serde_json::from_str(r#"{"description": "Updated"}"#).unwrap();
    assert_eq!(edit.description.as_deref(), Some("Updated"));
    assert!(edit.name.is_none());
    assert_eq!(
        serde_json::to_value(&edit).unwrap(),
        serde_json::json!({"description": "Updated"})
    );

    let guild_create: CreateGuildApplicationCommandPayload =
        serde_json::from_str(r#"{"name": "stats", "description": "Guild stats"}"#).unwrap();
    assert_eq!(guild_create.name, "stats");
    assert_eq!(guild_create.description.as_deref(), Some("Guild stats"));

    let guild_edit: EditGuildApplicationCommandPayload =
        serde_json::from_str(r#"{"name": "stats2"}"#).unwrap();
    assert_eq!(guild_edit.name.as_deref(), Some("stats2"));

    let commands = [BulkOverwriteApplicationCommand {
        id: None,
        name: "blep".into(),
        name_localizations: Patch::Unchanged,
        description: Some("Send a random adorable animal photo".into()),
        description_localizations: Patch::Unchanged,
        options: None,
        default_member_permissions: Patch::Unchanged,
        dm_permission: Patch::Unchanged,
        default_permission: None,
        integration_types: None,
        contexts: None,
        kind: None,
        nsfw: None,
        handler: None,
    }];
    let bulk = BulkOverwriteApplicationCommandsPayload { commands: Cow::Borrowed(&commands) };
    let value = serde_json::to_value(bulk).unwrap();
    let commands = value.as_array().unwrap();
    assert_eq!(commands[0]["name"], "blep");
    assert!(commands[0].get("id").is_none());
    assert!(commands[0].get("version").is_none());

    let decoded: BulkOverwriteApplicationCommandsPayload =
        serde_json::from_value(value.clone()).unwrap();
    assert_eq!(decoded.commands.len(), 1);
}

/// Tests the edit current application request body.
#[test]
fn edit_current_application_request_matches_documented_fields() {
    let request: EditCurrentApplicationPayload = serde_json::from_str(
        r#"{
            "custom_install_url": "https://example.com/install",
            "description": "Test app",
            "role_connections_verification_url": "https://example.com/verify",
            "install_params": {
                "scopes": ["bot", "applications.commands"],
                "permissions": "2048"
            },
            "integration_types_config": {
                "0": {
                    "oauth2_install_params": {
                        "scopes": ["bot"],
                        "permissions": "2048"
                    }
                }
            },
            "flags": 8192,
            "icon": "data:image/png;base64,BASE64",
            "cover_image": "data:image/png;base64,BASE64",
            "interactions_endpoint_url": "https://example.com/interactions",
            "tags": ["utility", "fun"],
            "event_webhooks_url": "https://example.com/events",
            "event_webhooks_status": 2,
            "event_webhooks_types": ["APPLICATION_AUTHORIZED"]
        }"#,
    )
    .unwrap();

    assert_eq!(request.custom_install_url.as_deref(), Some("https://example.com/install"));
    assert_eq!(request.description.as_deref(), Some("Test app"));
    assert_eq!(
        request.role_connections_verification_url.as_deref(),
        Some("https://example.com/verify")
    );
    assert_eq!(request.install_params.as_ref().unwrap().scopes[0], "bot");
    assert_eq!(request.integration_types_config.as_ref().unwrap().len(), 1);
    assert_eq!(request.flags, Some(ApplicationFlags::GATEWAY_PRESENCE_LIMITED));
    assert_eq!(request.tags.as_ref().unwrap().len(), 2);
    assert_eq!(request.event_webhooks_status, Some(ApplicationEventWebhookStatus::ENABLED));

    let value = serde_json::to_value(&request).unwrap();
    assert_eq!(value["flags"], 8192);
    assert_eq!(value["install_params"]["permissions"], "2048");
    assert_eq!(
        value["integration_types_config"]["0"]["oauth2_install_params"]["scopes"][0],
        "bot"
    );
    assert_eq!(value["event_webhooks_status"], 2);
    assert_eq!(value["event_webhooks_types"][0], "APPLICATION_AUTHORIZED");

    assert_eq!(
        serde_json::to_value(EditCurrentApplicationPayload {
            custom_install_url: None,
            description: None,
            role_connections_verification_url: None,
            install_params: None,
            integration_types_config: None,
            flags: None,
            icon: Patch::Unchanged,
            cover_image: Patch::Unchanged,
            interactions_endpoint_url: None,
            tags: None,
            event_webhooks_url: None,
            event_webhooks_status: None,
            event_webhooks_types: None,
        })
        .unwrap(),
        serde_json::json!({})
    );
}

/// Tests the edit application command permissions request body.
#[test]
fn edit_application_command_permissions_matches_documented_fields() {
    let request: EditApplicationCommandPermissionsPayload = serde_json::from_str(
        r#"{
            "permissions": [
                {"id": "41771983429993000", "type": 2, "permission": true},
                {"id": "41771983429993001", "type": 1, "permission": false}
            ]
        }"#,
    )
    .unwrap();

    assert_eq!(request.permissions.len(), 2);
    assert_eq!(request.permissions[0].id, 41_771_983_429_993_000);

    let value = serde_json::to_value(&request).unwrap();
    assert_eq!(value["permissions"][0]["id"], "41771983429993000");
    assert_eq!(value["permissions"][1]["type"], 1);
    assert_eq!(value["permissions"][1]["permission"], false);
}
