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

//! The Discord webhook resource.
//!
//! See [Discord's webhook resource][resource] for details.
//!
//! [resource]: https://docs.discord.com/developers/resources/webhook

use cordion_macro::IdTarget;
use serde::{Deserialize, Serialize};

use crate::application::ApplicationId;
use crate::channel::{ChannelId, PartialChannel};
use crate::guild::GuildId;
use crate::id::{Id, Identifiable};
use crate::user::User;

/// The ID of a [`Webhook`].
pub type WebhookId = Id<Webhook>;

/// The kind of a [`Webhook`].
///
/// Unrecognized values are preserved. These values do not include outgoing
/// webhook events sent to apps by Discord. See [Discord's webhook types][types]
/// for details.
///
/// [types]: https://docs.discord.com/developers/resources/webhook#webhook-object-webhook-types
#[repr(transparent)]
#[derive(Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Debug)]
#[serde(transparent)]
pub struct WebhookType(u8);

impl WebhookType {
    /// A webhook that posts messages to a channel using a generated token.
    pub const INCOMING: Self = Self(1);

    /// An internal webhook used with Channel Following.
    pub const CHANNEL_FOLLOWER: Self = Self(2);

    /// A webhook used with interactions.
    pub const APPLICATION: Self = Self(3);
}

/// The partial guild embedded in a channel follower webhook.
///
/// Discord includes only `id`, `name`, and `icon` in the `source_guild` object.
/// The field is absent when the webhook creator has lost access to the guild
/// that contains the followed channel.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize, Debug)]
pub struct WebhookSourceGuild {
    /// The guild's ID.
    pub id: GuildId,

    /// The guild's name.
    pub name: String,

    /// The guild's icon hash, or `None` if it has no icon.
    pub icon: Option<String>,
}

/// A Discord webhook.
///
/// The field availability depends on the webhook type and on how the webhook
/// was fetched. `user` is not returned when fetching a webhook with its token;
/// `source_guild` and `source_channel` appear only for channel follower
/// webhooks; `token` is returned for incoming webhooks; and `url` is returned
/// by the webhooks `OAuth2` flow. Fields documented as nullable but not
/// optional are serialized as `null` when `None`.
///
/// See [Discord's webhook object][object] for details.
///
/// [object]: https://docs.discord.com/developers/resources/webhook#webhook-object
#[derive(Clone, PartialEq, Eq, IdTarget, Serialize, Deserialize, Debug)]
pub struct Webhook {
    /// The webhook's ID.
    pub id: WebhookId,

    /// The webhook's type, serialized as `type`.
    #[serde(rename = "type")]
    pub kind: WebhookType,

    /// The guild this webhook belongs to, if any.
    ///
    /// Discord may omit this field or send `null`; both decode as `None`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub guild_id: Option<GuildId>,

    /// The channel this webhook posts to, if any.
    ///
    /// This field is present and nullable in the webhook object; it is
    /// serialized as `null` when `None`.
    pub channel_id: Option<ChannelId>,

    /// The user who created the webhook.
    ///
    /// Not returned when getting a webhook with its token.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user: Option<User>,

    /// The default name of the webhook.
    ///
    /// This field is present and nullable in the webhook object; it is
    /// serialized as `null` when `None`.
    pub name: Option<String>,

    /// The default avatar hash of the webhook.
    ///
    /// This field is present and nullable in the webhook object; it is
    /// serialized as `null` when `None`.
    pub avatar: Option<String>,

    /// The secure token used to execute the webhook.
    ///
    /// Returned for incoming webhooks.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub token: Option<String>,

    /// The bot or `OAuth2` application that created the webhook.
    ///
    /// This field is present and nullable in the webhook object; it is
    /// serialized as `null` when `None`.
    pub application_id: Option<ApplicationId>,

    /// The guild of the channel that this webhook is following.
    ///
    /// Returned for channel follower webhooks, and absent when the webhook
    /// creator has lost access to that guild.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source_guild: Option<WebhookSourceGuild>,

    /// The channel that this webhook is following.
    ///
    /// Returned for channel follower webhooks, and absent when the webhook
    /// creator has lost access to the guild that contains the channel.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source_channel: Option<PartialChannel>,

    /// The URL used for executing the webhook.
    ///
    /// Returned by the webhooks `OAuth2` flow.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
}

impl Identifiable for Webhook {
    #[inline]
    fn id(&self) -> Id<Self> {
        self.id
    }
}
