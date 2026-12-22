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

use std::pin::Pin;
use std::task::{Context, Poll};

use reqwest::Body;
use tokio::io::{AsyncRead, AsyncSeek, ReadBuf};
use tokio::sync::oneshot;
use tokio_util::io::ReaderStream;

pub(crate) fn into_recoverable_body<R>(reader: R) -> (Body, oneshot::Receiver<R>)
where
    R: AsyncRead + AsyncSeek + Send + Unpin + 'static,
{
    let (sender, receiver) = oneshot::channel();

    let reader = MultipartReader {
        reader: Some(reader),
        sender: Some(sender),
    };

    let body = Body::wrap_stream(ReaderStream::new(reader));

    (body, receiver)
}

#[derive(Debug)]
struct MultipartReader<R> {
    reader: Option<R>,
    sender: Option<oneshot::Sender<R>>,
}

impl<R> Drop for MultipartReader<R> {
    fn drop(&mut self) {
        if let (Some(reader), Some(sender)) = (self.reader.take(), self.sender.take()) {
            _ = sender.send(reader);
        }
    }
}

impl<R> AsyncRead for MultipartReader<R>
where
    R: AsyncRead + Unpin,
{
    fn poll_read(
        self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        buf: &mut ReadBuf<'_>,
    ) -> Poll<std::io::Result<()>> {
        #[expect(
            clippy::expect_used,
            reason = "MultipartReader should not be dropped while being read"
        )]
        // INVARIANT: `self.reader` is Some while `self` is not dropped
        let reader = self.get_mut().reader.as_mut().expect("MultipartReader has been dropped");

        Pin::new(reader).poll_read(cx, buf)
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
#[allow(clippy::type_complexity)]
mod tests {
    use std::io::{Cursor, SeekFrom};

    use tokio::io::{AsyncReadExt, AsyncSeekExt};

    use super::*;

    const DATA: &[u8] = b"Hello, World!";

    fn create_reader()
    -> (MultipartReader<Cursor<&'static [u8]>>, oneshot::Receiver<Cursor<&'static [u8]>>) {
        let (sender, receiver) = oneshot::channel();

        let reader = MultipartReader {
            reader: Some(Cursor::new(DATA)),
            sender: Some(sender),
        };

        (reader, receiver)
    }

    #[tokio::test]
    async fn recover_after_read() {
        let (mut reader, mut receiver) = create_reader();

        let mut buf = Vec::new();
        _ = reader.read_to_end(&mut buf).await.unwrap();

        assert_eq!(buf, DATA);

        drop(reader);

        let recovered = receiver.try_recv().unwrap();

        assert_eq!(recovered.position(), DATA.len() as u64);
        assert_eq!(recovered.into_inner(), DATA);
    }

    #[tokio::test]
    async fn recover_after_partial_read() {
        let (mut reader, mut receiver) = create_reader();

        let mut buf = [0; 5];
        _ = reader.read_exact(&mut buf).await.unwrap();

        assert_eq!(&buf, b"Hello");

        drop(reader);

        let recovered = receiver.try_recv().unwrap();

        assert_eq!(recovered.position(), 5);
    }

    #[test]
    fn recover_without_read() {
        let (reader, mut receiver) = create_reader();

        drop(reader);

        let recovered = receiver.try_recv().unwrap();

        assert_eq!(recovered.position(), 0);
    }

    #[test]
    fn drop_after_receiver_closed() {
        let (reader, receiver) = create_reader();

        drop(receiver);
        drop(reader);
    }

    #[tokio::test]
    async fn recover_and_rewind() {
        let (mut reader, mut receiver) = create_reader();

        let mut buf = [0; 5];
        _ = reader.read_exact(&mut buf).await.unwrap();

        drop(reader);

        let mut recovered = receiver.try_recv().unwrap();

        _ = recovered.seek(SeekFrom::Start(0)).await.unwrap();

        let mut buf = Vec::new();
        _ = recovered.read_to_end(&mut buf).await.unwrap();

        assert_eq!(buf, DATA);
    }

    #[test]
    fn recover_after_body_drop() {
        let (body, mut receiver) = into_recoverable_body(Cursor::new(DATA));

        drop(body);

        let recovered = receiver.try_recv().unwrap();

        assert_eq!(recovered.position(), 0);
    }
}
