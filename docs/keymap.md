# Keymap

Sight binds **actions**, not keys. A keybinding, a palette entry, and a button all dispatch the same action. Contexts decide which action wins.

Two of these are worth separating, because they are not the same gesture and every editor that has both is clearer for it. **Back** walks the session: the places you were, in order, which the hierarchy cannot tell you. **Up** walks the hierarchy: the parent of what you are reading, which is derivable from the node id and is therefore always available, even on the first screen of a session. Obsidian's back and forward buttons are the first; its breadcrumbs plugin is the second, and it needs a plugin because a wiki link carries no type. Here the id is a path, so up is free.

## Contexts

```text
Workspace
  Pane
    Editor
    Map
    Story
  Palette
  Agent
```

A binding with context `Editor` beats one with context `Workspace`. User bindings beat defaults. Multi-stroke bindings are allowed (`⌘K` then `M`).

## Base presets

Sight ships presets for people who already have muscle memory:

- Sight (default)
- VS Code
- Zed
- JetBrains
- Vim / Helix (later)

The preset only changes bindings. Actions and contexts stay the same. This is the same approach Zed documents: one action model, several base keymaps.

## Core actions

| Action | macOS | Windows/Linux |
|---|---|---|
| Quick open file | `⌘P` | `Ctrl+P` |
| Command palette | `⌘⇧P` | `Ctrl+Shift+P` |
| Go to symbol in file | `⌘⇧O` | `Ctrl+Shift+O` |
| Go to definition | `F12` | `F12` |
| Find references | `⇧F12` | `Shift+F12` |
| Project search | `⌘⇧F` | `Ctrl+Shift+F` |
| Save | `⌘S` | `Ctrl+S` |
| Close tab | `⌘W` | `Ctrl+W` |
| Toggle sidebar | `⌘B` | `Ctrl+B` |
| Focus files / visual / narrative / code | `⌘1` … `⌘4` | `Ctrl+1` … `Ctrl+4` |
| Back / forward in history | `⌘[` / `⌘]` | `Alt+Left` / `Alt+Right` |
| Up one level | `Esc` | `Esc` |
| Undo / redo | `⌘Z` / `⌘⇧Z` | `Ctrl+Z` / `Ctrl+Shift+Z` |
| Select next occurrence | `⌘D` | `Ctrl+D` |
| Move line up/down | `⌥↑` / `⌥↓` | `Alt+↑` / `Alt+↓` |
| Duplicate line | `⇧⌥↓` | `Shift+Alt+↓` |
| Toggle comment | `⌘/` | `Ctrl+/` |
| Indent / outdent | `⌘]` / `⌘[` | `Ctrl+]` / `Ctrl+[` |

## Sight actions

| Action | macOS | Windows/Linux |
|---|---|---|
| Open visual layer for current feature | `⌘⇧M` | `Ctrl+Shift+M` |
| Open narrative layer for current subject | `⌘⇧U` | `Ctrl+Shift+U` |
| View picker | `⌘⇧V` | `Ctrl+Shift+V` |
| Open decisions | `⌘⇧D` | `Ctrl+Shift+D` |
| Open selected node in new window | `⌘↩` | `Ctrl+Enter` |
| Toggle agent panel | `⌘⇧A` | `Ctrl+Shift+A` |
| Copy agent brief | `⌘⇧B` | `Ctrl+Shift+B` |
| Run `sight check` | `⌘⇧K` | `Ctrl+Shift+K` |
| Follow link under cursor | `⌘click` / `F12` | `Ctrl+click` / `F12` |

## What 0.1 binds

The tables above are the target. These are the keys that work today, and the rest of the document is the plan for the ones that do not.

| Action | Key |
|---|---|
| Save the open file | `⌘S` |
| Undo / redo | `⌘Z` / `⌘⇧Z` |
| Find in file, next, previous | `⌘F`, `⌘G`, `⌘⇧G` |
| Fold / unfold | `⌘⌥[` / `⌘⌥]` |
| Indent / outdent | `Tab` / `⇧Tab` |
| Back / forward in history | `⌘[` / `⌘]` |
| Up one level | `Esc` |
| Open the selected node | `Enter` |
| Read the selected node without opening it | `Space` |
| Resize the reading pane | drag the splitter, or focus it and use `←` / `→` |

`⌘S` is bound above the default map in the editor, so it wins over the browser's save page. It is the only binding in the app that touches the disk.

## Rules

- Do not bind a single letter in `Editor` context. Letters belong to text input.
- Use chords for infrequent Sight actions; reserve `⌘⇧` for layer and panel toggles.
- A binding must be discoverable in the palette with its current key.
- Every action has an id (`map.open`, `story.open`, `agent.brief`) and a label.
- A keymap conflict is a startup diagnostic, not a silent override.

## References

- Zed key bindings: contexts, actions, presets, chords. <https://zed.dev/docs/key-bindings>
- VS Code default keybindings: the baseline most developers already know.
- CodeMirror 6 keymap: the editor layer; Sight adds a command layer above it.

We copy conventions, not code. The keymap is data, and the action registry is the contract.
