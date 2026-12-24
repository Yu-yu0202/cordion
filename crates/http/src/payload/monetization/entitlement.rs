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

//! Payloads for entitlement endpoints.

use cordion_model::monetization::entitlement::EntitlementOwnerType;
use cordion_model::monetization::sku::SkuId;
use serde::Serialize;

/// The body of `POST /applications/{application.id}/entitlements`.
///
/// Creates a test entitlement for a guild or user. Discord returns a partial
/// [`Entitlement`](cordion_model::monetization::entitlement::Entitlement) that never contains `subscription_id`, `starts_at`, or
/// `ends_at`, because the entitlement is valid in perpetuity.
///
/// See [Discord's create test entitlement endpoint][endpoint] for details.
///
/// [endpoint]: https://docs.discord.com/developers/resources/entitlement#create-test-entitlement
#[derive(Clone, Copy, PartialEq, Eq, Serialize, Debug)]
#[cfg_attr(test, derive(serde::Deserialize))]
pub struct CreateTestEntitlementPayload {
    /// The ID of the SKU the entitlement grants access to.
    pub sku_id: SkuId,

    /// The ID of the guild or user the entitlement is granted to.
    ///
    /// The value is a guild ID when [`kind`](Self::kind) is
    /// [`EntitlementOwnerType::GUILD`] and a user ID when it is
    /// [`EntitlementOwnerType::USER`], so it is not tied to a single resource
    /// type. Discord sends it as a snowflake-formatted decimal string.
    #[serde(with = "owner_id")]
    pub owner_id: u64,

    /// Whether [`owner_id`](Self::owner_id) names a guild or a user.
    #[serde(rename = "owner_type")]
    pub kind: EntitlementOwnerType,
}

mod owner_id {
    // The resource marker does not affect the snowflake's wire format.
    use cordion_model::guild::GuildId;
    use serde::{Serialize, Serializer};

    pub(super) fn serialize<S: Serializer>(value: &u64, serializer: S) -> Result<S::Ok, S::Error> {
        GuildId::new(*value).serialize(serializer)
    }

    #[cfg(test)]
    pub(super) fn deserialize<'de, D: serde::Deserializer<'de>>(
        deserializer: D,
    ) -> Result<u64, D::Error> {
        serde::Deserialize::deserialize(deserializer).map(|id: GuildId| id.get())
    }
}
