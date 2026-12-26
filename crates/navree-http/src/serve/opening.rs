//! [`Opening`]: the first bytes of a connection, held until they say which
//! protocol it speaks.
//!
//! An HTTP/2 client opens with a preface of 24 bytes, and a network may cut it
//! anywhere. hyper-util read those bytes by itself up to 0.1.21. Since 0.1.22
//! hyper's HTTP/1 parser gets whatever has arrived, answers 400 to half a
//! preface, and grows its buffer in other steps, which let a head past
//! `http.server.max_header_bytes`. Here the parser never sees half a preface,
//! and its first read is as short with every version.

use std::io;
use std::pin::Pin;
use std::task::{Context, Poll, ready};

use tokio::io::{AsyncRead, AsyncWrite, ReadBuf};

const PREFACE: &[u8; 24] = b"PRI * HTTP/2.0\r\n\r\nSM\r\n\r\n";

/// A socket whose first read waits for a whole HTTP/2 preface, or for a byte
/// no preface has there.
#[derive(Debug)]
pub(super) struct Opening<I> {
    io: I,
    first: [u8; PREFACE.len()],
    /// How many of `first` have arrived, and how many the reader has had.
    held: usize,
    given: usize,
    /// The protocol is known: reads go to the socket once `first` is given.
    known: bool,
}

impl<I> Opening<I> {
    pub(super) fn new(io: I) -> Self {
        Self {
            io,
            first: [0; PREFACE.len()],
            held: 0,
            given: 0,
            known: false,
        }
    }
}

impl<I: AsyncRead + Unpin> AsyncRead for Opening<I> {
    fn poll_read(
        self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        buf: &mut ReadBuf<'_>,
    ) -> Poll<io::Result<()>> {
        let this = self.get_mut();
        while !this.known {
            let mut rest = ReadBuf::new(&mut this.first[this.held..]);
            ready!(Pin::new(&mut this.io).poll_read(cx, &mut rest))?;
            let read = rest.filled().len();
            this.held += read;
            this.known = read == 0
                || this.held == PREFACE.len()
                || this.first[..this.held] != PREFACE[..this.held];
        }
        if this.given < this.held {
            let count = buf.remaining().min(this.held - this.given);
            buf.put_slice(&this.first[this.given..this.given + count]);
            this.given += count;
            return Poll::Ready(Ok(()));
        }
        Pin::new(&mut this.io).poll_read(cx, buf)
    }
}

impl<I: AsyncWrite + Unpin> AsyncWrite for Opening<I> {
    fn poll_write(
        self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        buf: &[u8],
    ) -> Poll<io::Result<usize>> {
        Pin::new(&mut self.get_mut().io).poll_write(cx, buf)
    }

    fn poll_flush(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<io::Result<()>> {
        Pin::new(&mut self.get_mut().io).poll_flush(cx)
    }

    fn poll_shutdown(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<io::Result<()>> {
        Pin::new(&mut self.get_mut().io).poll_shutdown(cx)
    }

    fn poll_write_vectored(
        self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        bufs: &[io::IoSlice<'_>],
    ) -> Poll<io::Result<usize>> {
        Pin::new(&mut self.get_mut().io).poll_write_vectored(cx, bufs)
    }

    fn is_write_vectored(&self) -> bool {
        self.io.is_write_vectored()
    }
}

#[cfg(test)]
mod tests {
    use tokio::io::{AsyncReadExt, AsyncWriteExt, duplex};

    use super::*;

    /// What a reader of one read at a time gets from `pieces`, sent apart.
    async fn reads(pieces: &[&[u8]]) -> Vec<Vec<u8>> {
        let (mut client, server) = duplex(1024);
        let mut server = Opening::new(server);
        let reader = tokio::spawn(async move {
            let mut reads = Vec::new();
            loop {
                let mut buf = [0; 64];
                match server.read(&mut buf).await.unwrap() {
                    0 => return reads,
                    count => reads.push(buf[..count].to_vec()),
                }
            }
        });
        for piece in pieces {
            client.write_all(piece).await.unwrap();
            for _ in 0..8 {
                tokio::task::yield_now().await;
            }
        }
        drop(client);
        reader.await.unwrap()
    }

    #[tokio::test]
    async fn a_preface_is_read_whole_wherever_it_was_cut() {
        for cut in 1..PREFACE.len() {
            let (start, end) = PREFACE.split_at(cut);
            assert_eq!(reads(&[start, end, b"next"]).await, [&PREFACE[..], b"next"]);
        }
    }

    #[tokio::test]
    async fn bytes_that_open_no_preface_are_given_at_once() {
        assert_eq!(reads(&[b"G", b"ET"]).await, [&b"G"[..], b"ET"]);
        assert_eq!(reads(&[b"P", b"OST /"]).await, [&b"POST /"[..]]);
        assert_eq!(reads(&[b"PRI * HTTP/1.1"]).await, [&b"PRI * HTTP/1.1"[..]]);
    }

    #[tokio::test]
    async fn half_a_preface_is_given_when_the_client_ends() {
        assert_eq!(reads(&[b"PRI *"]).await, [&b"PRI *"[..]]);
        assert!(reads(&[]).await.is_empty());
    }

    #[tokio::test]
    async fn a_small_buffer_gets_the_first_bytes_in_turn() {
        let (mut client, server) = duplex(1024);
        client.write_all(b"GET / HTTP/1.1\r\n\r\n").await.unwrap();
        drop(client);
        let mut server = Opening::new(server);
        let mut got = Vec::new();
        let mut buf = [0; 5];
        loop {
            match server.read(&mut buf).await.unwrap() {
                0 => break,
                count => got.extend_from_slice(&buf[..count]),
            }
        }
        assert_eq!(got, b"GET / HTTP/1.1\r\n\r\n");
    }
}
