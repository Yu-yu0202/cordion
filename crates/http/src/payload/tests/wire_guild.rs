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

use cordion_model::channel::Channel;
use cordion_model::emoji::EmojiId;
use cordion_model::guild::{
    BulkGuildBanResponse, DefaultMessageNotificationLevel, ExplicitContentFilterLevel,
    GuildFeature, GuildId, GuildPruneCount, GuildScheduledEventEntityMetadata,
    GuildScheduledEventEntityType, GuildScheduledEventId, GuildScheduledEventPrivacyLevel,
    GuildScheduledEventStatus, ListGuildThreadsResponse, OnboardingMode, SoundboardSoundId,
    StagePrivacyLevel, SystemChannelFlags, VerificationLevel,
};
use cordion_model::id::Id;
use cordion_model::permission::Permission;
use cordion_model::role::RoleColors;
use serde_json::{Value, json};

use super::{EVERYONE_ROLE, request_channel_id, request_timestamp};
use crate::patch::Patch;
use crate::payload::guild::ban::{BulkGuildBanPayload, CreateGuildBanPayload};
use crate::payload::guild::incidents_data::ModifyGuildIncidentActionsPayload;
use crate::payload::guild::member::{
    AddGuildMemberPayload, ModifyCurrentMemberPayload, ModifyGuildMemberPayload,
};
use crate::payload::guild::onboarding::ModifyGuildOnboardingPayload;
use crate::payload::guild::prune::BeginGuildPrunePayload;
use crate::payload::guild::role::{
    CreateGuildRolePayload, ModifyGuildRolePayload, ModifyGuildRolePosition,
};
use crate::payload::guild::scheduled_event::{
    CreateGuildScheduledEventPayload, ModifyGuildScheduledEventPayload,
};
use crate::payload::guild::soundboard::{
    CreateGuildSoundboardSoundPayload, ModifyGuildSoundboardSoundPayload,
    SendSoundboardSoundPayload,
};
use crate::payload::guild::stage_instance::{
    CreateStageInstancePayload, ModifyStageInstancePayload,
};
use crate::payload::guild::template::{CreateGuildTemplatePayload, ModifyGuildTemplatePayload};
use crate::payload::guild::welcome_screen::ModifyGuildWelcomeScreenPayload;
use crate::payload::guild::widget::ModifyGuildWidgetPayload;
use crate::payload::guild::{ModifyGuildChannelPosition, ModifyGuildPayload};

