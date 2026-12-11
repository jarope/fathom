# Changelog

What changed in each version of Fathom. The newest is at the top. The
release script uses the section for the version it's building as the release
notes (and the text shown in the in-app update card), so keep each section
short and written for people who use Fathom.

## 0.39.0 — 2026-12-10

- **Fathom as your default file browser**: Preferences → General → Default
  file browser → Make Fathom the Default. Then "Show in Finder" in other
  apps shows the item in Fathom, in the tab already showing its folder or
  a new one. Give Back to Finder undoes it. Apps that are already open
  notice the change when they next start. Fathom's own Reveal in Finder
  still goes to Finder. macOS keeps opening folders (from the Desktop, the
  Dock or other apps) and Open / Save dialogs for Finder; no app can take
  those over. Fathom is also in Open With for folders, and opens folders
  dropped on its Dock icon.
- **UK dates**: Preferences → Dates → UK shows 03/12/2026 14:05. The
  Relative style now gives older dates day-first too (3 Dec 2026).
- Fixed: after dragging files out to another app, the file list no longer
  scrolls after the mouse when you come back. It stays on your selection.
- Fathom is now signed with its own certificate, the same for every
  release. After this update, macOS may ask you once more to allow Full
  Disk Access (System Settings → Privacy & Security); from then on,
  permissions you give Fathom are kept when it updates.

## 0.38.0 — 2026-12-10

