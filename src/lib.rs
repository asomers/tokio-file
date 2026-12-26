// vim: tw=80
//! Asynchronous File I/O module for Tokio
//!
//! This crate provides asynchronous file I/O for Tokio on FreeBSD, using POSIX
//! AIO via [`mio-aio`](https://docs.rs/mio-aio).  It does not work on Linux,
//! macOS, or other operating systems.
//!
//! Futures returned by [`AioFileExt`] must be driven to completion.  After the
//! first poll they correspond to an in-kernel AIO operation; dropping one at
//! that point panics.  Do not wrap them in `timeout`, `select!`, or similar.
//!
//! # Examples
//!
//! ```
//! use std::fs;
//! use std::io::Read;
//! use tempfile::TempDir;
//! use tokio::runtime;
//! use tokio_file::AioFileExt;
//!
//! let contents = b"abcdef";
//! let mut rbuf = Vec::new();
//!
//! let dir = TempDir::new().unwrap();
//! let path = dir.path().join("foo");
//! let file = fs::OpenOptions::new()
//!     .create(true)
//!     .write(true)
//!     .open(&path)
//!     .unwrap();
//! let rt = runtime::Builder::new_current_thread()
//!     .enable_io()
//!     .build()
//!     .unwrap();
//! let r = rt.block_on(async {
//!     file.write_at(contents, 0).unwrap().await
//! }).unwrap();
//! assert_eq!(r, contents.len());
//! drop(file);
//!
//! let mut file = fs::File::open(&path).unwrap();
//! assert_eq!(file.read_to_end(&mut rbuf).unwrap(), contents.len());
//! assert_eq!(&contents[..], &rbuf[..]);
//! ```
#![deny(missing_docs)]

mod file;

pub use file::{AioFileExt, ReadAt, ReadvAt, SyncAll, WriteAt, WritevAt};
