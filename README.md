# tigr-zstd

Zstandard (RFC 8878) decoder for Tigr. Sans-IO: feed chunks as they arrive, get the bytes of each completed block. Frames (also concatenated and skippable), raw, RLE and compressed blocks, Huffman-coded literals (one and four streams, treeless reuse), FSE sequence tables (predefined, RLE, compressed, repeat), repeat offsets and the XXH64 content checksum.

Not supported yet: dictionaries (a frame with a dictionary ID raises `ValueError`) and compression. Brotli is not implemented.

## Install

```sh
daomai install tigr-xxhash
daomai install tigr-zstd
```

## Use

```tigr
from zstd import zstd_decoder, zstd_decompress

frame: list[int] = [0x28, 0xB5, 0x2F, 0xFD, 0x20, 0x04, 0x21, 0x00, 0x00, 84, 105, 103, 114]
assert zstd_decompress(frame, 4) == [84, 105, 103, 114]

decoder = zstd_decoder(1000000, 8388608)   # total output cap, largest window a frame may declare
out: list[int] = []
for byte in frame:                          # any chunking
    out.extend(decoder.feed([byte]))
decoder.finish()                            # ValueError if the input stopped inside a frame
assert out == [84, 105, 103, 114] and decoder.finished()
```

`zstd_decoder(max_output, max_window)`: both limits are required. `max_output` is enforced before bytes are produced (also against a frame's declared content size, so a 20-byte header cannot make the decoder allocate gigabytes). `max_window` rejects frames that declare a larger window (default in `zstd_decompress` is 8 MiB; every byte of history costs 8 bytes in `list[int]`). Block sizes, literal and sequence bounds, offsets, Huffman and FSE tables, and checksums are validated; anything wrong raises `ValueError` and leaves the decoder failed.

## Design

- Sans-IO and block granular: input is buffered until a whole block is available, because the entropy streams are read backwards from the block end. Memory is bounded by the window plus 128 KiB blocks.
- Sequences are executed as they are decoded instead of being collected first, which avoids a second pass and an intermediate list.
- History is kept in a single list that is trimmed to the window plus one block.

## Measured

Native `--release`, Windows x64, level 3 and 19 frames of libzstd: 8 to 12 MB/s decompression (English text 200 KB: 12.5 MB/s) against 245 to 430 MB/s for libzstd and about 77 MB/s for the Rust `ruzstd` decoder on the same frames (`tests/bench.tg`, `tests/reference/rust/zstdref bench`).

## Test

```sh
cargo run --release --manifest-path tests/reference/rust/zstdref/Cargo.toml -- ref CORPUS OUT   # libzstd frames; CORPUS is made by ../tigr-deflate/tests/reference/go/zref corpus
daomai build tests/differential.tg --path . --path ../tigr-xxhash --release -o d && ./d CORPUS OUT
daomai build tests/test_zstd.tg --path . --path ../tigr-xxhash --release -o t && ./t
```

Last run (windows-x64): 455 libzstd frames (34 inputs including empty, zeros, random, text, periodic and far-copy data; levels -5, 1, 3, 9, 19 and 22, with and without content checksum, and streamed frames without a declared size) decoded byte-exact; 182 chunked decodes with chunk sizes 1, 777 and 65536; 900 mutated real frames decoded or raised `ValueError` without a fault; unit tests for hand-made frames, damage, limits and prefixes passed.

## Origin

Implemented from RFC 8878. The FSE table construction, Huffman table construction, literal and sequence section parsing and the offset history follow the MIT-licensed `ruzstd` 0.8.3 (https://github.com/KillingSpark/zstd-rs; license in `LICENSE-UPSTREAM`). libzstd is used only to produce test frames.

[LICENSE-APACHE](LICENSE-APACHE), [LICENSE-MIT](LICENSE-MIT), [LICENSE-UPSTREAM](LICENSE-UPSTREAM)
