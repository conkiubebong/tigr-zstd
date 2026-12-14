# Streaming decompression

`ZstdDecoder` is a sans-IO state machine: you read the bytes from wherever they come and pass them in. Chunks may be split at any point.

```tigr
from zstd import ZstdDecoder, zstd_decoder

def main() -> None:
    frame: list[int] = [0x28, 0xB5, 0x2F, 0xFD, 0x20, 0x04, 0x21, 0x00, 0x00, 84, 105, 103, 114]
    dec: ZstdDecoder = zstd_decoder(10 * 1024 * 1024, 8 * 1024 * 1024)
    out: list[int] = []
    pos: int = 0
    while pos < len(frame):
        out.extend(dec.feed(frame[pos:pos + 5]))
        pos += 5
    dec.finish()
    print(out)                 # [84, 105, 103, 114]
    print(dec.finished())      # True
    print(dec.total_out())     # 4

main()
```

## API

`zstd_decoder(max_output: int, max_window: int) -> ZstdDecoder` creates a decoder. `max_output` must be 0 or more and `max_window` at least 1024, otherwise it raises `ValueError`. See [Limits](limits.md).

| Method | Does |
|---|---|
| `feed(data: list[int]) -> list[int]` | Takes more input and returns the output of every block it completes. The result may be empty. |
| `finish() -> None` | Call once after the last chunk. Raises `ValueError` if the input did not end at a frame boundary, or held no frame. |
| `finished() -> bool` | `True` at a frame boundary after at least one complete frame. |
| `total_out() -> int` | Bytes decoded so far, over all frames. |

A decoder accepts one frame after another, so `finished()` being `True` does not stop you from feeding the next frame.

## Errors

After `feed` or `finish` raises, the decoder stays failed: later calls to either raise `ValueError`. Create a new decoder to start again. A `feed` call that raises returns none of the output from that call.

Output is returned block by block, but a frame's checksum and declared size are only fully checked at its end. Do not treat streamed output as verified until `finish()` returns.