/// Tests guild ban, prune, and member request payloads.
#[test]
fn guild_requests_match_documented_fields() {
    let ban = CreateGuildBanPayload { delete_message_seconds: Some(604_800) };
    assert_eq!(
        serde_json::to_value(ban).unwrap(),
        serde_json::json!({"delete_message_seconds": 604800})
    );
    assert_eq!(
        serde_json::to_value(CreateGuildBanPayload { delete_message_seconds: None }).unwrap(),
        serde_json::json!({})
    );

    let bulk_ban: BulkGuildBanPayload = serde_json::from_str(
        r#"{"user_ids": ["41771983429993000"], "delete_message_seconds": 3600}"#,
    )
    .unwrap();
    assert_eq!(bulk_ban.user_ids.len(), 1);
    assert_eq!(bulk_ban.delete_message_seconds, Some(3600));

    let bulk_response: BulkGuildBanResponse = serde_json::from_str(
        r#"{
            "banned_users": ["41771983429993000"],
            "failed_users": ["41771983429993001"]
        }"#,
    )
    .unwrap();
    assert_eq!(bulk_response.banned_users.len(), 1);
    assert_eq!(bulk_response.failed_users.len(), 1);

    let counted: GuildPruneCount = serde_json::from_str(r#"{"pruned": 42}"#).unwrap();
    assert_eq!(counted.pruned, Some(42));
    let uncounted: GuildPruneCount = serde_json::from_str(r#"{"pruned": null}"#).unwrap();
    assert!(uncounted.pruned.is_none());
    assert_eq!(serde_json::to_value(uncounted).unwrap(), serde_json::json!({"pruned": null}));

    let prune: BeginGuildPrunePayload = serde_json::from_str(
        r#"{"days": 7, "compute_prune_count": true, "include_roles": ["41771983429993000"]}"#,
    )
    .unwrap();
    assert_eq!(prune.days, Some(7));
    assert_eq!(prune.include_roles.as_ref().unwrap().len(), 1);
    assert!(prune.reason.is_none());
    assert_eq!(serde_json::to_value(&prune).unwrap()["include_roles"][0], "41771983429993000");

    let add_member: AddGuildMemberPayload = serde_json::from_str(
        r#"{"access_token": "token", "nick": "Nelly", "roles": [], "mute": false, "deaf": false}"#,
    )
    .unwrap();
    assert_eq!(add_member.access_token, "token");
    assert_eq!(add_member.nick.as_deref(), Some("Nelly"));
    assert_eq!(add_member.mute, Some(false));

    let modify_member = ModifyGuildMemberPayload {
        nick: Patch::Unchanged,
        roles: Patch::Unchanged,
        mute: Patch::Unchanged,
        deaf: Patch::Unchanged,
        channel_id: Patch::Set(Id::<Channel>::new(96_008_815_106_887_111)),
        communication_disabled_until: Patch::Set(UNIX_EPOCH + Duration::from_secs(1_693_579_682)),
        flags: Patch::Unchanged,
    };
    let value = serde_json::to_value(&modify_member).unwrap();
    assert_eq!(value["channel_id"], "96008815106887111");
    assert_eq!(value["communication_disabled_until"], "2023-09-01T14:48:02+00:00");
    assert!(value.get("nick").is_none());
    assert!(value.get("flags").is_none());

    let modify_current = ModifyCurrentMemberPayload {
        nick: Patch::Set(Cow::Owned("Nelly".to_string())),
        banner: Patch::Unchanged,
        avatar: Patch::Unchanged,
        bio: Some(Cow::Owned("Bot developer".to_string())),
    };
    let value = serde_json::to_value(&modify_current).unwrap();
    assert_eq!(value["nick"], "Nelly");
    assert_eq!(value["bio"], "Bot developer");
    assert!(value.get("avatar").is_none());

    let position: ModifyGuildChannelPosition = serde_json::from_str(
        r#"{"id": "96008815106887111", "position": 3, "lock_permissions": true}"#,
    )
    .unwrap();
    assert_eq!(position.position, Patch::Set(3));
    assert_eq!(position.lock_permissions, Patch::Set(true));
    assert_eq!(position.parent_id, Patch::Unchanged);

    let threads: ListGuildThreadsResponse = serde_json::from_str(
        r#"{
            "threads": [
                {"id": "96008815106887112", "type": 11}
            ],
            "members": [
                {
                    "join_timestamp": "2023-09-01T14:48:02.222000+00:00",
                    "flags": 0
                }
            ]
        }"#,
    )
    .unwrap();
    assert_eq!(threads.threads.len(), 1);
    assert_eq!(threads.members.len(), 1);
}

/// Tests that `ModifyGuildPayload` round-trips every documented field.
#[test]
fn modify_guild_request_round_trips_every_field() {
    let request = ModifyGuildPayload {
        name: Some(Cow::Owned("Cordion Testers".to_string())),
        region: Patch::Set(Cow::Owned("us-west".to_string())),
        verification_level: Patch::Set(VerificationLevel::HIGH),
        default_message_notifications: Patch::Set(DefaultMessageNotificationLevel::ONLY_MENTIONS),
        explicit_content_filter: Patch::Set(ExplicitContentFilterLevel::ALL_MEMBERS),
        afk_channel_id: Patch::Set(request_channel_id(96_008_815_106_887_111)),
        afk_timeout: Some(300),
        icon: Patch::Set(Cow::Owned("data:image/png;base64,aW1hZ2UtZGF0YQ==".to_string())),
        splash: Patch::Set(Cow::Owned("data:image/png;base64,c3BsYXNo".to_string())),
        discovery_splash: Patch::Set(Cow::Owned("data:image/png;base64,ZGlzY292ZXJ5".to_string())),
        banner: Patch::Set(Cow::Owned("data:image/png;base64,YmFubmVy".to_string())),
        system_channel_id: Patch::Set(request_channel_id(96_008_815_106_887_112)),
        system_channel_flags: Some(SystemChannelFlags::SUPPRESS_JOIN_NOTIFICATIONS),
        rules_channel_id: Patch::Set(request_channel_id(96_008_815_106_887_113)),
        public_updates_channel_id: Patch::Set(request_channel_id(96_008_815_106_887_114)),
        preferred_locale: Patch::Set(Cow::Owned("en-US".to_string())),
        features: Some(Cow::Owned(vec![GuildFeature::ANIMATED_ICON])),
        description: Patch::Set(Cow::Owned(
            "The official place to report Cordion bugs!".to_string(),
        )),
        premium_progress_bar_enabled: Some(true),
        safety_alerts_channel_id: Patch::Set(request_channel_id(96_008_815_106_887_115)),
    };

    let value = serde_json::to_value(&request).unwrap();
    assert_eq!(value["name"], "Cordion Testers");
    assert_eq!(value["region"], "us-west");
    assert_eq!(value["verification_level"], 3);
    assert_eq!(value["default_message_notifications"], 1);
    assert_eq!(value["explicit_content_filter"], 2);
    assert_eq!(value["afk_channel_id"], "96008815106887111");
    assert_eq!(value["afk_timeout"], 300);
    assert_eq!(value["icon"], "data:image/png;base64,aW1hZ2UtZGF0YQ==");
    assert_eq!(value["splash"], "data:image/png;base64,c3BsYXNo");
    assert_eq!(value["discovery_splash"], "data:image/png;base64,ZGlzY292ZXJ5");
    assert_eq!(value["banner"], "data:image/png;base64,YmFubmVy");
    assert_eq!(value["system_channel_id"], "96008815106887112");
    assert_eq!(value["system_channel_flags"], 1);
    assert_eq!(value["rules_channel_id"], "96008815106887113");
    assert_eq!(value["public_updates_channel_id"], "96008815106887114");
    assert_eq!(value["preferred_locale"], "en-US");
    assert_eq!(value["features"], json!(["ANIMATED_ICON"]));
    assert_eq!(value["description"], "The official place to report Cordion bugs!");
    assert_eq!(value["premium_progress_bar_enabled"], true);
    assert_eq!(value["safety_alerts_channel_id"], "96008815106887115");

    let decoded: ModifyGuildPayload = serde_json::from_value(value).unwrap();
    assert_eq!(decoded, request);
}

