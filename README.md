<p align="center"><img src="docs/logo.png" alt="mynotes logo: a fennec fox hugging a notebook" width="160"></p>

# mynotes

[![Vibecoding Convention](https://img.shields.io/endpoint?url=https://raw.githubusercontent.com/ikarys/mynotes/main/audit/status.json)](VIBECODING.md)

A Windows and Linux notepad that opens in about 0.3 s, waits in the tray at 0 % CPU and remembers your notes without files: rich text, pasted images and mind maps, local only. Built with Tauri 2 and Svelte 5.

**[Download](https://github.com/ikarys/mynotes/releases/latest)** for Windows (2.9 MB installer) or Linux (AppImage, .deb) · [Website](https://ikarys.github.io/mynotes/)

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/assets/screenshots/note-dark.png">
  <img src="docs/assets/screenshots/note-light.png" alt="A note with a checklist and a JSON code block, notes list grouped by day." width="100%">
</picture>

Measured: opens in 324 ms (median of 7 launches, Windows 11, commit af44dda after v0.3.0), 0 % CPU at rest, 6.1 MB app, 2.9 MB installer; method in [VERIFICATION.md](VERIFICATION.md).

## Install

Download from [Releases](https://github.com/ikarys/mynotes/releases):

### Windows 10/11, x64

- `…-setup.exe` installs for the current user (no admin rights), adds a Start menu entry and an uninstaller. Uninstalling removes the app, its shortcuts and its autostart entry. Your notes are kept unless you tick "Delete the application data".
- `…-portable.exe` runs from anywhere, nothing installed.

Both are unsigned, so Windows SmartScreen warns on first launch: click "More info", then "Run anyway". `SHA256SUMS` lets you check the download.

### Linux, x86_64

- `…-linux-x86_64.AppImage` runs from anywhere: make it executable, then run it. It updates itself from the app's … menu.
- `…-linux-amd64.deb` is a Debian/Ubuntu package. Install with `sudo apt install ./mynotes-…-linux-amd64.deb`. Updates are downloaded as a new .deb; the app opens the download page when an update is out.
- Requires a distribution at least as recent as Ubuntu 22.04 (glibc 2.35 or newer), x86_64. The AppImage needs FUSE 2 (`libfuse2` on Ubuntu 22.04+, `libfuse2t64` on 24.04).
- Linux files are not code-signed; `SHA256SUMS` in the release lets you check the download.
- The global shortcut (Ctrl+Alt+Space) works on X11 sessions only, not Wayland; on GNOME the tray icon needs the AppIndicator extension.
- Notes are stored in `~/.local/share/ovh.iks-homelab.mynotes`.

## Use

### Notes

The notes list on the left shows every note: pinned notes first, then your sections, then the rest grouped by day. The + at its top, or a double-click on its empty space, creates a note; the folder button on a note moves it to a section (leave the name empty to remove it). The icon at the bottom of the left bar hides the list.

| Shortcut | Action |
| --- | --- |
| <kbd>Ctrl</kbd>+<kbd>N</kbd> | New note |
| <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>M</kbd> | New mind map |
| <kbd>Ctrl</kbd>+<kbd>W</kbd> | Close the note |
| <kbd>Ctrl</kbd>+<kbd>Tab</kbd> | Next note in the list |
| <kbd>Ctrl</kbd>+<kbd>P</kbd> | Find a note (full-text search) |
| <kbd>Ctrl</kbd>+<kbd>O</kbd> | Open a `.md` or `.txt` file as a new note |
| <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>S</kbd> | Save the note as Markdown or plain text |
| <kbd>Ctrl</kbd>+<kbd>F</kbd> | Find text in the note |
| <kbd>Ctrl</kbd>+<kbd>H</kbd> | Find and replace |
| <kbd>Ctrl</kbd>+<kbd>,</kbd> | Open settings |
| <kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>Space</kbd> | Show or hide the window (changeable) |

Hover a note in the list to pin it to the top, lock it against deletion (it stays editable) or move it to the trash. Closing a note keeps it in the list. `Move to trash` in the `…` menu hides it. The Trash (left bar) restores it or erases it for good, and notes left there are erased after 30 days.

Select text to format it; paste images or Markdown directly.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/assets/screenshots/image-dark.png">
  <img src="docs/assets/screenshots/image-light.png" alt="A meeting note with the pasted app icon between a paragraph and a checklist." width="100%">
</picture>

A <code>```markdown</code> code block has a Preview button to switch between its source and the rendered result. A code block's language (Markdown, JSON, YAML) can be changed from the selector at its top right; JSON and YAML are coloured.

Notes are saved automatically in `%APPDATA%\ovh.iks-homelab.mynotes` (`mynotes.db` and an `images` folder).

### Mind maps

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/assets/screenshots/mindmap-dark.png">
  <img src="docs/assets/screenshots/mindmap-light.png" alt="A mind map titled Q1 side projects with four coloured branches." width="100%">
</picture>

<kbd>Tab</kbd> adds a child, <kbd>Enter</kbd> a sibling, <kbd>F2</kbd> renames, right-click for more. The `…` menu copies the note as Markdown and exports a mind map as PNG.

### Find

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/assets/screenshots/search-dark.png">
  <img src="docs/assets/screenshots/search-light.png" alt="The quick switcher open over a note, listing the notes that match the search." width="100%">
</picture>

<kbd>Ctrl</kbd>+<kbd>P</kbd> finds a note (full-text search). <kbd>Ctrl</kbd>+<kbd>F</kbd> finds text in the note. <kbd>Ctrl</kbd>+<kbd>H</kbd> finds and replaces.

### Window, settings and updates

<kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>Space</kbd> (changeable in Settings) shows or hides the window from anywhere, even when minimized; closing the window keeps mynotes in the tray. The window reopens at the size and place you left it.

Settings (<kbd>Ctrl</kbd>+<kbd>,</kbd>) holds the theme, the font and size of note text, the show/hide shortcut, the update check and the data folder.

When a new version is out, the `…` menu shows `Update to vX`: the installed app updates and restarts itself, the portable exe opens the download page. The check runs a few seconds after start; turn it off in Settings.

## Develop (from WSL)

Needs Node 22+, Rust with the `x86_64-pc-windows-msvc` target, `cargo-xwin`, `clang`, `lld`, `llvm` and `just`.

```
npm install
just dev     # Vite in WSL + debug Windows exe with hot reload
just test
just lint
just build   # release exe
```

The screenshots are regenerated from the built UI with a mocked backend, see `scripts/screenshot-mock.js`.

AI assistance: this project is written with AI help, see [VIBECODING.md](VIBECODING.md).

How it is built and verified: [VERIFICATION.md](VERIFICATION.md).
Security: [SECURITY.md](SECURITY.md).

Licence: MIT.
