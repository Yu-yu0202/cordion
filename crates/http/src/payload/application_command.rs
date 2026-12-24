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

//! Payloads for application command registration and permissions.
//!
//! Choose a global or guild body to match the command's scope. Global
//! registration accepts fields such as `integration_types` and `contexts`
//! that the guild-specific bodies do not expose. Creating a command can
//! overwrite an existing command of the same name in the target scope.
//! Editing targets a command by ID, and
//! [`BulkOverwriteApplicationCommandsPayload`] replaces the entire list for
//! one scope. The returned command objects live in
//! [`cordion_model::application_command`].

use std::borrow::Cow;

use cordion_model::application::ApplicationIntegrationType;
use cordion_model::application_command::{
    ApplicationCommandHandler, ApplicationCommandId, ApplicationCommandOption,
    ApplicationCommandPermissions, ApplicationCommandType, Localizations,
};
use cordion_model::interaction::InteractionContextType;
use cordion_model::permission::Permission;
use serde::Serialize;

use crate::patch::Patch;

/// The body of `PUT /applications/{application.id}/guilds/{guild.id}/commands/{command.id}/permissions`.
///
/// The endpoint replaces the command's permissions with the list in this body,
/// so every permission the command should keep has to be sent. Discord
/// requires a user-authorized Bearer token with the
/// `applications.commands.permissions.update` scope for this operation.
/// This is separate from setting default member permissions on a command.
/// See [Discord's edit application command permissions endpoint][endpoint] for
/// details.
///
/// [endpoint]: https://docs.discord.com/developers/interactions/application-commands#edit-application-command-permissions
#[derive(Clone, PartialEq, Eq, Serialize, Debug)]
#[cfg_attr(test, derive(serde::Deserialize))]
pub struct EditApplicationCommandPermissionsPayload<'a> {
    /// The permissions to set for the command, up to 100 overwrites.
    pub permissions: Cow<'a, [ApplicationCommandPermissions]>,
}

/// The body of `POST /applications/{application.id}/commands`.
///
/// Creates or overwrites a global command. Discord documents this body without
/// `id`, `application_id`, or `version`, which the returned
/// [`ApplicationCommand`](cordion_model::application_command::ApplicationCommand) carries. `name` is the only
/// required field; every other field is optional and is omitted during
/// serialization when `None`.
///
/// Discord documents [`name_localizations`](Self::name_localizations),
/// [`description_localizations`](Self::description_localizations),
/// [`default_member_permissions`](Self::default_member_permissions), and
/// [`dm_permission`](Self::dm_permission) as nullable. Those fields are
/// [`Patch`] values so they can be omitted, explicitly set to `null`, or set.
///
/// See [Discord's create global application command endpoint][endpoint] for
/// details.
///
/// [endpoint]: https://docs.discord.com/developers/interactions/application-commands#create-global-application-command
#[derive(Clone, PartialEq, Serialize, Debug)]
#[cfg_attr(test, derive(serde::Deserialize))]
pub struct CreateGlobalApplicationCommandPayload<'a> {
    /// The command's name, between 1 and 32 characters.
    pub name: Cow<'a, str>,

    /// Localized variants of [`name`](Self::name).
    #[serde(default, skip_serializing_if = "Patch::is_unchanged")]
    pub name_localizations: Patch<Cow<'a, Localizations>>,

    /// The command's description, between 1 and 100 characters.
    ///
    /// Discord rejects this field for [`USER`](ApplicationCommandType::USER) and
    /// [`MESSAGE`](ApplicationCommandType::MESSAGE) commands.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<Cow<'a, str>>,

    /// Localized variants of [`description`](Self::description).
    #[serde(default, skip_serializing_if = "Patch::is_unchanged")]
    pub description_localizations: Patch<Cow<'a, Localizations>>,

    /// The command's parameters, up to 25.
    ///
    /// Only [`CHAT_INPUT`](ApplicationCommandType::CHAT_INPUT) commands can
    /// define options.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub options: Option<Cow<'a, [ApplicationCommandOption]>>,

    /// The default permissions a member must have to use the command.
    #[serde(default, skip_serializing_if = "Patch::is_unchanged")]
    pub default_member_permissions: Patch<Permission>,

    /// Whether the command is available in DMs with the application.
    ///
    /// Deprecated by Discord in favor of [`contexts`](Self::contexts). This
    /// only applies to globally-scoped commands.
    #[serde(default, skip_serializing_if = "Patch::is_unchanged")]
    pub dm_permission: Patch<bool>,

    /// Whether the command is enabled by default when the application is added
    /// to a guild.
    ///
    /// Discord replaced this field with
    /// [`default_member_permissions`](Self::default_member_permissions).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub default_permission: Option<bool>,

    /// The installation contexts where the command is available.
    ///
    /// This only applies to globally-scoped commands.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub integration_types: Option<Cow<'a, [ApplicationIntegrationType]>>,

    /// The interaction contexts where the command can be used.
    ///
    /// This only applies to globally-scoped commands.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub contexts: Option<Cow<'a, [InteractionContextType]>>,

    /// The command's type, serialized as `type`.
    ///
    /// Discord defaults this to [`ApplicationCommandType::CHAT_INPUT`].
    #[serde(rename = "type", default, skip_serializing_if = "Option::is_none")]
    pub kind: Option<ApplicationCommandType>,

    /// Whether the command is age-restricted.
    ///
    /// Discord defaults this to `false`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub nsfw: Option<bool>,

    /// How an entry point command is handled.
    ///
    /// This only applies to
    /// [`PRIMARY_ENTRY_POINT`](ApplicationCommandType::PRIMARY_ENTRY_POINT)
    /// commands for applications with the `EMBEDDED` flag.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub handler: Option<ApplicationCommandHandler>,
}