/// Tests that `ModifyGuildPayload` omits every `None` field and decodes `{}`.
#[test]
fn modify_guild_request_omits_absent_fields() {
    let request = ModifyGuildPayload {
        name: None,
        region: Patch::Unchanged,
        verification_level: Patch::Unchanged,
        default_message_notifications: Patch::Unchanged,
        explicit_content_filter: Patch::Unchanged,
        afk_channel_id: Patch::Unchanged,
        afk_timeout: None,
        icon: Patch::Unchanged,
        splash: Patch::Unchanged,
        discovery_splash: Patch::Unchanged,
        banner: Patch::Unchanged,
        system_channel_id: Patch::Unchanged,
        system_channel_flags: None,
        rules_channel_id: Patch::Unchanged,
        public_updates_channel_id: Patch::Unchanged,
        preferred_locale: Patch::Unchanged,
        features: None,
        description: Patch::Unchanged,
        premium_progress_bar_enabled: None,
        safety_alerts_channel_id: Patch::Unchanged,
    };

    assert_eq!(serde_json::to_value(&request).unwrap(), json!({}));

    let decoded: ModifyGuildPayload = serde_json::from_str("{}").unwrap();
    assert_eq!(decoded, request);

    let cleared = ModifyGuildPayload {
        region: Patch::Null,
        description: Patch::Null,
        ..request
    };
    assert_eq!(
        serde_json::to_value(cleared).unwrap(),
        json!({"region": null, "description": null})
    );
}

/// Tests that `CreateGuildRolePayload` and `ModifyGuildRolePayload` round-trip
/// the documented role fields, including image data and role colors.
#[test]
fn guild_role_requests_round_trip_documented_fields() {
    let create = CreateGuildRolePayload {
        name: Some(Cow::Owned("new role".to_string())),
        permissions: Some(Permission::MANAGE_GUILD),
        color: Some(0x112_233),
        colors: Some(RoleColors {
            primary_color: 0x112_233,
            secondary_color: Some(0x445_566),
            tertiary_color: None,
        }),
        hoist: Some(true),
        icon: Some(Cow::Owned("data:image/png;base64,aW1hZ2UtZGF0YQ==".to_string())),
        unicode_emoji: Some(Cow::Owned("🔥".to_string())),
        mentionable: Some(true),
    };

    let value = serde_json::to_value(&create).unwrap();
    assert_eq!(value["name"], "new role");
    assert_eq!(value["permissions"], "32");
    assert_eq!(value["color"], 0x112_233);
    assert_eq!(value["colors"]["primary_color"], 0x112_233);
    assert_eq!(value["colors"]["secondary_color"], 0x445_566);
    assert_eq!(value["colors"]["tertiary_color"], Value::Null);
    assert_eq!(value["hoist"], true);
    assert_eq!(value["icon"], "data:image/png;base64,aW1hZ2UtZGF0YQ==");
    assert_eq!(value["unicode_emoji"], "🔥");
    assert_eq!(value["mentionable"], true);

    let decoded: CreateGuildRolePayload = serde_json::from_value(value).unwrap();
    assert_eq!(decoded, create);

    let empty = CreateGuildRolePayload {
        name: None,
        permissions: None,
        color: None,
        colors: None,
        hoist: None,
        icon: None,
        unicode_emoji: None,
        mentionable: None,
    };
    assert_eq!(serde_json::to_value(&empty).unwrap(), json!({}));
    assert_eq!(serde_json::from_str::<CreateGuildRolePayload>("{}").unwrap(), empty);

    let modify = ModifyGuildRolePayload {
        name: Patch::Set(Cow::Owned("renamed".to_string())),
        permissions: Patch::Set(Permission::MANAGE_GUILD),
        color: Patch::Unchanged,
        colors: Patch::Set(RoleColors {
            primary_color: 0x010_203,
            secondary_color: None,
            tertiary_color: None,
        }),
        hoist: Patch::Set(false),
        icon: Patch::Unchanged,
        unicode_emoji: Patch::Unchanged,
        mentionable: Patch::Set(false),
    };

    let value = serde_json::to_value(&modify).unwrap();
    assert_eq!(value["name"], "renamed");
    assert_eq!(value["permissions"], "32");
    assert_eq!(value["colors"]["primary_color"], 0x010_203);
    assert_eq!(value["hoist"], false);
    assert_eq!(value["mentionable"], false);
    assert!(value.get("icon").is_none());
    assert!(value.get("unicode_emoji").is_none());
    assert!(value.get("color").is_none());

    let decoded: ModifyGuildRolePayload = serde_json::from_value(value).unwrap();
    assert_eq!(decoded, modify);
}

