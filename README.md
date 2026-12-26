# tokio-file

A library for integrating file I/O with [tokio].  File I/O can be seamlessly
mixed with all other Future types within the Tokio reactor.

[![Build Status](https://github.com/asomers/tokio-file/workflows/CI/badge.svg)](https://github.com/asomers/tokio-file/actions)
[![Crates.io](https://img.shields.io/crates/v/tokio-file.svg)](https://crates.io/crates/tokio-file)

[Documentation](https://docs.rs/tokio-file)

[tokio]: https://github.com/tokio-rs/tokio

```toml
# Cargo.toml
[dependencies]
tokio = { version = "1.52", features = ["net"] }
tokio-file = "0.11.1"
```

# Usage

See the `examples` directory in the repository.  In general, any program that's
already using `tokio` can add file I/O by using `tokio_file::AioFileExt` and
running the resulting futures in the tokio reactor.

# Platforms

`tokio-file` works on FreeBSD, using the `mio-aio` crate and Tokio's kqueue
reactor.  It does not work on Linux, macOS, or other BSDs.  The API could be
supported on Linux with a different backend (Linux libaio or io_uring and an
eventfd), but that is not implemented.

# License

`tokio-file` is primarily distributed under the terms of both the MIT license
and the Apache License (Version 2.0).

See LICENSE-APACHE, and LICENSE-MIT for details.

