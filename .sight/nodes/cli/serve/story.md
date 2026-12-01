`serve` is not a second implementation. It is the same core behind five routes, with one request per connection and no cache, because a cache is a second copy of the truth and the truth is a folder.

`/api/slice` is the one that matters: it takes a level, a scope, and a viewport, and returns the same bytes the desktop window gets over IPC. The point of this file is that a bundle readable by a dumb HTTP client is a bundle any editor can read. If the protocol only worked inside one application, it would be a file format, not a protocol.

Path handling is the part with teeth. `safe_join` canonicalizes the resolved path and refuses anything that escapes the workspace root, so `/api/source?path=../../etc/passwd` is a 403 rather than a leak. Percent-decoding happens before that check, not after.
