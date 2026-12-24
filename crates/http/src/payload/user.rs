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

//! Payloads for user endpoints.

use std::borrow::Cow;
use std::collections::BTreeMap;

use cordion_model::user::UserId;
use serde::Serialize;

use crate::patch::Patch;

/// The body of `POST /users/@me/channels` when opening a direct message.
///
/// See [Discord's create DM endpoint][endpoint] for details.
///
/// [endpoint]: https://docs.discord.com/developers/resources/user#create-dm
#[derive(Clone, Copy, PartialEq, Eq, Serialize, Debug)]
#[cfg_attr(test, derive(serde::Deserialize))]
pub struct CreateDmPayload {
    /// The user to open a direct message with.
    pub recipient_id: UserId,
}

/// The body of `POST /users/@me/channels` when opening a group DM.
///
/// See [Discord's create group DM endpoint][endpoint] for details.
///
/// [endpoint]: https://docs.discord.com/developers/resources/user#create-group-dm
#[derive(Clone, PartialEq, Eq, Serialize, Debug)]
#[cfg_attr(test, derive(serde::Deserialize))]
pub struct CreateGroupDmPayload<'a> {
    /// The access tokens of users that granted the `gdm.join` scope.
    pub access_tokens: Cow<'a, [String]>,

    /// The nicknames to assign, keyed by user ID.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub nicks: Option<Cow<'a, BTreeMap<UserId, String>>>,
}

/// The body of `PATCH /users/@me`.
///
/// [`username`](Self::username) is omitted during serialization when `None`.
/// [`avatar`](Self::avatar) and [`banner`](Self::banner) are [`Patch`] fields
/// that accept base64-encoded image data: `Patch::Unchanged` omits the key,
/// `Patch::Null` clears it, and `Patch::Set` sets it.
///
/// See [Discord's modify current user endpoint][endpoint] for details.
///
/// [endpoint]: https://docs.discord.com/developers/resources/user#modify-current-user
#[derive(Clone, PartialEq, Eq, Serialize, Debug, Default)]
#[cfg_attr(test, derive(serde::Deserialize))]
pub struct ModifyCurrentUserPayload<'a> {
    /// The user's new username.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub username: Option<Cow<'a, str>>,

    /// Image data for the user's new avatar.
    #[serde(default, skip_serializing_if = "Patch::is_unchanged")]
    pub avatar: Patch<Cow<'a, str>>,

    /// Image data for the user's new banner.
    #[serde(default, skip_serializing_if = "Patch::is_unchanged")]
    pub banner: Patch<Cow<'a, str>>,
}
