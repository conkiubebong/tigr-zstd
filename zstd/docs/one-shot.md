# One-shot decompression

`zstd_decompress(data: list[int], max_output: int) -> list[int]` decodes a complete input and returns all of its output.

- `data` may hold several frames back to back. Their output is concatenated, and skippable frames are passed over.
- `max_output` caps the total output of all frames, in bytes.
- The window limit is fixed at 8 MiB (8388608). For larger windows use a [streaming decoder](streaming.md).
- Any error, including truncated or empty input, raises `ValueError`.

## Decompress a file

The program writes a small frame first so that it runs on its own.

```tigr
import fs
from zstd import zstd_decompress

def main() -> None:
    fs.write_bytes("demo.zst", [0x28, 0xB5, 0x2F, 0xFD, 0x20, 0x04, 0x21, 0x00, 0x00, 84, 105, 103, 114])
    packed: list[int] = fs.read_bytes("demo.zst")
    plain: list[int] = zstd_decompress(packed, 10 * 1024 * 1024)
    fs.write_bytes("demo.txt", plain)
    print(len(plain))    # 4

main()
```

## Several frames

```tigr
from zstd import zstd_decompress

def main() -> None:
    first: list[int] = [0x28, 0xB5, 0x2F, 0xFD, 0x20, 0x04, 0x21, 0x00, 0x00, 84, 105, 103, 114]
    second: list[int] = [0x28, 0xB5, 0x2F, 0xFD, 0x20, 0x0A, 0x53, 0x00, 0x00, 97]
    both: list[int] = first[:]
    both.extend(second)
    print(len(zstd_decompress(both, 14)))    # 14

main()
```
