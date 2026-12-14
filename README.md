# tigr-zstd

Zstandard (RFC 8878) decoder for Tigr: one-shot and sans-IO streaming decompression with output and window limits and XXH64 content checksum verification. Pure Tigr. It does not compress and does not support dictionaries. Tested on Windows x64.

## Install

```
daomai install tigr-zstd
```

## Quick start

```tigr
from zstd import zstd_decompress

def main() -> None:
    frame: list[int] = [0x28, 0xB5, 0x2F, 0xFD, 0x20, 0x04, 0x21, 0x00, 0x00, 84, 105, 103, 114]
    print(zstd_decompress(frame, 1024))    # [84, 105, 103, 114]

main()
```

Data is a `list[int]` of bytes (0 to 255). The second argument is the largest output you accept.

## Imports

| Import | Gives | Pages |
|---|---|---|
| `zstd` | `zstd_decompress`, `zstd_decoder`, `ZstdDecoder` | [One-shot](zstd/docs/one-shot.md), [Streaming](zstd/docs/streaming.md), [Limits](zstd/docs/limits.md) |

Full index: [zstd/docs/README.md](zstd/docs/README.md). Licence: [MIT](zstd/LICENSE-MIT) or [Apache-2.0](zstd/LICENSE-APACHE); see also the [upstream notice](zstd/LICENSE-UPSTREAM).
