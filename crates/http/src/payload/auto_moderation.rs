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

//! Payloads for Auto Moderation rules.
//!
//! [`CreateAutoModerationRulePayload`] selects the trigger type and configures
//! its actions. [`ModifyAutoModerationRulePayload`] changes an existing rule
//! without changing its trigger type; use metadata appropriate to that
//! rule's existing trigger.

use std::borrow::Cow;

use cordion_model::auto_moderation::{
    AutoModerationAction, AutoModerationEventType, AutoModerationTriggerMetadata,
    AutoModerationTriggerType,
};
use cordion_model::channel::ChannelId;
use cordion_model::role::RoleId;
use serde::Serialize;

/// The body of `POST /guilds/{guild.id}/auto-moderation/rules`.
///
/// [`name`](Self::name), [`event_type`](Self::event_type),
/// [`trigger_type`](Self::trigger_type), and [`actions`](Self::actions) are
/// required by Discord. The remaining fields are optional and are omitted
/// during serialization when `None`; [`enabled`](Self::enabled) defaults to
/// `false` when omitted.
///
/// See [Discord's create auto moderation rule endpoint][endpoint] for details.
///
/// [endpoint]: https://docs.discord.com/developers/resources/auto-moderation#create-auto-moderation-rule
#[derive(Clone, PartialEq, Eq, Serialize, Debug)]
#[cfg_attr(test, derive(serde::Deserialize))]
pub struct CreateAutoModerationRulePayload<'a> {
    /// The rule's name.
    pub name: Cow<'a, str>,

    /// The event type that triggers this rule.
    pub event_type: AutoModerationEventType,

    /// The type of content that triggers this rule.
    pub trigger_type: AutoModerationTriggerType,

    /// Additional trigger metadata for this rule.
    ///
    /// Discord documents this field as optional and omittable based on
    /// [`trigger_type`](Self::trigger_type).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub trigger_metadata: Option<Cow<'a, AutoModerationTriggerMetadata>>,

    /// The actions executed when this rule triggers.
    pub actions: Cow<'a, [AutoModerationAction]>,

    /// Whether this rule is enabled.
    ///
    /// Discord documents `false` as the default when this field is omitted.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub enabled: Option<bool>,

    /// The role IDs that should not be affected by this rule, at most 20.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub exempt_roles: Option<Cow<'a, [RoleId]>>,

    /// The channel IDs that should not be affected by this rule, at most 50.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub exempt_channels: Option<Cow<'a, [ChannelId]>>,
}

/// The body of `PATCH /guilds/{guild.id}/auto-moderation/rules/{rule.id}`.
///
/// Discord documents every parameter of this endpoint as optional, so every
/// field is omitted during serialization when `None` and an omitted field
/// leaves the rule unchanged. Discord does not accept
/// [`trigger_type`](cordion_model::auto_moderation::AutoModerationRule::trigger_type) on this endpoint; a rule's
/// trigger type cannot be changed.
///
/// See [Discord's modify auto moderation rule endpoint][endpoint] for details.
///
/// [endpoint]: https://docs.discord.com/developers/resources/auto-moderation#modify-auto-moderation-rule
#[derive(Clone, PartialEq, Eq, Serialize, Debug, Default)]
#[cfg_attr(test, derive(serde::Deserialize))]
pub struct ModifyAutoModerationRulePayload<'a> {
    /// The rule's name.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<Cow<'a, str>>,

    /// The event type that triggers this rule.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub event_type: Option<AutoModerationEventType>,

    /// Additional trigger metadata for this rule.
    ///
    /// Discord documents this field as optional and omittable based on the
    /// rule's existing [`trigger_type`](cordion_model::auto_moderation::AutoModerationRule::trigger_type).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub trigger_metadata: Option<Cow<'a, AutoModerationTriggerMetadata>>,

    /// The actions executed when this rule triggers.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub actions: Option<Cow<'a, [AutoModerationAction]>>,

    /// Whether this rule is enabled.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub enabled: Option<bool>,

    /// The role IDs that should not be affected by this rule, at most 20.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub exempt_roles: Option<Cow<'a, [RoleId]>>,

    /// The channel IDs that should not be affected by this rule, at most 50.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub exempt_channels: Option<Cow<'a, [ChannelId]>>,
}
