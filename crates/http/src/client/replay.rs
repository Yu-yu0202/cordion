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

//! Replayable HTTP requests and their recovery mechanisms.
//!
//! A plain `reqwest` request can be replayed when its body can be cloned.
//! Multipart attempts instead hand their file readers to the outgoing body.
//! On a retry, release the previous attempt and recover the readers before
//! rebuilding the form. Serialized JSON and in-memory file buffers are
//! reused rather than re-encoded or read again.

use std::future::Future;

use reqwest::Request;
use reqwest::multipart::Form;

use super::error::HttpError;
use crate::multipart::form::{MultipartForm, PendingMultipartForm};

pub(crate) trait ReplayableRequest: Sized + Send {
    /// The state kept by the executor while a single attempt owns the body.
    type Pending: Send;

    /// Produces one attempt and the state needed to recover it.
    fn prepare(self) -> Result<(Request, Self::Pending), HttpError>;

    /// Reconstructs the request after a retryable response, if replay is possible.
    fn recover(
        pending: Self::Pending,
    ) -> impl Future<Output = Result<Option<Self>, HttpError>> + Send;
}

impl ReplayableRequest for Request {
    type Pending = Option<Self>;

    fn prepare(self) -> Result<(Request, Self::Pending), HttpError> {
        let pending = self.try_clone();

        Ok((self, pending))
    }

    async fn recover(pending: Self::Pending) -> Result<Option<Self>, HttpError> {
        Ok(pending)
    }
}

pub(crate) struct MultipartRequest<F> {
    form: MultipartForm,
    build: F,
}

impl<F> MultipartRequest<F> {
    pub(crate) const fn new(form: MultipartForm, build: F) -> Self {
        Self { form, build }
    }
}

impl<F> ReplayableRequest for MultipartRequest<F>
where
    F: Fn(Form) -> Result<Request, HttpError> + Send,
{
    type Pending = (PendingMultipartForm, F);

    fn prepare(self) -> Result<(Request, Self::Pending), HttpError> {
        let (form, pending) = self.form.into_form();
        let request = (self.build)(form)?;

        Ok((request, (pending, self.build)))
    }

    async fn recover(pending: Self::Pending) -> Result<Option<Self>, HttpError> {
        let (form, build) = pending;

        let form = form.recover().await.map_err(HttpError::Io)?;

        Ok(Some(Self { form, build }))
    }
}