/// The body of `PATCH /applications/{application.id}/commands/{command.id}`.
///
/// Edits a global command. Discord documents every parameter as optional, and
/// each provided field replaces the command's stored value entirely. Nullable
/// fields use [`Patch`]: `Patch::Unchanged` omits the key and leaves the stored
/// value, `Patch::Null` sends `null`, and `Patch::Set` sets the value.
///
/// See [Discord's edit global application command endpoint][endpoint] for
/// details.
///
/// [endpoint]: https://docs.discord.com/developers/interactions/application-commands#edit-global-application-command
#[derive(Clone, PartialEq, Serialize, Debug, Default)]
#[cfg_attr(test, derive(serde::Deserialize))]
pub struct EditGlobalApplicationCommandPayload<'a> {
    /// The command's name, between 1 and 32 characters.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<Cow<'a, str>>,

    /// Localized variants of [`name`](Self::name).
    #[serde(default, skip_serializing_if = "Patch::is_unchanged")]
    pub name_localizations: Patch<Cow<'a, Localizations>>,

    /// The command's description, between 1 and 100 characters.
    ///
    /// Discord rejects this field for [`USER`](ApplicationCommandType::USER) and
    /// [`MESSAGE`](ApplicationCommandType::MESSAGE) commands.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<Cow<'a, str>>,

    /// Localized variants of [`description`](Self::description).
    #[serde(default, skip_serializing_if = "Patch::is_unchanged")]
    pub description_localizations: Patch<Cow<'a, Localizations>>,

    /// The command's parameters, up to 25.
    ///
    /// Only [`CHAT_INPUT`](ApplicationCommandType::CHAT_INPUT) commands can
    /// define options.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub options: Option<Cow<'a, [ApplicationCommandOption]>>,

    /// The default permissions a member must have to use the command.
    #[serde(default, skip_serializing_if = "Patch::is_unchanged")]
    pub default_member_permissions: Patch<Permission>,

    /// Whether the command is available in DMs with the application.
    ///
    /// Deprecated by Discord in favor of [`contexts`](Self::contexts). This
    /// only applies to globally-scoped commands.
    #[serde(default, skip_serializing_if = "Patch::is_unchanged")]
    pub dm_permission: Patch<bool>,

    /// Whether the command is enabled by default when the application is added
    /// to a guild.
    ///
    /// Discord replaced this field with
    /// [`default_member_permissions`](Self::default_member_permissions).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub default_permission: Option<bool>,

    /// The installation contexts where the command is available.
    ///
    /// This only applies to globally-scoped commands.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub integration_types: Option<Cow<'a, [ApplicationIntegrationType]>>,

    /// The interaction contexts where the command can be used.
    ///
    /// This only applies to globally-scoped commands.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub contexts: Option<Cow<'a, [InteractionContextType]>>,

    /// The command's type, serialized as `type`.
    #[serde(rename = "type", default, skip_serializing_if = "Option::is_none")]
    pub kind: Option<ApplicationCommandType>,

    /// Whether the command is age-restricted.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub nsfw: Option<bool>,

    /// How an entry point command is handled.
    ///
    /// This only applies to
    /// [`PRIMARY_ENTRY_POINT`](ApplicationCommandType::PRIMARY_ENTRY_POINT)
    /// commands for applications with the `EMBEDDED` flag.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub handler: Option<ApplicationCommandHandler>,
}

