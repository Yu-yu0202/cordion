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

//! Payloads for application settings.

use std::borrow::Cow;
use std::collections::BTreeMap;

use cordion_model::application::{
    ApplicationEventWebhookStatus, ApplicationFlags, ApplicationIntegrationType, InstallParams,
    IntegrationTypeConfig,
};
use serde::Serialize;

use crate::patch::Patch;

/// The body of `PATCH /applications/@me`.
///
/// Every field is optional. [`icon`](Self::icon) and
/// [`cover_image`](Self::cover_image) are [`Patch`] fields so they can be
/// omitted, cleared with `null`, or set; every other field is omitted during
/// serialization when `None`. Discord documents [`flags`](Self::flags) as an
/// integer bitfield that only accepts the limited intent flags, and
/// [`icon`](Self::icon) and [`cover_image`](Self::cover_image) as
/// base64-encoded image data.
///
/// See [Discord's edit current application endpoint][endpoint] for details.
///
/// [endpoint]: https://docs.discord.com/developers/resources/application#edit-current-application
#[derive(Clone, PartialEq, Eq, Serialize, Debug)]
#[cfg_attr(test, derive(serde::Deserialize))]
pub struct EditCurrentApplicationPayload<'a> {
    /// The app's default custom authorization URL, if enabled.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub custom_install_url: Option<Cow<'a, str>>,

    /// The app's description.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<Cow<'a, str>>,

    /// The app's role connection verification URL.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub role_connections_verification_url: Option<Cow<'a, str>>,

    /// Settings for the app's default in-app authorization link.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub install_params: Option<Cow<'a, InstallParams>>,

    /// Default scopes and permissions for each supported installation context.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub integration_types_config:
        Option<Cow<'a, BTreeMap<ApplicationIntegrationType, IntegrationTypeConfig>>>,

    /// The app's public flags.
    ///
    /// Discord only accepts the limited intent flags through the API.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub flags: Option<ApplicationFlags>,

    /// The app's icon as base64-encoded image data.
    #[serde(default, skip_serializing_if = "Patch::is_unchanged")]
    pub icon: Patch<Cow<'a, str>>,

    /// The app's default rich presence invite cover image as base64-encoded
    /// image data.
    #[serde(default, skip_serializing_if = "Patch::is_unchanged")]
    pub cover_image: Patch<Cow<'a, str>>,

    /// The app's interactions endpoint URL.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub interactions_endpoint_url: Option<Cow<'a, str>>,

    /// The app's tags, up to five tags of at most 20 characters each.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tags: Option<Cow<'a, [String]>>,

    /// The URL the app receives webhook events on.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub event_webhooks_url: Option<Cow<'a, str>>,

    /// Whether webhook events are enabled for the app.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub event_webhooks_status: Option<ApplicationEventWebhookStatus>,

    /// The webhook event types the app subscribes to.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub event_webhooks_types: Option<Cow<'a, [String]>>,
}
