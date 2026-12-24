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

//! The Discord guild resource.
//!
//! [`Guild`] models the full guild object returned by endpoints such as
//! `GET /guilds/{guild.id}`. Partial payloads use dedicated types:
//! [`PartialGuild`] covers `GET /users/@me/guilds`, [`InviteGuild`] covers the
//! guild embedded in an invite, and
//! [`GuildCreate`](crate::event::gateway::GuildCreate) covers the extra fields sent in
//! the `GUILD_CREATE` event. Guild previews, widgets, onboarding, and templates
//! have their own types in this module, and [`Ban`] models the objects returned
//! by the guild ban endpoints.
//!
//! See [Discord's guild resource][resource] for details.
//!
//! [resource]: https://docs.discord.com/developers/resources/guild

mod ban;
mod feature;
mod incidents_data;
mod integration;
mod invite;
mod levels;
mod member;
mod onboarding;
mod partial;
mod preview;
mod prune;
mod role;
mod scheduled_event;
mod soundboard;
mod stage_instance;
mod system_channel;
mod template;
mod welcome_screen;
mod widget;

pub use ban::{Ban, BulkGuildBanResponse};
use cordion_macro::IdTarget;
pub use feature::GuildFeature;
pub use incidents_data::IncidentsData;
pub use integration::{
    Integration, IntegrationAccount, IntegrationApplication, IntegrationExpireBehavior,
    IntegrationId, IntegrationType, PartialIntegration,
};
pub use invite::InviteGuild;
pub use levels::{
    DefaultMessageNotificationLevel, ExplicitContentFilterLevel, GuildAgeRestrictionLevel,
    MfaLevel, PremiumTier, VerificationLevel,
};
pub use member::{GuildMember, GuildMemberFlags, PartialGuildMember};
pub use onboarding::{
    GuildOnboarding, OnboardingMode, OnboardingPrompt, OnboardingPromptOption, OnboardingPromptType,
};
pub use partial::PartialGuild;
pub use preview::GuildPreview;
pub use prune::GuildPruneCount;
pub use role::GuildRoleMemberCounts;
pub use scheduled_event::{
    GuildScheduledEvent, GuildScheduledEventEntity, GuildScheduledEventEntityId,
    GuildScheduledEventEntityMetadata, GuildScheduledEventEntityType, GuildScheduledEventId,
    GuildScheduledEventPrivacyLevel, GuildScheduledEventRecurrenceFrequency,
    GuildScheduledEventRecurrenceMonth, GuildScheduledEventRecurrenceNWeekday,
    GuildScheduledEventRecurrenceRule, GuildScheduledEventRecurrenceWeekday,
    GuildScheduledEventStatus, GuildScheduledEventUser,
};
use serde::{Deserialize, Serialize};
pub use soundboard::{GuildSoundboardSoundList, SoundboardSound, SoundboardSoundId};
pub use stage_instance::{StageInstance, StageInstanceId, StagePrivacyLevel};
pub use system_channel::SystemChannelFlags;
pub use template::{
    GuildTemplate, TemplateChannel, TemplateGuild, TemplateOverwrite, TemplateRole,
};
pub use welcome_screen::{WelcomeScreen, WelcomeScreenChannel};
pub use widget::{GuildWidget, GuildWidgetMember, GuildWidgetSettings};

use crate::application::ApplicationId;
use crate::channel::{Channel, ChannelId, ThreadMember};
use crate::emoji::Emoji;
use crate::id::{Id, Identifiable};
use crate::permission::Permission;
use crate::role::Role;
use crate::sticker::Sticker;
use crate::user::User;

/// The ID of a [`Guild`].
pub type GuildId = Id<Guild>;

/// A guild (server) as returned by the Discord API.
///
/// Fields that Discord may send as `null` are represented as `Option`; required
/// nullable fields serialize as `null` when `None`, while optional fields are
/// omitted. Each field documents its availability.
#[derive(Clone, PartialEq, Eq, IdTarget, Serialize, Deserialize, Debug)]
pub struct Guild {
    /// The guild's ID.
    pub id: GuildId,

    /// The guild's name, between 2 and 100 characters.
    pub name: String,

    /// The guild's icon hash, or `None` if it has no icon.
    pub icon: Option<String>,

    /// The guild's icon hash, returned when the guild is a template.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub icon_hash: Option<String>,

    /// The guild's splash hash, or `None` if it has no splash.
    pub splash: Option<String>,

    /// The guild's discovery splash hash.
    ///
    /// Only present for guilds with the `DISCOVERABLE` feature.
    pub discovery_splash: Option<String>,

    /// Whether the requesting user owns the guild.
    ///
    /// Only present in partial guild payloads; see [`PartialGuild`].
    #[serde(skip_serializing_if = "Option::is_none")]
    pub owner: Option<bool>,

    /// The ID of the guild owner.
    pub owner_id: Id<User>,

    /// The requesting user's total permissions in the guild.
    ///
    /// This excludes channel overwrites and implicit permissions. Only present
    /// in partial guild payloads; see [`PartialGuild`].
    #[serde(skip_serializing_if = "Option::is_none")]
    pub permissions: Option<Permission>,

