Sight runs two runtimes because the work has two different shapes.

The Rust host owns everything that must outlive a window: the workspace, git, `.sight` parsing, language-server processes, agent processes, and the window registry. It can spawn a process, bind a socket, and survive a webview reload. It also owns the trust boundary. A command from `workspace.toml` does not run until the host has an approval for that workspace and that command hash.

The webview owns everything that must respond at frame speed: CodeMirror, the map canvas, the story pane, and the command palette. It is where a keystroke becomes a selection and a drag becomes a viewport.

The boundary between them is small on purpose. Commands go down; events go up. The UI never reads a file directly, and the host never renders a pixel. When the webview crashes, the workspace survives. When a language server hangs, the host can kill it without taking the editor with it.
