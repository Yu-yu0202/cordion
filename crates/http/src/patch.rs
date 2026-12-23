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

//! Three-state values for request payload fields.
//!
//! Some Discord request fields distinguish an absent key from an explicit
//! `null` and a concrete value. [`Patch`] models those three states. Payload
//! fields using it omit [`Patch::Unchanged`], serialize [`Patch::Null`] as
//! `null`, and serialize [`Patch::Set`] as the contained value.
//!
//! # Examples
//!
//! ```
//! use cordion_http::patch::Patch;
//! use serde::Serialize;
//! use serde_json::{json, to_value};
//!
//! #[derive(Serialize)]
//! struct Body {
//!     #[serde(skip_serializing_if = "Patch::is_unchanged")]
//!     topic: Patch<String>,
//! }
//!
//! # fn main() -> serde_json::Result<()> {
//! assert_eq!(
//!     to_value(Body { topic: Patch::Unchanged })?,
//!     json!({})
//! );
//! assert_eq!(
//!     to_value(Body { topic: Patch::Null })?,
//!     json!({"topic": null})
//! );
//! assert_eq!(
//!     to_value(Body { topic: Patch::Set("new topic".to_owned()) })?,
//!     json!({"topic": "new topic"})
//! );
//! # Ok(())
//! # }
//! ```

use serde::ser::Error as _;
use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// A field that may be omitted, explicitly set to `null`, or given a value.
///
/// The meaning of each state depends on the endpoint, but Discord generally
/// treats an omitted field as "leave unchanged", `null` as "clear or reset",
/// and a value as "set". Use [`Patch::Unchanged`] to leave a field untouched
/// and [`Patch::Null`] when an explicit `null` is required.
#[derive(Clone, Copy, Eq, PartialEq, Debug)]
pub enum Patch<T> {
    /// Omit the field from the request body.
    Unchanged,

    /// Serialize the field as `null`.
    Null,

    /// Serialize the field with the contained value.
    Set(T),
}

#[expect(
    clippy::derivable_impls,
    reason = "derive すると不要な型境界が追加されたり解析がおかしくなる"
)]
impl<T> Default for Patch<T> {
    fn default() -> Self {
        Self::Unchanged
    }
}

impl<T> Patch<T> {
    /// Returns `true` if the field is [`Patch::Unchanged`] and should be
    /// omitted.
    #[must_use]
    pub const fn is_unchanged(&self) -> bool {
        matches!(self, Self::Unchanged)
    }

    /// Returns the contained value if this patch is [`Patch::Set`].
    #[must_use]
    pub const fn get(&self) -> Option<&T> {
        match self {
            Self::Set(value) => Some(value),
            _ => None,
        }
    }
}

impl<T> From<T> for Patch<T> {
    fn from(value: T) -> Self {
        Self::Set(value)
    }
}

impl<T: Serialize> Serialize for Patch<T> {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        match self {
            Self::Unchanged => Err(S::Error::custom("unchanged patch fields must be skipped")),
            Self::Null => serializer.serialize_none(),
            Self::Set(value) => value.serialize(serializer),
        }
    }
}

impl<'de, T: Deserialize<'de>> Deserialize<'de> for Patch<T> {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        Option::<T>::deserialize(deserializer).map(|value| match value {
            Some(value) => Self::Set(value),
            None => Self::Null,
        })
    }
}

/// Serde helpers for [`Patch`] values containing a [`SystemTime`].
///
/// Use with `#[serde(with = "cordion_http::patch::timestamp")]` on fields of
/// type `Patch<SystemTime>`. The field should also use `default` and
/// `skip_serializing_if = "Patch::is_unchanged"` to omit unchanged values.
///
/// [`SystemTime`]: std::time::SystemTime
pub mod timestamp {
    use std::time::SystemTime;

    use serde::ser::Error as _;
    use serde::{Deserializer, Serializer};

    use super::Patch;

    /// Serializes a [`Patch<SystemTime>`] as an ISO 8601 timestamp or `null`.
    ///
    /// # Errors
    /// Returns an error if the patch is [`Patch::Unchanged`] or if the time
    /// cannot be represented as a Unix timestamp or if the year is outside the
    /// range `0000..=9999`.
    pub fn serialize<S>(value: &Patch<SystemTime>, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        match value {
            Patch::Unchanged => Err(S::Error::custom("unchanged patch fields must be skipped")),
            Patch::Null => serializer.serialize_none(),
            Patch::Set(time) => cordion_model::timestamp::serialize(time, serializer),
        }
    }

    /// Deserializes an ISO 8601 timestamp or `null` into a [`Patch<SystemTime>`].
    ///
    /// # Errors
    /// Returns an error if the input string is not a valid ISO 8601 timestamp
    /// or if the resulting time cannot be represented as a Unix timestamp.
    pub fn deserialize<'de, D>(deserializer: D) -> Result<Patch<SystemTime>, D::Error>
    where
        D: Deserializer<'de>,
    {
        let value = cordion_model::timestamp::option::deserialize(deserializer)?;

        Ok(match value {
            Some(time) => Patch::Set(time),
            None => Patch::Null,
        })
    }
}
