# Changelog

## 2.0.0 — unreleased

### Releases you can download

- Every tagged version builds an **AppImage** and a **.deb** on GitHub.
- The loader stubs are built from source; no prebuilt .exe files in the repo.
- CI builds the frontend and runs the Rust and loader tests on every push.
- **Self-updates**: the AppImage checks for a new signed release at startup
  and offers to update and restart.

### Neutron builds, built in

- **Compat Tools → Neutron downloads** lists the Mythix Neutron builds published
  on Mythix Build's GitHub releases and installs one in a click, checking its
  SHA256 when the release has one. Builds can be .zip or .tar.xz/.gz/.zst.
- **Pin a game to a build**: a pinned game always launches with that build,
  wherever it's installed. If the build is missing, the config panel and the
  launch error say which one and where to get it.

### Library

- Sort the library by name, recently played, most played or recently added.
- **Collections**: tag games (Racing, Co-op, Backlog…) in their config and
  filter the library by collection.
- Play sessions now record when a game was last played.
- **Import from Heroic**: add the Windows games you installed through Heroic
  (GOG, Epic, Amazon) with their exe found for you. A Proton-style Heroic
  prefix is kept, so saves and settings come along. Native and Flatpak Heroic.

### Fixes

- Page headers wrap onto a second row in narrow windows, so the import
  page's Rescan button is no longer cut off.
- Settings shows the launcher's version, for bug reports.
- The AppImage loads GIO modules only from itself, so newer distros' gvfs no
  longer fails with `undefined symbol: g_task_set_static_name`.

### Docs

- README links point at the right repos, the duplicated controller table is
  gone, and there's a Download section. New CONTRIBUTING and bug report template.

## 1.1.5 — 2026-12-08

### Loader wording

- The import views, the custom-folder import and their tooltips now say
  **loader profile** instead of **mythix-loader profile**.
- The container hint in the game config points to the Compatibility Tools tab
  for downloading and installing containers and runtimes.

### Security

- The Content Security Policy no longer allows `unsafe-eval`; nothing in the
  launcher uses `eval`.

## 1.1.4 — 2026-10-26

### Neutron diagnostics in Compat Tools

- Each Neutron tool in **Compat Tools** now has **Run diag**: the full resolved
  launch configuration Neutron would use (distribution, bundled DXVK/VKD3D-Proton,
  Steam, VR, NVIDIA, Sony controllers, Mono/Gecko, sync backend, prefix, container,
  wrappers and the Neutron-managed environment), without launching a game.
- Rows are colour-coded: problems in coral, optional or expected-missing states in
  amber (e.g. `wine64` on WoW64 builds, an absent `/dev/ntsync`).
- **Copy raw** puts the plain-text report on the clipboard for bug reports.
- Diag runs in the background with a 30-second limit, follows symlinked
  `compatibilitytools.d` folders into the Steam Runtime container, and shows the
  tool's own output when it can't produce a report instead of an empty panel.
- Reads diag output from current and already-installed Neutron builds alike;
  long DLL rows from older builds split correctly too.

### Fixes

- Games saved with a bare numeric Steam ID (e.g. `1091500`) now use that ID for
  `STEAM_COMPAT_APP_ID`, `SteamAppId` and `SteamGameId` instead of a hash of the
  prefix path, so Neutron's steam.exe setup runs for them.

Thanks to Berry for the diag panel.

## 1.1.3 — 2026-10-19

### Runtime setup refresh

- First-run setup now offers Steam Linux Runtime 4 (Heavy) instead of Sniper.
- Updated setup instructions, installation path, and compatibility-tool terminology.
- Refreshed runtime labels in Settings and compatibility-tool configuration.
- Removed the fixed download-size estimate, which varies between runtime releases.

Existing game configurations are unchanged. Games continue to use their compatibility
tool's required runtime; Sniper (Runtime 3) and Soldier (Runtime 2) remain available
in Compat Tools. Installing Heavy does not force older tools to use Runtime 4.
