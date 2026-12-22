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
use std::io::SeekFrom;

use reqwest::multipart::Part;
use tokio::io::{AsyncRead, AsyncSeek, AsyncSeekExt};
use tokio::sync::oneshot;
use tokio_util::bytes::Bytes;

use crate::multipart::reader::into_recoverable_body;

trait UploadReader: AsyncRead + AsyncSeek + Unpin + Send {}

impl<R> UploadReader for R where R: AsyncRead + AsyncSeek + Send + Unpin {}

/// A named file input for a multipart request.
///
/// Use [`Self::from_bytes`] when the contents are already in memory, or
/// [`Self::from_reader`] for a seekable stream. The client retains enough
/// information to replay the upload if it retries the request after HTTP 429.
#[derive(Debug)]
pub struct Upload {
    filename: String,
    source: UploadSource,
}

enum UploadSource {
    Bytes(Bytes),
    Reader {
        reader: Box<dyn UploadReader>,
        start: u64,
        len: u64,
    },
}

#[derive(Debug)]
pub(crate) struct PendingUpload {
    filename: String,
    source: PendingSource,
}

enum PendingSource {
    Bytes(Bytes),
    Reader {
        receiver: oneshot::Receiver<Box<dyn UploadReader>>,
        start: u64,
        len: u64,
    },
}

impl Upload {
    /// Creates an upload from bytes already in memory.
    ///
    /// An owned `Vec<u8>` can be passed directly. For fixed contents, a static
    /// byte slice also avoids copying the contents into a new buffer.
    pub fn from_bytes(filename: impl Into<String>, bytes: impl Into<Bytes>) -> Self {
        Self {
            filename: filename.into(),
            source: UploadSource::Bytes(bytes.into()),
        }
    }

    /// Creates an upload from a reader's current position to its end.
    ///
    /// Construction seeks to determine the content length, then restores the
    /// starting position without reading the file into memory. Start at
    /// position zero to upload the entire file. On a retry the client seeks
    /// back to that same position; keep the input bytes and length stable
    /// throughout the request.
    ///
    /// # Errors
    /// Returns [`std::io::Error`] if querying or restoring the position fails,
    /// or if the starting position is past the end of the input.
    pub async fn from_reader<R>(filename: impl Into<String>, mut reader: R) -> std::io::Result<Self>
    where
        R: AsyncRead + AsyncSeek + Send + Unpin + 'static,
    {
        let start = reader.stream_position().await?;
        let end = reader.seek(SeekFrom::End(0)).await?;

        _ = reader.seek(SeekFrom::Start(start)).await?;

        let len = end.checked_sub(start).ok_or_else(|| {
            std::io::Error::new(
                std::io::ErrorKind::InvalidInput,
                "Reader position exceeds its length",
            )
        })?;

        Ok(Self {
            filename: filename.into(),
            source: UploadSource::Reader { reader: Box::new(reader), start, len },
        })
    }

    /// Returns the filename of the upload.
    pub fn filename(&self) -> &str {
        &self.filename
    }

    pub(crate) fn into_part(self) -> (Part, PendingUpload) {
        let (part, source) = match self.source {
            UploadSource::Bytes(bytes) => (
                Part::stream_with_length(bytes.clone(), bytes.len() as u64),
                PendingSource::Bytes(bytes),
            ),
            UploadSource::Reader { reader, start, len } => {
                let (body, receiver) = into_recoverable_body(reader);

                (
                    Part::stream_with_length(body, len),
                    PendingSource::Reader { receiver, start, len },
                )
            },
        };

        (
            part.file_name(self.filename.clone()),
            PendingUpload { filename: self.filename, source },
        )
    }
}

impl PendingUpload {
    pub(crate) async fn recover(self) -> std::io::Result<Upload> {
        let source = match self.source {
            PendingSource::Bytes(bytes) => UploadSource::Bytes(bytes),
            PendingSource::Reader { receiver, start, len } => {
                let mut reader = receiver.await.map_err(std::io::Error::other)?;

                _ = reader.seek(SeekFrom::Start(start)).await?;

                UploadSource::Reader { reader, start, len }
            },
        };

        Ok(Upload { filename: self.filename, source })
    }
}

impl std::fmt::Debug for UploadSource {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Bytes(bytes) => f.debug_struct("Bytes").field("len", &bytes.len()).finish(),

            Self::Reader { start, len, .. } => f
                .debug_struct("Reader")
                .field("start", start)
                .field("len", len)
                .finish_non_exhaustive(),
        }
    }
}

impl std::fmt::Debug for PendingSource {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Bytes(bytes) => f.debug_struct("Bytes").field("len", &bytes.len()).finish(),

            Self::Reader { start, len, .. } => f
                .debug_struct("Reader")
                .field("start", start)
                .field("len", len)
                .finish_non_exhaustive(),
        }
    }
}
