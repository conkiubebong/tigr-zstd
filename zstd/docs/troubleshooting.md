# Troubleshooting

Errors are `ValueError`, with a message that starts with `tigr-zstd: `.

| Message | Cause and what to do |
|---|---|
| `invalid limits` | `max_output` is negative or `max_window` is below 1024. |
| `bad frame magic` | The input is not Zstandard, or there are extra bytes after the last frame. |
| `truncated zstd stream` | `finish()` was called in the middle of a frame or before any frame. Check that all input was fed. A few stray bytes after the last frame also give this error. |
| `output limit exceeded` | The data is larger than `max_output`. |
| `output limit exceeded or block too large` | A block passed `max_output`, the frame's declared size or the 128 KiB block maximum. |
| `frame window exceeds the allowed maximum` | Raise `max_window`; see [Limits](limits.md). |
| `dictionaries are not supported` | The frame was compressed with a dictionary. Compress it without one. |
| `content checksum mismatch` | The data was damaged. |
| `frame is longer than its declared content size`, `frame is shorter than its declared content size` | The frame header and the blocks disagree: damaged data. |
| `input item is not a byte` | A value passed to `feed` is outside 0 to 255. |
| `decoder already failed` | An earlier call raised. Create a new decoder. |

## Known issue: empty skippable frame at the end

A skippable frame with a zero-length payload that is the very last thing in the input is rejected with `truncated zstd stream`. Skippable frames with a payload, and empty ones followed by more input, are accepted.

## Other messages

Other messages name the part of the frame that is malformed (for example a truncated table or an invalid match offset) and mean the input is damaged.
