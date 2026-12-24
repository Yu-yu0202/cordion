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

//! Payloads for template endpoints.

use std::borrow::Cow;

use serde::Serialize;

use crate::patch::Patch;

/// The body of `POST /guilds/{guild.id}/templates`.
///
/// Discord documents [`name`](Self::name) as a required string and
/// [`description`](Self::description) as an optional nullable string, so an
/// absent description is omitted during serialization.
///
/// See [Discord's create guild template endpoint][endpoint] for details.
///
/// [endpoint]: https://docs.discord.com/developers/resources/guild-template#create-guild-template
#[derive(Clone, PartialEq, Eq, Serialize, Debug)]
#[cfg_attr(test, derive(serde::Deserialize))]
pub struct CreateGuildTemplatePayload<'a> {
    /// The template's name, between 1 and 100 characters.
    pub name: Cow<'a, str>,

    /// The template's description, between 0 and 120 characters.
    ///
    /// Omitted during serialization when `None`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<Cow<'a, str>>,
}

/// The body of `PATCH /guilds/{guild.id}/templates/{template.code}`.
///
/// Discord documents every parameter as optional. [`name`](Self::name) is
/// omitted during serialization when `None`, while [`description`](Self::description)
/// is a [`Patch`]: `Patch::Unchanged` omits it, `Patch::Null` clears it, and
/// `Patch::Set` sets it.
///
/// See [Discord's modify guild template endpoint][endpoint] for details.
///
/// [endpoint]: https://docs.discord.com/developers/resources/guild-template#modify-guild-template
#[derive(Clone, PartialEq, Eq, Serialize, Debug, Default)]
#[cfg_attr(test, derive(serde::Deserialize))]
pub struct ModifyGuildTemplatePayload<'a> {
    /// The template's name, between 1 and 100 characters.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<Cow<'a, str>>,

    /// The template's description, between 0 and 120 characters.
    #[serde(default, skip_serializing_if = "Patch::is_unchanged")]
    pub description: Patch<Cow<'a, str>>,
}