/// Tests that `ModifyGuildRolePosition` round-trips a role ID and an optional
/// position, and that an absent position is omitted.
#[test]
fn modify_guild_role_position_round_trips_id_and_position() {
    let position: ModifyGuildRolePosition =
        serde_json::from_str(r#"{"id": "41771983429993937", "position": 3}"#).unwrap();
    assert_eq!(position.id, EVERYONE_ROLE);
    assert_eq!(position.position, Some(3));

    let value = serde_json::to_value(position).unwrap();
    assert_eq!(value, json!({"id": "41771983429993937", "position": 3}));

    let without_position = ModifyGuildRolePosition { id: EVERYONE_ROLE, position: None };
    assert_eq!(
        serde_json::to_value(without_position).unwrap(),
        json!({"id": "41771983429993937"})
    );
}

/// Tests that `ModifyGuildWidgetPayload` round-trips the guild widget settings
/// fields and omits absent ones.
#[test]
fn modify_guild_widget_request_round_trips_settings() {
    let request: ModifyGuildWidgetPayload =
        serde_json::from_str(r#"{"enabled": true, "channel_id": "41771983429993937"}"#).unwrap();
    assert_eq!(request.enabled, Some(true));
    assert_eq!(request.channel_id, Patch::Set(request_channel_id(41_771_983_429_993_937)));
    assert_eq!(
        serde_json::to_value(request).unwrap(),
        json!({"enabled": true, "channel_id": "41771983429993937"})
    );

    let empty = ModifyGuildWidgetPayload {
        enabled: None,
        channel_id: Patch::Unchanged,
    };
    assert_eq!(serde_json::to_value(empty).unwrap(), json!({}));
    assert_eq!(serde_json::from_str::<ModifyGuildWidgetPayload>("{}").unwrap(), empty);

    let cleared = ModifyGuildWidgetPayload { enabled: None, channel_id: Patch::Null };
    assert_eq!(serde_json::to_value(cleared).unwrap(), json!({"channel_id": null}));
}

/// Tests that `ModifyGuildWelcomeScreenPayload` round-trips the documented
/// welcome screen fields and omits absent ones.
#[test]
fn modify_guild_welcome_screen_request_round_trips_fields() {
    let request: ModifyGuildWelcomeScreenPayload = serde_json::from_str(
        r#"{
            "enabled": true,
            "welcome_channels": [
                {
                    "channel_id": "41771983429993937",
                    "description": "Follow for official Discord API updates",
                    "emoji_id": null,
                    "emoji_name": "📡"
                }
            ],
            "description": "Discord Developers is a place to learn about Discord's API"
        }"#,
    )
    .unwrap();

    assert_eq!(request.enabled, Patch::Set(true));
    let channels = request.welcome_channels.get().unwrap();
    assert_eq!(channels.len(), 1);
    assert_eq!(channels[0].description, "Follow for official Discord API updates");
    assert!(channels[0].emoji_id.is_none());
    assert_eq!(channels[0].emoji_name.as_deref(), Some("📡"));
    assert_eq!(
        request.description.get().map(|description| &**description),
        Some("Discord Developers is a place to learn about Discord's API")
    );

    let value = serde_json::to_value(&request).unwrap();
    assert_eq!(value["enabled"], true);
    assert_eq!(value["welcome_channels"][0]["channel_id"], "41771983429993937");
    assert_eq!(value["welcome_channels"][0]["emoji_name"], "📡");
    assert_eq!(
        value["description"],
        "Discord Developers is a place to learn about Discord's API"
    );

    let empty = ModifyGuildWelcomeScreenPayload {
        enabled: Patch::Unchanged,
        welcome_channels: Patch::Unchanged,
        description: Patch::Unchanged,
    };
    assert_eq!(serde_json::to_value(&empty).unwrap(), json!({}));
    assert_eq!(serde_json::from_str::<ModifyGuildWelcomeScreenPayload>("{}").unwrap(), empty);
}

/// Tests that `ModifyGuildOnboardingPayload` round-trips prompts, default
/// channels, the enabled flag, and the onboarding mode.
#[test]
fn modify_guild_onboarding_request_round_trips_fields() {
    let request: ModifyGuildOnboardingPayload = serde_json::from_str(
        r#"{
            "prompts": [
                {
                    "id": "1067461047608422473",
                    "type": 0,
                    "options": [
                        {
                            "id": "1067461047608422476",
                            "channel_ids": ["962007075288916001"],
                            "role_ids": [],
                            "emoji_id": "1070002302032826408",
                            "emoji_name": "chat",
                            "emoji_animated": false,
                            "title": "Chat with Friends",
                            "description": ""
                        }
                    ],
                    "title": "What do you want to do in this community?",
                    "single_select": false,
                    "required": false,
                    "in_onboarding": true
                }
            ],
            "default_channel_ids": ["998678771706110023"],
            "enabled": true,
            "mode": 1
        }"#,
    )
    .unwrap();

    let prompts = request.prompts.as_ref().unwrap();
    assert_eq!(prompts.len(), 1);
    assert_eq!(prompts[0].title, "What do you want to do in this community?");
    let options = &prompts[0].options;
    assert_eq!(options.len(), 1);
    assert_eq!(options[0].title, "Chat with Friends");
    assert_eq!(options[0].channel_ids.len(), 1);
    assert_eq!(options[0].emoji_name.as_deref(), Some("chat"));
    assert_eq!(options[0].emoji_animated, Some(false));
    assert_eq!(request.default_channel_ids.as_ref().unwrap().len(), 1);
    assert_eq!(request.enabled, Some(true));
    assert_eq!(request.mode, Some(OnboardingMode::ONBOARDING_ADVANCED));

    let value = serde_json::to_value(&request).unwrap();
    assert_eq!(value["prompts"][0]["options"][0]["title"], "Chat with Friends");
    assert_eq!(value["default_channel_ids"][0], "998678771706110023");
    assert_eq!(value["enabled"], true);
    assert_eq!(value["mode"], 1);

    let empty = ModifyGuildOnboardingPayload {
        prompts: None,
        default_channel_ids: None,
        enabled: None,
        mode: None,
    };
    assert_eq!(serde_json::to_value(&empty).unwrap(), json!({}));
    assert_eq!(serde_json::from_str::<ModifyGuildOnboardingPayload>("{}").unwrap(), empty);
}