/// The body of `POST /applications/{application.id}/guilds/{guild.id}/commands`.
///
/// Creates or overwrites a guild command. Discord documents a smaller body for
/// guild commands than for global commands: `dm_permission`, `integration_types`,
/// `contexts`, and `handler` are absent, because they only apply to
/// globally-scoped commands. `name` is the only required field and every other
/// field is optional and omitted during serialization when `None`.
///
/// Nullable fields use [`Patch`]: `Patch::Unchanged` omits the key,
/// `Patch::Null` sends `null`, and `Patch::Set` sets the value.
///
/// See [Discord's create guild application command endpoint][endpoint] for
/// details.
///
/// [endpoint]: https://docs.discord.com/developers/interactions/application-commands#create-guild-application-command
#[derive(Clone, PartialEq, Serialize, Debug)]
#[cfg_attr(test, derive(serde::Deserialize))]
pub struct CreateGuildApplicationCommandPayload<'a> {
    /// The command's name, between 1 and 32 characters.
    pub name: Cow<'a, str>,

    /// Localized variants of [`name`](Self::name).
    #[serde(default, skip_serializing_if = "Patch::is_unchanged")]
    pub name_localizations: Patch<Cow<'a, Localizations>>,

    /// The command's description, between 1 and 100 characters.
    ///
    /// Discord rejects this field for [`USER`](ApplicationCommandType::USER) and
    /// [`MESSAGE`](ApplicationCommandType::MESSAGE) commands.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<Cow<'a, str>>,

    /// Localized variants of [`description`](Self::description).
    #[serde(default, skip_serializing_if = "Patch::is_unchanged")]
    pub description_localizations: Patch<Cow<'a, Localizations>>,

    /// The command's parameters, up to 25.
    ///
    /// Only [`CHAT_INPUT`](ApplicationCommandType::CHAT_INPUT) commands can
    /// define options.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub options: Option<Cow<'a, [ApplicationCommandOption]>>,

    /// The default permissions a member must have to use the command.
    #[serde(default, skip_serializing_if = "Patch::is_unchanged")]
    pub default_member_permissions: Patch<Permission>,

    /// Whether the command is enabled by default when the application is added
    /// to a guild.
    ///
    /// Discord replaced this field with
    /// [`default_member_permissions`](Self::default_member_permissions).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub default_permission: Option<bool>,

    /// The command's type, serialized as `type`.
    ///
    /// Discord defaults this to [`ApplicationCommandType::CHAT_INPUT`].
    #[serde(rename = "type", default, skip_serializing_if = "Option::is_none")]
    pub kind: Option<ApplicationCommandType>,

    /// Whether the command is age-restricted.
    ///
    /// Discord defaults this to `false`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub nsfw: Option<bool>,
}

/// The body of `PATCH /applications/{application.id}/guilds/{guild.id}/commands/{command.id}`.
///
/// Edits a guild command. Discord documents every parameter as optional, and
/// each provided field replaces the command's stored value entirely. As with
/// [`CreateGuildApplicationCommandPayload`], the globally-scoped command fields
/// are not documented for this endpoint and are therefore not modeled.
/// Nullable fields use [`Patch`]: `Patch::Unchanged` omits the key,
/// `Patch::Null` sends `null`, and `Patch::Set` sets the value.
///
/// See [Discord's edit guild application command endpoint][endpoint] for
/// details.
///
/// [endpoint]: https://docs.discord.com/developers/interactions/application-commands#edit-guild-application-command
#[derive(Clone, PartialEq, Serialize, Debug, Default)]
#[cfg_attr(test, derive(serde::Deserialize))]
pub struct EditGuildApplicationCommandPayload<'a> {
    /// The command's name, between 1 and 32 characters.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<Cow<'a, str>>,

    /// Localized variants of [`name`](Self::name).
    #[serde(default, skip_serializing_if = "Patch::is_unchanged")]
    pub name_localizations: Patch<Cow<'a, Localizations>>,

    /// The command's description, between 1 and 100 characters.
    ///
    /// Discord rejects this field for [`USER`](ApplicationCommandType::USER) and
    /// [`MESSAGE`](ApplicationCommandType::MESSAGE) commands.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<Cow<'a, str>>,

    /// Localized variants of [`description`](Self::description).
    #[serde(default, skip_serializing_if = "Patch::is_unchanged")]
    pub description_localizations: Patch<Cow<'a, Localizations>>,

    /// The command's parameters, up to 25.
    ///
    /// Only [`CHAT_INPUT`](ApplicationCommandType::CHAT_INPUT) commands can
    /// define options.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub options: Option<Cow<'a, [ApplicationCommandOption]>>,

    /// The default permissions a member must have to use the command.
    #[serde(default, skip_serializing_if = "Patch::is_unchanged")]
    pub default_member_permissions: Patch<Permission>,

    /// Whether the command is enabled by default when the application is added
    /// to a guild.
    ///
    /// Discord replaced this field with
    /// [`default_member_permissions`](Self::default_member_permissions).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub default_permission: Option<bool>,

    /// The command's type, serialized as `type`.
    #[serde(rename = "type", default, skip_serializing_if = "Option::is_none")]
    pub kind: Option<ApplicationCommandType>,

    /// Whether the command is age-restricted.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub nsfw: Option<bool>,
}

