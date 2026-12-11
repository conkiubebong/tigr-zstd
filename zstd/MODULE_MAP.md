# Module map

## Capabilities

| Capability | API | Verified targets |
| --- | --- | --- |
| Streaming frame decode with output and window limits | `zstd_decoder`, `ZstdDecoder.feed`, `finish`, `finished`, `total_out` | windows-x64 |
| One-shot decode | `zstd_decompress` | windows-x64 |

## Source ownership

- `zstd.tg`: frame state machine, literals and sequences sections, FSE and Huffman tables.

## Dependencies

- `zstd.tg` -> `xxhash` (`tigr-xxhash`) for the content checksum.
