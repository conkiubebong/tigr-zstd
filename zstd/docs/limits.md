# Limits and untrusted input

A small compressed input can expand to a very large output. Both limits raise `ValueError` when exceeded.

| Limit | Meaning | `zstd_decompress` | `zstd_decoder` |
|---|---|---|---|
| Output | Total bytes over all frames | `max_output` | `max_output` |
| Window | Largest window a frame may declare | 8 MiB, fixed | `max_window`, at least 1024 |

A single-segment frame has no separate window field: its window is its content size. Such a frame with more than 8 MiB of content is therefore rejected by `zstd_decompress` whatever `max_output` is. Use a decoder with a larger `max_window`.

The window limit also bounds how much history the decoder keeps between `feed` calls. The output of one `feed` call is held in full until the call returns, so `max_output` is what bounds it.

## Handling a rejection

```tigr
from zstd import zstd_decompress

def main() -> None:
    frame: list[int] = [0x28, 0xB5, 0x2F, 0xFD, 0x20, 0x0A, 0x53, 0x00, 0x00, 97]
    try:
        zstd_decompress(frame, 9)
    except ValueError as e:
        print(str(e))    # tigr_zstd: output limit exceeded

main()
```

## Checksums

If a frame carries a content checksum (the low 32 bits of XXH64), it is verified at the end of the frame. A frame without one gets no integrity check beyond the format rules. A checksum detects corruption; it does not authenticate the sender.
