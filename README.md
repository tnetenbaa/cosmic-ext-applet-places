# cosmic-applet-places

A lightweight Rust panel applet for the COSMIC desktop environment. It adds a **Places** button to your panel; clicking it opens a popup menu listing **Home** and all visible subfolders inside `$HOME` (including symlinked folders), sorted alphabetically. Clicking any folder opens it with `xdg-open` and closes the popup.

## Build Prerequisites

On Pop!_OS / Ubuntu / Debian:

```bash
sudo apt install just libwayland-dev libxkbcommon-dev pkg-config rust-all
```

## Build & Install

### System-wide (recommended so COSMIC finds the binary directly)

```bash
just install
```

### User-local

```bash
just install-user
```

(If `~/.local/bin` is not in the session's `PATH`, update `Exec=` in `~/.local/share/applications/com.example.CosmicAppletPlaces.desktop` to the full path of `cosmic-applet-places`.)

## Add to Your Panel

1. Open **Settings → Desktop → Panel → Configure panel applets**.
2. Find **Places** and add it to your panel.
3. Log out and back in if it does not immediately appear in the applet list.

## Notes

- Hidden folders (names starting with `.`) are skipped.
- The folder list refreshes every time you open the popup.
- Because `libcosmic` is tracked directly from its Git repository, if a future upstream update changes a method signature or `theme::Button` variant name, check the first-party applets in `pop-os/cosmic-applets` and update the matching call in `src/app.rs`.
- To customize the App ID (for example, before packaging), update `APP_ID` in `src/app.rs`, `appid` in `justfile`, and the filenames/IDs inside `resources/`.