/// One entry of a bulk application command overwrite body.
///
/// Discord documents this shape under
/// [`Bulk Overwrite Guild Application Commands`], and the global bulk overwrite
/// endpoint takes the same list without documenting its own field table. Unlike
/// [`CreateGuildApplicationCommandPayload`], the list may carry the command's
/// [`id`](Self::id) when it is already known, and the guild overwrite table
/// documents `dm_permission`, `integration_types`, and `contexts`.
///
/// [`description`](Self::description) is documented without a `?` in Discord's
/// table, but Discord also documents that `USER` and `MESSAGE` commands must not
/// send it, so it is optional and omitted when `None` here. Nullable fields use
/// [`Patch`]: `Patch::Unchanged` omits the key, `Patch::Null` sends `null`, and
/// `Patch::Set` sets the value.
///
/// [`Bulk Overwrite Guild Application Commands`]: https://docs.discord.com/developers/interactions/application-commands#bulk-overwrite-guild-application-commands
#[derive(Clone, PartialEq, Serialize, Debug)]
#[cfg_attr(test, derive(serde::Deserialize))]
pub struct BulkOverwriteApplicationCommand<'a> {
    /// The ID of the command, when it is already registered.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub id: Option<ApplicationCommandId>,

    /// The command's name, between 1 and 32 characters.
    pub name: Cow<'a, str>,

    /// Localized variants of [`name`](Self::name).
    #[serde(default, skip_serializing_if = "Patch::is_unchanged")]
    pub name_localizations: Patch<Cow<'a, Localizations>>,

    /// The command's description, between 1 and 100 characters.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<Cow<'a, str>>,

    /// Localized variants of [`description`](Self::description).
    #[serde(default, skip_serializing_if = "Patch::is_unchanged")]
    pub description_localizations: Patch<Cow<'a, Localizations>>,

    /// The command's parameters.
    ///
    /// Only [`CHAT_INPUT`](ApplicationCommandType::CHAT_INPUT) commands can
    /// define options.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub options: Option<Cow<'a, [ApplicationCommandOption]>>,

    /// The default permissions a member must have to use the command.
    #[serde(default, skip_serializing_if = "Patch::is_unchanged")]
    pub default_member_permissions: Patch<Permission>,

    /// Whether the command is available in DMs with the application.
    ///
    /// Deprecated by Discord in favor of [`contexts`](Self::contexts).
    #[serde(default, skip_serializing_if = "Patch::is_unchanged")]
    pub dm_permission: Patch<bool>,

    /// Whether the command is enabled by default when the application is added
    /// to a guild.
    ///
    /// Discord replaced this field with
    /// [`default_member_permissions`](Self::default_member_permissions).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub default_permission: Option<bool>,

    /// The installation contexts where the command is available.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub integration_types: Option<Cow<'a, [ApplicationIntegrationType]>>,

    /// The interaction contexts where the command can be used.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub contexts: Option<Cow<'a, [InteractionContextType]>>,

    /// The command's type, serialized as `type`.
    ///
    /// Discord defaults this to [`ApplicationCommandType::CHAT_INPUT`].
    #[serde(rename = "type", default, skip_serializing_if = "Option::is_none")]
    pub kind: Option<ApplicationCommandType>,

    /// Whether the command is age-restricted.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub nsfw: Option<bool>,

    /// How an entry point command is handled.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub handler: Option<ApplicationCommandHandler>,
}

/// The body of `PUT /applications/{application.id}/commands` and
/// `PUT /applications/{application.id}/guilds/{guild.id}/commands`.
///
/// A bulk overwrite replaces every command of every type in the target scope.
/// The body is the bare JSON array of
/// [`BulkOverwriteApplicationCommand`] entries. Commands omitted from the
/// list are removed from that scope; an empty array clears the entire list.
///
/// See [Discord's bulk overwrite global application commands endpoint][global]
/// and [Discord's bulk overwrite guild application commands endpoint][guild]
/// for details.
///
/// [global]: https://docs.discord.com/developers/interactions/application-commands#bulk-overwrite-global-application-commands
/// [guild]: https://docs.discord.com/developers/interactions/application-commands#bulk-overwrite-guild-application-commands
#[derive(Clone, PartialEq, Serialize, Debug, Default)]
#[cfg_attr(test, derive(serde::Deserialize))]
#[serde(transparent)]
pub struct BulkOverwriteApplicationCommandsPayload<'a> {
    /// The commands that make up the scope's complete command list.
    pub commands: Cow<'a, [BulkOverwriteApplicationCommand<'a>]>,
}
