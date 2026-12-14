# tigr-zstd documentation

- [One-shot decompression](one-shot.md): a whole buffer or file in one call.
- [Streaming decompression](streaming.md): feeding input in chunks.
- [Limits and untrusted input](limits.md): output limit, window limit, checksums.
- [Troubleshooting](troubleshooting.md): what each error means.
- [Architecture](architecture.md): format coverage, internals, tests.

Every function takes and returns bytes as a `list[int]` with values 0 to 255. The module decompresses only, and frames that need a dictionary are rejected.

## Platforms

Verified on Windows x64. Other targets have not been verified.

## Where the code is

The [module map](../MODULE_MAP.md) lists the capabilities, the source file and the dependency (`tigr-xxhash`).
