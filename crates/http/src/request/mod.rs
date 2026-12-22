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

//! Endpoint methods and request builders for [`HttpClient`](crate::client::HttpClient).
//!
//! An endpoint method returns a [`Request`] with its route arguments and
//! initial options. Chain any endpoint-specific setters, then `.await` the
//! request or call [`Request::send`] and await the returned future. Neither
//! creating the builder nor setting an option starts network I/O.
//!
//! Builders consume `self` when setting options. Borrowed inputs can be used
//! without turning them into owned data, but must remain valid until the
//! request finishes. To make another request, call the endpoint method again.
//!
//! Endpoint methods currently cover supported [`channel`] and [`user`]
//! operations. [`crate::payload`] also contains body types for endpoints that
//! do not yet have a client method.

pub mod channel;
pub mod user;

use std::borrow::Cow;

use percent_encoding::{NON_ALPHANUMERIC, utf8_percent_encode};

use crate::client::error::HttpError;

/// A configured, single-use Discord REST request.
///
/// Awaiting this value yields an endpoint-specific `Result<T, HttpError>`.
/// `P` contains the request options and `F` is the endpoint's executor. These
/// type parameters are usually inferred from the `HttpClient` method.
#[expect(
    missing_debug_implementations,
    reason = "Debug を実装すると不要な型制約が増える"
)]
#[must_use = "requests do nothing unless `.await`ed or `.send().await`ed"]
pub struct Request<P, F>
where
    P: Send,
    F: RequestFn<P>,
{
    payload: P,
    execute: F,
}

/// Audit-log options for requests without a body.
///
/// Set the reason with [`Request::reason`] on an eligible endpoint builder.
#[derive(Debug, Default)]
pub struct AuditOptions<'a> {
    reason: Option<Cow<'a, str>>,
}

/// An endpoint body paired with audit-log options.
///
/// The reason becomes a request header; it is separate from the serialized body.
#[derive(Debug, Default)]
pub struct AuditPayload<'a, P> {
    pub(crate) audit: AuditOptions<'a>,
    pub(crate) body: P,
}

/// Request options that support setting an audit-log reason.
pub trait HasAuditReason<'a> {
    /// Returns a mutable reference to the audit reason.
    fn audit_mut(&mut self) -> &mut AuditOptions<'a>;
}

/// The executor associated with an endpoint's [`Request`].
///
/// Its [`Output`](Self::Output) is the successful response type, such as a
/// decoded model or `()` for endpoints that return no value to the caller.
pub trait RequestFn<P>: Send {
    /// The output type of the request.
    type Output;
    /// The future returned by [`Self::call`].
    type Fut: Future<Output = Result<Self::Output, HttpError>> + Send;

    /// Consumes the executor and returns a future for the given payload.
    ///
    /// # Errors
    /// The future yields [`HttpError`] if the request fails.
    fn call(self, payload: P) -> Self::Fut;
}

impl<P, F> Request<P, F>
where
    P: Send,
    F: RequestFn<P>,
{
    /// Creates a new request with the given payload and execute function.
    pub(crate) const fn new(payload: P, execute: F) -> Self {
        Self { payload, execute }
    }

    /// Consumes the builder and returns the future that sends the request.
    ///
    /// Awaiting `request.send()` is equivalent to awaiting `request` directly.
    ///
    /// # Errors
    /// The future yields [`HttpError`] if the request fails.
    pub fn send(self) -> F::Fut {
        self.execute.call(self.payload)
    }
}

impl<P, F> IntoFuture for Request<P, F>
where
    P: Send,
    F: RequestFn<P>,
{
    type Output = Result<F::Output, HttpError>;
    type IntoFuture = F::Fut;

    #[inline]
    fn into_future(self) -> Self::IntoFuture {
        self.send()
    }
}

impl<'a, P, F> Request<P, F>
where
    P: Send + HasAuditReason<'a>,
    F: RequestFn<P>,
{
    /// Sets the reason to include in Discord's audit log.
    ///
    /// This replaces any reason already set. Supply plain text; the client
    /// percent-encodes it for the `X-Audit-Log-Reason` header.
    /// Availability depends on the endpoint, and the reason may be visible to
    /// people with access to the guild's audit log.
    pub fn reason(mut self, reason: impl Into<Cow<'a, str>>) -> Self {
        self.payload.audit_mut().reason = Some(reason.into());
        self
    }
}

impl<'a, P> HasAuditReason<'a> for AuditPayload<'a, P> {
    fn audit_mut(&mut self) -> &mut AuditOptions<'a> {
        &mut self.audit
    }
}

impl<'a, P> AuditPayload<'a, P> {
    pub(crate) const fn new(audit: AuditOptions<'a>, body: P) -> Self {
        Self { audit, body }
    }
}

impl AuditOptions<'_> {
    pub(crate) const fn new() -> Self {
        Self { reason: None }
    }

    /// Applies the audit reason to the request builder's `X-Audit-Log-Reason` header.
    pub(crate) fn apply(&self, builder: reqwest::RequestBuilder) -> reqwest::RequestBuilder {
        match &self.reason {
            Some(reason) => builder.header(
                "X-Audit-Log-Reason",
                utf8_percent_encode(reason, NON_ALPHANUMERIC).to_string(),
            ),
            None => builder,
        }
    }
}

impl<P, F, Fut, T> RequestFn<P> for F
where
    F: FnOnce(P) -> Fut + Send,
    Fut: Future<Output = Result<T, HttpError>> + Send,
{
    type Output = T;
    type Fut = Fut;

    #[inline]
    fn call(self, payload: P) -> Fut {
        self(payload)
    }
}

impl<'a> HasAuditReason<'a> for AuditOptions<'a> {
    fn audit_mut(&mut self) -> &mut AuditOptions<'a> {
        self
    }
}
