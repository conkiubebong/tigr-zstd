# tigr-zstd

Zstandard (RFC 8878) decoder for Tigr: sans-IO streaming frames with configurable output and window limits, XXH64 content checksum verification. No dictionary support. Pure Tigr, no native code.

## Install

```
daomai install tigr-zstd
```

## Quick start

```tigr
import zstd

# Decompress a complete zstd frame in one call
data: list[int] = read_file_bytes("archive.zst")
plain: list[int] = zstd.zstd_decompress(data, 10 * 1024 * 1024)

# Streaming decompression
dec: zstd.ZstdDecoder = zstd.zstd_decoder(10 * 1024 * 1024, 8 * 1024 * 1024)
while has_more_input():
    chunk: list[int] = read_next_chunk()
    out: list[int] = dec.feed(chunk)
    write_output(out)
dec.finish()
```

## API

### `zstd_decompress(data: list[int], max_output: int) -> list[int]`
Decode one or more concatenated frames from `data`. Raises `ValueError` if the output exceeds `max_output` bytes or if any error is detected.

### `zstd_decoder(max_output: int, max_window: int) -> ZstdDecoder`
Create a streaming decoder. `max_output` caps the total output across all frames; `max_window` caps the window size a single frame may declare (minimum 1024). Both violations raise `ValueError`.

### `ZstdDecoder`
Sans-IO streaming state machine.

- `feed(data: list[int]) -> list[int]` — decode more input and return the output of every block it completes. Call repeatedly as chunks arrive.
- `finish() -> None` — verify that the input ended at a frame boundary; raises `ValueError` if the stream is truncated.
- `finished() -> bool` — `True` when positioned at a frame boundary after at least one complete frame.
- `total_out() -> int` — total bytes produced so far.

### `Fse`
FSE (Finite State Entropy) decoding table. Used internally.

### `Huff`
Huffman decoding table. Used internally.

## Platform support

| Platform | Status |
|----------|--------|
| Windows x64 | ✅ |
| Linux x64 | ❌ |
| Android ARM64 | ❌ |

## License
MIT or Apache-2.0 — see LICENSE files.