/// Tests that `ModifyGuildIncidentActionsPayload` distinguishes omitted fields,
/// explicit `null`, and timestamps.
#[test]
fn modify_guild_incident_actions_request_distinguishes_unchanged_and_null() {
    let request = ModifyGuildIncidentActionsPayload {
        invites_disabled_until: Patch::Set(request_timestamp(1_693_579_682, 222_000_000)),
        dms_disabled_until: Patch::Null,
    };

    let value = serde_json::to_value(request).unwrap();
    assert_eq!(value["invites_disabled_until"], "2023-09-01T14:48:02.222+00:00");
    assert_eq!(value["dms_disabled_until"], Value::Null);

    let decoded: ModifyGuildIncidentActionsPayload = serde_json::from_value(value).unwrap();
    assert_eq!(decoded, request);

    let empty: ModifyGuildIncidentActionsPayload = serde_json::from_str("{}").unwrap();
    assert_eq!(empty.invites_disabled_until, Patch::Unchanged);
    assert_eq!(empty.dms_disabled_until, Patch::Unchanged);
    assert_eq!(serde_json::to_value(empty).unwrap(), json!({}));

    let disabled = ModifyGuildIncidentActionsPayload {
        invites_disabled_until: Patch::Null,
        dms_disabled_until: Patch::Null,
    };
    assert_eq!(
        serde_json::to_value(disabled).unwrap(),
        json!({"invites_disabled_until": null, "dms_disabled_until": null})
    );
}

