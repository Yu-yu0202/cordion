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

use std::borrow::Cow;

use reqwest::multipart::{Form, Part};
use serde::Serialize;
use tokio_util::bytes::Bytes;

use crate::multipart::upload::{PendingUpload, Upload};

pub(crate) struct MultipartForm<U = Upload> {
    payload_json: Option<Bytes>,
    files: Vec<(Cow<'static, str>, U)>,
}

pub(crate) type PendingMultipartForm = MultipartForm<PendingUpload>;

impl MultipartForm<Upload> {
    pub(crate) const fn new() -> Self {
        Self { payload_json: None, files: Vec::new() }
    }

    pub(crate) fn json<T: Serialize>(mut self, payload: &T) -> serde_json::Result<Self> {
        self.payload_json = Some(Bytes::from(serde_json::to_vec(payload)?));
        Ok(self)
    }

    pub(crate) fn file(mut self, name: impl Into<Cow<'static, str>>, upload: Upload) -> Self {
        self.files.push((name.into(), upload));
        self
    }

    pub(crate) fn into_form(self) -> (Form, PendingMultipartForm) {
        let Self { payload_json, files } = self;

        let mut form = Form::new();
        let mut pending = Vec::with_capacity(files.len());

        if let Some(json) = &payload_json {
            form = form.part("payload_json", Part::stream(json.clone()));
        }

        for (name, upload) in files {
            let (part, recovery) = upload.into_part();

            form = form.part(name.clone(), part);
            pending.push((name, recovery));
        }

        (form, MultipartForm { payload_json, files: pending })
    }
}

impl MultipartForm<PendingUpload> {
    pub(crate) async fn recover(self) -> std::io::Result<MultipartForm<Upload>> {
        let mut files = Vec::with_capacity(self.files.len());

        for (name, upload) in self.files {
            files.push((name, upload.recover().await?));
        }

        Ok(MultipartForm { payload_json: self.payload_json, files })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn multipart_recovery_reuses_serialized_json() -> Result<(), Box<dyn std::error::Error>> {
        let form = MultipartForm::new()
            .json(&serde_json::json!({"max_age": 3600}))?
            .file("target_users_file", Upload::from_bytes("users.csv", "123\n"));
        let json_ptr = form.payload_json.as_deref().map(<[u8]>::as_ptr);
        let (request, pending) = form.into_form();
        drop(request);
        let recovered = pending.recover().await?;
        assert_eq!(recovered.payload_json.as_deref(), Some(br#"{"max_age":3600}"#.as_slice()));
        assert_eq!(recovered.payload_json.as_deref().map(<[u8]>::as_ptr), json_ptr);
        Ok(())
    }
}
