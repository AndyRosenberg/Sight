`listen` binds one local socket per workspace and reads newline-delimited envelopes from it. It coalesces bursts, then emits `sight:event` to the webview. It never carries state, only a subject and a path.

The socket is the only thing in the app that waits for another process, and it waits on a connection, not on a clock. A new connection begins with a state read, so a dropped channel is repaired by reading the bundle.

The visual layer refetches the affected resource. A missed event leaves the workspace correct on disk and only the picture slightly behind.