/// Tests that the guild template request bodies round-trip their documented
/// fields and that absent fields are omitted.
#[test]
fn guild_template_requests_round_trip_fields() {
    let create = CreateGuildTemplatePayload {
        name: Cow::Owned("Friends & Family".to_string()),
        description: Some(Cow::Owned("A template for friends and family".to_string())),
    };
    let value = serde_json::to_value(&create).unwrap();
    assert_eq!(value["name"], "Friends & Family");
    assert_eq!(value["description"], "A template for friends and family");

    let decoded: CreateGuildTemplatePayload = serde_json::from_value(value).unwrap();
    assert_eq!(decoded, create);

    let without_description = CreateGuildTemplatePayload {
        name: Cow::Owned("Friends & Family".to_string()),
        description: None,
    };
    assert_eq!(
        serde_json::to_value(&without_description).unwrap(),
        json!({"name": "Friends & Family"})
    );
    assert!(
        serde_json::from_str::<CreateGuildTemplatePayload>(r#"{"name": "Friends & Family"}"#)
            .is_ok()
    );
    assert!(serde_json::from_str::<CreateGuildTemplatePayload>("{}").is_err());

    let modify = ModifyGuildTemplatePayload {
        name: Some(Cow::Owned("Renamed".to_string())),
        description: Patch::Unchanged,
    };
    assert_eq!(serde_json::to_value(&modify).unwrap(), json!({"name": "Renamed"}));
    let decoded: ModifyGuildTemplatePayload =
        serde_json::from_value(serde_json::to_value(&modify).unwrap()).unwrap();
    assert_eq!(decoded, modify);

    let cleared = ModifyGuildTemplatePayload { name: None, description: Patch::Null };
    assert_eq!(serde_json::to_value(&cleared).unwrap(), json!({"description": null}));

    let empty = ModifyGuildTemplatePayload {
        name: None,
        description: Patch::Unchanged,
    };
    assert_eq!(serde_json::to_value(&empty).unwrap(), json!({}));
    assert_eq!(serde_json::from_str::<ModifyGuildTemplatePayload>("{}").unwrap(), empty);
}

/// Tests that `CreateGuildScheduledEventPayload` round-trips every documented
/// field, including image data, entity metadata, and the end time.
#[test]
fn create_guild_scheduled_event_request_round_trips_every_field() {
    let request = CreateGuildScheduledEventPayload {
        channel_id: Some(request_channel_id(96_008_815_106_887_111)),
        entity_metadata: None,
        name: Cow::Owned("Cordion Release".to_string()),
        privacy_level: GuildScheduledEventPrivacyLevel::GUILD_ONLY,
        scheduled_start_time: request_timestamp(1_693_579_682, 0),
        scheduled_end_time: None,
        description: Some(Cow::Owned("The release of Cordion".to_string())),
        entity_type: GuildScheduledEventEntityType::VOICE,
        image: Some(Cow::Owned("data:image/png;base64,aW1hZ2UtZGF0YQ==".to_string())),
        recurrence_rule: None,
    };

    let value = serde_json::to_value(&request).unwrap();
    assert_eq!(value["channel_id"], "96008815106887111");
    assert_eq!(value["name"], "Cordion Release");
    assert_eq!(value["privacy_level"], 2);
    assert_eq!(value["scheduled_start_time"], "2023-09-01T14:48:02+00:00");
    assert_eq!(value["description"], "The release of Cordion");
    assert_eq!(value["entity_type"], 2);
    assert_eq!(value["image"], "data:image/png;base64,aW1hZ2UtZGF0YQ==");
    assert!(value.get("entity_metadata").is_none());
    assert!(value.get("scheduled_end_time").is_none());
    assert!(value.get("recurrence_rule").is_none());

    let decoded: CreateGuildScheduledEventPayload = serde_json::from_value(value).unwrap();
    assert_eq!(decoded, request);

    let external = CreateGuildScheduledEventPayload {
        channel_id: None,
        entity_metadata: Some(Cow::Owned(GuildScheduledEventEntityMetadata {
            location: Some("Discord Developers".to_string()),
        })),
        name: Cow::Owned("External Event".to_string()),
        privacy_level: GuildScheduledEventPrivacyLevel::GUILD_ONLY,
        scheduled_start_time: request_timestamp(1_693_579_682, 0),
        scheduled_end_time: Some(request_timestamp(1_693_580_000, 0)),
        description: None,
        entity_type: GuildScheduledEventEntityType::EXTERNAL,
        image: None,
        recurrence_rule: None,
    };
    let value = serde_json::to_value(&external).unwrap();
    assert_eq!(value["entity_metadata"]["location"], "Discord Developers");
    assert_eq!(value["scheduled_end_time"], "2023-09-01T14:53:20+00:00");
    assert_eq!(value["entity_type"], 3);
    let decoded: CreateGuildScheduledEventPayload = serde_json::from_value(value).unwrap();
    assert_eq!(decoded, external);

    assert!(serde_json::from_str::<CreateGuildScheduledEventPayload>(r#"{"name": "x"}"#).is_err());
    assert!(
        serde_json::from_str::<CreateGuildScheduledEventPayload>(
            r#"{"channel_id": "1", "name": "x"}"#
        )
        .is_err()
    );
}

/// Tests that `ModifyGuildScheduledEventPayload` round-trips every optional
/// field, omits absent ones, and decodes `{}`.
#[test]
fn modify_guild_scheduled_event_request_round_trips_every_field() {
    let request = ModifyGuildScheduledEventPayload {
        channel_id: Patch::Set(request_channel_id(96_008_815_106_887_111)),
        entity_metadata: Patch::Set(Cow::Owned(GuildScheduledEventEntityMetadata {
            location: Some("Discord Developers".to_string()),
        })),
        name: Some(Cow::Owned("Renamed".to_string())),
        privacy_level: Some(GuildScheduledEventPrivacyLevel::GUILD_ONLY),
        scheduled_start_time: Some(request_timestamp(1_693_579_682, 0)),
        scheduled_end_time: Some(request_timestamp(1_693_580_000, 0)),
        description: Patch::Set(Cow::Owned("Renamed description".to_string())),
        entity_type: Some(GuildScheduledEventEntityType::EXTERNAL),
        status: Some(GuildScheduledEventStatus::ACTIVE),
        image: Some(Cow::Owned("data:image/png;base64,aW1hZ2UtZGF0YQ==".to_string())),
        recurrence_rule: Patch::Unchanged,
    };

    let value = serde_json::to_value(&request).unwrap();
    assert_eq!(value["channel_id"], "96008815106887111");
    assert_eq!(value["entity_metadata"]["location"], "Discord Developers");
    assert_eq!(value["name"], "Renamed");
    assert_eq!(value["privacy_level"], 2);
    assert_eq!(value["scheduled_start_time"], "2023-09-01T14:48:02+00:00");
    assert_eq!(value["scheduled_end_time"], "2023-09-01T14:53:20+00:00");
    assert_eq!(value["description"], "Renamed description");
    assert_eq!(value["entity_type"], 3);
    assert_eq!(value["status"], 2);
    assert_eq!(value["image"], "data:image/png;base64,aW1hZ2UtZGF0YQ==");
    assert!(value.get("recurrence_rule").is_none());

    let decoded: ModifyGuildScheduledEventPayload = serde_json::from_value(value).unwrap();
    assert_eq!(decoded, request);

    let empty = ModifyGuildScheduledEventPayload {
        channel_id: Patch::Unchanged,
        entity_metadata: Patch::Unchanged,
        name: None,
        privacy_level: None,
        scheduled_start_time: None,
        scheduled_end_time: None,
        description: Patch::Unchanged,
        entity_type: None,
        status: None,
        image: None,
        recurrence_rule: Patch::Unchanged,
    };
    assert_eq!(serde_json::to_value(&empty).unwrap(), json!({}));
    assert_eq!(serde_json::from_str::<ModifyGuildScheduledEventPayload>("{}").unwrap(), empty);

    let cleared = ModifyGuildScheduledEventPayload {
        channel_id: Patch::Null,
        entity_metadata: Patch::Null,
        description: Patch::Null,
        recurrence_rule: Patch::Null,
        ..empty
    };
    assert_eq!(
        serde_json::to_value(cleared).unwrap(),
        json!({
            "channel_id": null,
            "entity_metadata": null,
            "description": null,
            "recurrence_rule": null
        })
    );
}

/// Tests that the Stage instance request bodies round-trip their documented
/// fields and that absent fields are omitted.
#[test]
fn stage_instance_requests_round_trip_fields() {
    let create = CreateStageInstancePayload {
        channel_id: request_channel_id(733_488_538_393_510_049),
        topic: Cow::Owned("Testing Testing, 123".to_string()),
        privacy_level: Some(StagePrivacyLevel::GUILD_ONLY),
        send_start_notification: Some(true),
        guild_scheduled_event_id: Some(GuildScheduledEventId::new(947_656_305_244_532_806)),
    };

    let value = serde_json::to_value(&create).unwrap();
    assert_eq!(value["channel_id"], "733488538393510049");
    assert_eq!(value["topic"], "Testing Testing, 123");
    assert_eq!(value["privacy_level"], 2);
    assert_eq!(value["send_start_notification"], true);
    assert_eq!(value["guild_scheduled_event_id"], "947656305244532806");

    let decoded: CreateStageInstancePayload = serde_json::from_value(value).unwrap();
    assert_eq!(decoded, create);

    assert!(serde_json::from_str::<CreateStageInstancePayload>(r#"{"topic": "x"}"#).is_err());
    assert!(serde_json::from_str::<CreateStageInstancePayload>(r#"{"channel_id": "1"}"#).is_err());

    let modify = ModifyStageInstancePayload {
        topic: Some(Cow::Owned("Updated topic".to_string())),
        privacy_level: Some(StagePrivacyLevel::GUILD_ONLY),
    };
    assert_eq!(
        serde_json::to_value(&modify).unwrap(),
        json!({"topic": "Updated topic", "privacy_level": 2})
    );
    let decoded: ModifyStageInstancePayload =
        serde_json::from_value(serde_json::to_value(&modify).unwrap()).unwrap();
    assert_eq!(decoded, modify);

    let empty = ModifyStageInstancePayload { topic: None, privacy_level: None };
    assert_eq!(serde_json::to_value(&empty).unwrap(), json!({}));
    assert_eq!(serde_json::from_str::<ModifyStageInstancePayload>("{}").unwrap(), empty);
}

/// Tests that the soundboard request bodies round-trip their documented fields,
/// including the base64 sound data URI and the floating-point volume.
#[test]
fn soundboard_requests_round_trip_fields() {
    let create = CreateGuildSoundboardSoundPayload {
        name: Cow::Owned("quack".to_string()),
        sound: Cow::Owned("data:audio/mpeg;base64,c291bmQtZGF0YQ==".to_string()),
        volume: Some(1.0),
        emoji_id: Some(EmojiId::new(989_193_655_938_064_464)),
        emoji_name: None,
    };

    let value = serde_json::to_value(&create).unwrap();
    assert_eq!(value["name"], "quack");
    assert_eq!(value["sound"], "data:audio/mpeg;base64,c291bmQtZGF0YQ==");
    assert_eq!(value["volume"], 1.0);
    assert_eq!(value["emoji_id"], "989193655938064464");
    assert!(value.get("emoji_name").is_none());

    let decoded: CreateGuildSoundboardSoundPayload = serde_json::from_value(value).unwrap();
    assert_eq!(decoded, create);

    let minimal = CreateGuildSoundboardSoundPayload {
        name: Cow::Owned("quack".to_string()),
        sound: Cow::Owned("data:audio/mpeg;base64,c291bmQtZGF0YQ==".to_string()),
        volume: None,
        emoji_id: None,
        emoji_name: Some(Cow::Owned("🦆".to_string())),
    };
    assert_eq!(
        serde_json::to_value(&minimal).unwrap(),
        json!({
            "name": "quack",
            "sound": "data:audio/mpeg;base64,c291bmQtZGF0YQ==",
            "emoji_name": "🦆"
        })
    );
    assert!(
        serde_json::from_str::<CreateGuildSoundboardSoundPayload>(r#"{"name": "quack"}"#).is_err()
    );

    let modify = ModifyGuildSoundboardSoundPayload {
        name: Some(Cow::Owned("Yay".to_string())),
        volume: Patch::Set(0.5),
        emoji_id: Patch::Unchanged,
        emoji_name: Patch::Unchanged,
    };
    let value = serde_json::to_value(&modify).unwrap();
    assert_eq!(value["name"], "Yay");
    assert_eq!(value["volume"], 0.5);
    assert!(value.get("emoji_id").is_none());
    let decoded: ModifyGuildSoundboardSoundPayload = serde_json::from_value(value).unwrap();
    assert_eq!(decoded, modify);

    let cleared = ModifyGuildSoundboardSoundPayload {
        name: None,
        volume: Patch::Null,
        emoji_id: Patch::Null,
        emoji_name: Patch::Null,
    };
    assert_eq!(
        serde_json::to_value(cleared).unwrap(),
        json!({"volume": null, "emoji_id": null, "emoji_name": null})
    );

    let empty = ModifyGuildSoundboardSoundPayload {
        name: None,
        volume: Patch::Unchanged,
        emoji_id: Patch::Unchanged,
        emoji_name: Patch::Unchanged,
    };
    assert_eq!(serde_json::to_value(&empty).unwrap(), json!({}));

    let send = SendSoundboardSoundPayload {
        sound_id: SoundboardSoundId::new(1_106_714_396_018_884_649),
        source_guild_id: Some(GuildId::new(613_425_648_685_547_541)),
    };
    let value = serde_json::to_value(send).unwrap();
    assert_eq!(value["sound_id"], "1106714396018884649");
    assert_eq!(value["source_guild_id"], "613425648685547541");
    let decoded: SendSoundboardSoundPayload = serde_json::from_value(value).unwrap();
    assert_eq!(decoded, send);

    let local = SendSoundboardSoundPayload {
        sound_id: SoundboardSoundId::new(1),
        source_guild_id: None,
    };
    assert_eq!(serde_json::to_value(local).unwrap(), json!({"sound_id": "1"}));
    assert!(serde_json::from_str::<SendSoundboardSoundPayload>("{}").is_err());
}
