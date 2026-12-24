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

//! Payloads for onboarding endpoints.

use std::borrow::Cow;

use cordion_model::channel::ChannelId;
use cordion_model::guild::{OnboardingMode, OnboardingPrompt};
use serde::Serialize;

/// The body of `PUT /guilds/{guild.id}/onboarding`.
///
/// Discord documents every parameter of this endpoint as optional, so every
/// field is omitted during serialization when `None` and an omitted field
/// leaves the onboarding configuration unchanged.
///
/// See [Discord's modify guild onboarding endpoint][endpoint] for details.
///
/// [endpoint]: https://docs.discord.com/developers/resources/guild#modify-guild-onboarding
#[derive(Clone, PartialEq, Eq, Serialize, Debug, Default)]
#[cfg_attr(test, derive(serde::Deserialize))]
pub struct ModifyGuildOnboardingPayload<'a> {
    /// The prompts shown during onboarding and in the customize community view.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub prompts: Option<Cow<'a, [OnboardingPrompt]>>,

    /// The channel IDs that members are opted into automatically.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub default_channel_ids: Option<Cow<'a, [ChannelId]>>,

    /// Whether onboarding is enabled in the guild.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub enabled: Option<bool>,

    /// The current onboarding mode.
    ///
    /// Discord's field table marks this as required, but its own example omits
    /// the field; unknown values are preserved.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mode: Option<OnboardingMode>,
}
