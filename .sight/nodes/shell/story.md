The shell is the only part of Sight that knows it is a desktop app. It starts the Tauri host, opens the last workspace, and gives every other domain a place to run.

Windows are addressed by subject, not by document: the workspace window, a node window, a code window. The shell owns the registry that maps one to the other and rebuilds it on launch. It also owns the command registry, so a keybinding in the editor and a button in the palette resolve to the same command.

Everything below the shell can be tested without a window. The shell stays thin on purpose.
