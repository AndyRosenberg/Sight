The window asks the bridge and the bridge asks the host. Every question in the app goes through that one file, so there is exactly one place where the client's guess about the protocol lives, and swapping Tauri IPC for an HTTP call changes nothing above it.

The alternative — components calling `invoke` directly — reads shorter in each component and puts the protocol in forty files. The bridge is the reason a second client is a weekend rather than a rewrite.
