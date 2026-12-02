Five questions, one door. `workspace`, `levels`, `slice`, `node`, `source`. Nothing else in the frontend talks to the core, so there is exactly one place where the client's assumptions about the protocol live.

The bridge asks the same questions of two hosts. Inside Tauri it uses IPC; in a browser it fetches from `sight serve`. Both return the same shapes, which means there is no web mode to keep in sync and no code path that only one host exercises. The frontend never learns which host it is running on, and that is the test of whether the protocol is real.

The shapes in this file are hand-written TypeScript. They are the contract, not a convenience, and a build step will generate them from the Rust types before they are allowed to drift.