    /// The guild's voice region ID.
    ///
    /// Deprecated by Discord; use `channel.rtc_region` instead.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[deprecated(note = "Deprecated by Discord API. Use `channel.rtc_region` instead.")]
    pub region: Option<String>,

    /// The ID of the guild's AFK voice channel, or `None` if none is set.
    pub afk_channel_id: Option<ChannelId>,

    /// The AFK timeout in seconds.
    ///
    /// Discord accepts `60`, `300`, `900`, `1800`, and `3600`.
    pub afk_timeout: u64,

    /// Whether the guild's widget is enabled.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub widget_enabled: Option<bool>,

    /// The channel whose invite the widget uses, or `None` for no invite.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub widget_channel_id: Option<ChannelId>,

    /// The verification level required to join the guild.
    pub verification_level: VerificationLevel,

    /// The default message notification level.
    pub default_message_notifications: DefaultMessageNotificationLevel,

    /// The explicit content filter level.
    pub explicit_content_filter: ExplicitContentFilterLevel,

    /// The guild's roles.
    pub roles: Vec<Role>,

    /// The guild's custom emoji.
    pub emojis: Vec<Emoji>,

    /// Enabled guild features.
    ///
    /// Unknown feature strings are preserved by [`GuildFeature`].
    pub features: Vec<GuildFeature>,

    /// The MFA (Multi-Factor Authentication) level required for moderation
    /// actions.
    pub mfa_level: MfaLevel,

    /// The application ID of the guild creator, if the guild was bot-created.
    pub application_id: Option<ApplicationId>,

    /// The channel where guild notices such as welcome messages and boost
    /// events are posted.
    pub system_channel_id: Option<ChannelId>,

    /// Notification flags for the system channel.
    pub system_channel_flags: SystemChannelFlags,

    /// The channel where Community guilds display rules and guidelines.
    pub rules_channel_id: Option<ChannelId>,

    /// The maximum number of presences for the guild.
    ///
    /// Discord returns `null` for all but the largest guilds.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_presences: Option<u64>,

    /// The maximum number of members for the guild.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_members: Option<u64>,

    /// The guild's vanity URL code, or `None` if it has none.
    pub vanity_url_code: Option<String>,

    /// The guild's description, or `None` if it has none.
    pub description: Option<String>,

    /// The guild's banner hash, or `None` if it has no banner.
    pub banner: Option<String>,

    /// The guild's Server Boost tier.
    pub premium_tier: PremiumTier,

    /// The number of boosts the guild currently has.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub premium_subscription_count: Option<u64>,

    /// The preferred locale of a Community guild.
    ///
    /// Defaults to `"en-US"` for guilds that are not Community guilds.
    pub preferred_locale: String,

    /// The channel where Community guild administrators and moderators receive
    /// notices from Discord.
    pub public_updates_channel_id: Option<ChannelId>,

    /// The maximum number of users in a video channel.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_video_channel_users: Option<u64>,

    /// The maximum number of users in a stage video channel.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_stage_video_channel_users: Option<u64>,

    /// The approximate number of members in the guild.
    ///
    /// Returned by `GET /guilds/{guild.id}` and `GET /users/@me/guilds` when
    /// `with_counts` is enabled.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub approximate_member_count: Option<u64>,

    /// The approximate number of non-offline members in the guild.
    ///
    /// Returned by `GET /guilds/{guild.id}` and `GET /users/@me/guilds` when
    /// `with_counts` is enabled.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub approximate_presence_count: Option<u64>,

    /// The welcome screen of a Community guild.
    ///
    /// This may also appear in the guild object embedded in an invite.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub welcome_screen: Option<WelcomeScreen>,

    /// The guild's age-restriction level.
    pub nsfw_level: GuildAgeRestrictionLevel,

    /// The guild's custom stickers.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stickers: Option<Vec<Sticker>>,

    /// Whether the guild has the boost progress bar enabled.
    pub premium_progress_bar_enabled: bool,

    /// The channel where Community guild administrators and moderators receive
    /// safety alerts from Discord.
    pub safety_alerts_channel_id: Option<ChannelId>,

    /// Incident data for the guild.
    ///
    /// Discord may send `null` or omit this field; both decode as `None`.
    /// Serialization emits `null` when this is `None`.
    pub incidents_data: Option<IncidentsData>,
}

impl Identifiable for Guild {
    #[inline]
    fn id(&self) -> Id<Self> {
        self.id
    }
}

/// The response of `GET /guilds/{guild.id}/threads/active`.
///
/// See [Discord's list active guild threads endpoint][endpoint] for details.
///
/// [endpoint]: https://docs.discord.com/developers/resources/guild#list-active-guild-threads
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize, Debug)]
pub struct ListGuildThreadsResponse {
    /// The active threads in the guild.
    pub threads: Vec<Channel>,

    /// A thread member for every returned thread the current user has joined.
    pub members: Vec<ThreadMember>,
}
