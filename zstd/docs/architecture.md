# Architecture

## Format coverage

Implemented from RFC 8878:

- frames, concatenated frames and skippable frames;
- raw, RLE and compressed blocks;
- Huffman and FSE entropy coding, repeat offsets;
- the XXH64 content checksum.

Not implemented: compression and dictionaries.

The structure of the table builders and the sequence executor follows the MIT-licensed [`ruzstd`](https://github.com/KillingSpark/zstd-rs) crate, 0.8.3; see the [upstream notice](../LICENSE-UPSTREAM).

## Internals

Everything is in [`__init__.tg`](../__init__.tg). `ZstdDecoder` collects input until the next unit (frame header, block header, block body or checksum) is complete, then decodes it into a history buffer that also serves as the match window. `feed` returns the new part of that buffer and drops history that is older than the window.

The file also defines `Fse` (FSE decoding table), `Huff` (Huffman decoding table) and the code tables `LL_BASE`, `LL_BITS`, `ML_BASE`, `ML_BITS`, `LL_DEFAULT`, `ML_DEFAULT`, `OF_DEFAULT`. They are internal to the decoder and not meant to be used directly.

The only dependency is `Xxh64` from `tigr-xxhash`.

## Tests

The tests are in `tests/` of the repository, not in the installed package. With `tigr-xxhash` checked out next to the repository:

```
daomai run tests/test_zstd.tg --path . --path ../tigr-xxhash
```

- `tests/test_zstd.tg`: hand-made frames, damaged input, limits and mutation fuzzing.
- `tests/differential.tg CORPUS ZSTDIR`: decodes frames written by libzstd and compares them with the originals. `tests/reference/rust/zstdref` makes the frames; the corpus comes from `tigr-deflate/tests/reference/go/zref`.
- `tests/bench.tg FILE ROUNDS`: decompression throughput.
