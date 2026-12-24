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

//! Wire-format tests for the `OAuth2` authorization information response.

#![allow(clippy::unwrap_used)]

use std::time::{Duration, UNIX_EPOCH};

use cordion_model::id::Identifiable;
use cordion_model::oauth2::{AuthorizationApplication, CurrentAuthorizationInformation};

/// Tests the authorization information example from Discord's documentation.
#[test]
fn current_authorization_information_matches_discord_example() {
    let information: CurrentAuthorizationInformation = serde_json::from_str(
        r#"{
            "application": {
                "id": "159799960412356608",
                "name": "AIRHORN SOLUTIONS",
                "icon": "f03590d3eb764081d154a66340ea7d6d",
                "description": "",
                "hook": true,
                "bot_public": true,
                "bot_require_code_grant": false,
                "verify_key": "c8cde6a3c8c6e49d86af3191287b3ce255872be1fff6dc285bdb420c06a2c3c8"
            },
            "scopes": ["guilds.join", "identify"],
            "expires": "2021-01-23T02:33:17.017000+00:00",
            "user": {
                "id": "268473310986240001",
                "username": "discord",
                "avatar": "f749bb0cbeeb26ef21eca719337d20f1",
                "discriminator": "0",
                "global_name": "Discord",
                "public_flags": 131072
            }
        }"#,
    )
    .unwrap();

    assert_eq!(information.application.id.get(), 159_799_960_412_356_608);
    assert_eq!(information.application.name, "AIRHORN SOLUTIONS");
    assert_eq!(
        information.application.icon.as_deref(),
        Some("f03590d3eb764081d154a66340ea7d6d")
    );
    assert_eq!(information.application.hook, Some(true));
    assert_eq!(information.application.bot_public, Some(true));
    assert_eq!(information.application.bot_require_code_grant, Some(false));
    assert!(information.application.verify_key.is_some());
    assert_eq!(information.scopes, vec!["guilds.join", "identify"]);
    assert_eq!(information.expires, UNIX_EPOCH + Duration::new(1_611_369_197, 17_000_000));

    let user = information.user.as_ref().unwrap();
    assert_eq!(user.id.get(), 268_473_310_986_240_001);
    assert_eq!(user.username, "discord");

    let value = serde_json::to_value(&information).unwrap();
    assert_eq!(value["application"]["id"], "159799960412356608");
    assert_eq!(value["scopes"][1], "identify");
    assert_eq!(value["expires"], "2021-01-23T02:33:17.017+00:00");
    assert_eq!(value["user"]["username"], "discord");
}

/// Tests that the user field is omitted when the `identify` scope was not
/// granted, and that the partial application round-trips.
#[test]
fn current_authorization_information_omits_absent_user() {
    let information: CurrentAuthorizationInformation = serde_json::from_str(
        r#"{
            "application": {
                "id": "159799960412356608",
                "name": "AIRHORN SOLUTIONS",
                "icon": null,
                "description": "",
                "hook": true,
                "bot_public": true,
                "bot_require_code_grant": false,
                "verify_key": "key"
            },
            "scopes": ["guilds.join"],
            "expires": "2021-01-23T02:33:17.017000+00:00"
        }"#,
    )
    .unwrap();

    assert!(information.user.is_none());
    assert!(information.application.icon.is_none());

    let value = serde_json::to_value(&information).unwrap();
    assert!(value.get("user").is_none());
    assert!(value["application"]["icon"].is_null());

    let decoded: CurrentAuthorizationInformation = serde_json::from_value(value).unwrap();
    assert_eq!(decoded, information);
}

/// Tests that an unknown application field is ignored during deserialization.
#[test]
fn authorization_application_ignores_unmodeled_fields() {
    let application: AuthorizationApplication = serde_json::from_str(
        r#"{
            "id": "159799960412356608",
            "name": "AIRHORN SOLUTIONS",
            "icon": null,
            "description": "",
            "hook": true,
            "bot_public": true,
            "bot_require_code_grant": false,
            "verify_key": "key",
            "unmodeled": true
        }"#,
    )
    .unwrap();

    assert_eq!(application.id().get(), 159_799_960_412_356_608);
}