- **Markdown reader**: press Space on a Markdown file (or choose Read from
  the right-click menu) to read it rendered, in Fathom's own colours:
  headings, tables, task lists, code and pictures. Longer documents get an
  outline down the side, so you can jump to a heading. Links to other
  Markdown files open in the reader (⌘[ goes back), links to other files
  select them in the pane, and web links open in your browser. The page
  reloads when the file changes and keeps your place. Space or Esc closes
  it. The Information panel shows the start of the document, with a Read
  button. To keep Quick Look on Space instead, turn the reader off in
  Preferences → Show.

## 0.37.0 — 2026-11-26

- **Theme maker**: Preferences → Colour theme → New Theme… makes your own
  colour theme, and Edit… changes one you've made or imported. Light and
  dark versions each get a row per colour, with a colour picker, a hex field
  and Auto (Fathom works it out from the background and text). The whole
  window previews it as you go, with a small sample file list in the
  dialog. Text colours show how readable they are (contrast rating), and
  Start from… copies any built-in or imported theme as a starting point.
  Export… saves a theme file to share, which Import Theme… reads back.
- Pressing Esc or Return in a dialog opened from Preferences (such as
  Import Theme) no longer also closes Preferences.

## 0.36.0 — 2026-11-26

- **Open Terminal Here uses the terminal panel**: from the right-click
  menus, the sidebar or ⌥⌘T, the panel opens with its shell in that folder.
  Open in Warp (or whichever terminal app you've chosen in Preferences) sits
  just below it, and server folders still open in your terminal app.
- The toolbar has a terminal panel button beside the Information panel one.
- Switched-on toolbar buttons (folder shelf, sidebar, information panel,
  terminal, hidden files) are now filled like the active view, instead of a
  faint highlight that could look dimmer than off.

## 0.35.2 — 2026-11-26

- Release builds no longer contain file paths from the machine that built
  them. No change to how Fathom works.

## 0.35.1 — 2026-11-25

- The terminal panel has a close button (×, top right), and its right-click
  menu has Hide Terminal Panel. The shell keeps running while hidden, and
  ⌃` or F4 still shows and hides it.

## 0.35.0 — 2026-11-25

- **Servers (SFTP), built in**: ⌘K Connect to Server now takes
  `sftp://host`, `user@host` or a host from your ~/.ssh/config, and the
  server joins a new Servers section in the sidebar. Browse it like any
  folder — every view, breadcrumbs, filter, twin panes, tabs — and it
  refreshes by itself. Logging in uses your Mac's own ssh, so your keys,
  agent and config work as in Terminal; passwords, new-server fingerprints
  and key passphrases are asked in Fathom (passwords can be kept in the
  Keychain), and a server whose key has changed is refused.
- **Copy and move to and from servers**: F5 / F6, drag between panes,
  ⌘C / ⌘V and Copy to / Move to all work both ways, with the usual progress
  card, Cancel and Keep both / Replace / Skip / Merge. Uploads only appear
  under their real name once complete, and replacing on a server (which has
  no Bin) deletes the old copy only after the new one has fully arrived.
  Transfers involving a server can't be undone.
- **Work on server files directly**: new folder / file, rename (⌘Z undoes),
  and Delete — which asks first, as servers have no Bin. Double-click a
  server file to open it in its app: each save uploads back by itself, and
  if someone changed the server's copy meanwhile you choose whether to
  replace theirs, save yours as a copy, or not upload.
- **Command blocks in the terminal panel** (zsh): each command and its
  output read as one block, failed commands are marked with their exit code
  (and in the scrollbar), ⌘↑ / ⌘↓ jump between commands, ⇧⌘C copies the last
  command's output, and right-click offers Copy Command, Copy Output and
  Select Output for the block under the pointer. Your own zsh setup and
  prompt load as usual; switch it off in Preferences.
- When the terminal follows the file pane (zsh), it now changes folder quietly
  and redraws the prompt instead of typing a `cd` command, and anything
  you'd half-typed stays.
- **Copy Path** (⌥⌘C) for the selection, or the folder when nothing is
  selected; rebindable in Preferences › Shortcuts.
- The terminal panel has a footer strip, so its last line no longer runs off
  the bottom of the screen in full screen.
- The title bar, toolbars and status bars now follow the Glass setting.
- Fixed: file names could show through a thin gap above the folder shelf.
- "Add to Places" is now "Add to Favourites".

## 0.33.0 — 2026-11-25

- **Usage view** (⌥⌘4, or the new View button): see what's taking the space.
  Every item shows its real size on disk, biggest first, with a bar for its
  share of the folder or the whole disk. Put it in one half of the twin pane
  to find big folders and tidy them up in the other.
- **Favourites your way**: drag sidebar favourites into any order, Home and
  Desktop included, or remove them. Right-click for Move to Top and Restore
  Standard Folders.
- **14 new colour themes**: dark (Graphite, Midnight Ink, Ember, Evergreen,
  Aubergine, Harbour, Obsidian), mid tones that are easier on the eyes
  (Dusk, Stone, Overcast, Parchment Dim), Sage Mist, and two retro terminals,
  Phosphor and Amber, with a pixel font and CRT glow.

## 0.32.0 — 2026-11-20

- **Terminal panel** (⌃`, F4, or right-click empty space): your shell under the files. It follows the folder
  you're in, and a `cd` in the shell takes the pane along. Resizable, keeps
  running while hidden, ⌘K clears.

## 0.31.0 — 2026-11-20

- **Folder tree** (⌥⌘S / F7): the sidebar switches between Places and a folder
  tree that follows where you are. Keyboard and drag & drop work in it.

## 0.30.0 — 2026-11-20

- **Recent** in the sidebar (⇧⌘O): the last 15 folders you were in.
- **Connect to Server** (⌘K): SMB, AFP, NFS or WebDAV, with macOS's own
  login and Keychain; remembers your last servers. Network shares get their
  own icon in the sidebar.

## 0.29.0 — 2026-11-20

- **New from Template** (right-click): files and folders in `~/Templates`
  become one-click new items. Fathom can set the folder up with starter
  templates; Preferences → General can point it somewhere else.

## 0.28.0 — 2026-11-20

- **The Bin** in the sidebar: browse it, **Put Back** items to where they
  came from (including things you binned in Finder), **Delete Immediately**
  and **Empty Bin**. Drop files on it to bin them. Needs Full Disk Access.

## 0.27.3 — 2026-11-20

- After an update, Fathom says so: a small card on the first launch with a
  link to what's new.
- Preferences → General → Updates shows which version you have.

## 0.27.2 — 2026-11-20

- **New app icon**: a sounding line dropping through stacked folders.

## 0.27.1 — 2026-11-20

- Fixed: the folder shelf showed plain blue folder symbols instead of the
  real Finder icons (yellow folders, Downloads, apps, custom icons).

## 0.27.0 — 2026-11-20

- **Updates**: Fathom checks GitHub once a day and shows a small card when a
  new version is out: *Install & Relaunch*, *Skip This Version* or close it.
  Downloads are verified against Fathom's signing key before anything is
  replaced. Preferences → General → Updates turns it off or checks now.
- **Full Disk Access help**: opening a folder macOS keeps private (Mail,
  Safari, Time Machine…) explains why and opens the right Settings page.
- macOS permission prompts (Desktop, Documents, Downloads, external and
  network drives, asking Finder to use the Bin) now say what Fathom needs
  them for.
- Releases are universal (Apple Silicon and Intel).

## 0.26.0 — 2026-11-20

- **Colour themes**: one for light mode, one for dark. Solarized, Nord,
  Dracula, Gruvbox and Catppuccin built in; import base16 schemes, VS Code
  colour themes or Fathom theme files.
- **Custom accent colour** — any colour from the colour picker.
- **Recent searches** under the search box, with × to forget one.
- Fixed: rows could peek through a thin gap between the pinned folder shelf
  and the column header.

## 0.25.0 — 2026-11-20

- **Scroll-wheel controls**: scroll over the zoom (Aa) button to zoom; over
  the icon-size slider, or pinch / ⌘-scroll over the grid, to size icons.
- **Folder shelf** stays pinned while the files scroll; pinch / ⌘-scroll
  sizes its folders; sideways scrolling (trackpad, a mouse's side wheel,
  ⇧-scroll) moves along it.
- Fathom is now free software under the GNU GPL v3 or later.

## 0.24.0 — 2026-11-20

- **Information panel** (F11 / ⌘P): picture, details and Spotlight facts for
  the selection, folder sizes on demand. Replaces the preview dock.
- **Open Location** (⇧⌘R) for search results and expanded rows; hold ⌥ (or
  ⌥⇧⌘R) to open it in the other pane.
- Fixed: pictures in the Columns preview and Get Info could stay as plain
  symbols.

## 0.23.0 — 2026-11-20

- Real **Finder icons** in Details and Columns rows (app icons, special and
  custom folder icons). Preferences can switch back to simple symbols.

## 0.22.0 — 2026-11-20

- **Get Info** (⌘I): kind, size (folders counted in the background), dates,
  Spotlight facts, tags, default app and permissions.

## 0.21.0 — 2026-11-19

- **Columns view** (⌥⌘3), Finder style, with a preview column.

## 0.20.0 – 0.20.1 — 2026-11-19

- **Grid view** (⌥⌘1) with Quick Look thumbnails and an icon-size slider;
  rubber-band selection.
- Copy to ▸ / Move to ▸ menus with an in-app folder picker.
- Drag & drop rebuilt: pane to pane, and out to other apps, works reliably.
- Column dividers resize the column on their left.

## 0.19.0 — 2026-11-19

- New display engine: huge folders stay smooth. Details view with folders
  that expand in place, choosable and resizable columns, per-folder sorting.

## 0.18.0 — 2026-11-19

- Visual redesign: neutral greys, one accent colour, macOS glass.

## 0.17.0 — 2026-11-19

- Your own right-click **actions**, **Preferences** (⌘,) and a **shortcut
  editor**.

## 0.16.0 — 2026-11-19

- **Git** status badges, branch chip, Commit… and Push.

## 0.15.0 — 2026-11-18

- **Spotlight search** (names or contents, here or the whole Mac), query
  filters (kind:, modified:, size:, tag:) and saved searches.

## 0.14.0 — 2026-11-18

- Finder **tags**, **Open With**, **Share** and real **Quick Look**.

## 0.13.0 — 2026-11-18

- Drag & drop with other apps, Redo, and Put Back from the Bin.

## 0.11.0 – 0.12.0 — 2026-11-18

- Copies and moves in the background with progress and cancel; the
  "already exists" dialog; Finder clipboard; compress / extract; batch
  rename; window zoom.

## 0.8.0 – 0.10.0 — 2026-11-18

- Dolphin-style essentials: Places sidebar, tabs, breadcrumbs, folder shelf,
  auto-refresh, session restore.

## 0.6.0 – 0.7.0 — 2026-07-28

- First versions: a lean twin-pane file manager for macOS; column sorting.
