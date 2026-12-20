◈ Mythix - Built for all ◈

Mythix Launcher v2.0.0 - Neutron built in

---

What's new in v2.0.0

The biggest Mythix Launcher update yet. Mythix Neutron builds now download straight from the launcher, any game can be pinned to the build it runs best on, the library sorts and groups the way you want, and your Heroic games come along too. Releases are now built, signed and published automatically, and the AppImage keeps itself up to date.

---

Neutron, built in

Open **Compat Tools → Neutron downloads** to see every Mythix Neutron build published on [Mythix Build's releases](https://github.com/mythic244442/mythix-build/releases) and install one in a click. Builds land in `~/.steam/root/compatibilitytools.d` (or your custom tools folder) and show up for every game right away. When a release ships a SHA256 file, the download is checked against it before it's installed.

Any game can be **pinned** to one build. A pinned game always launches with that exact build wherever it's installed, and if the build goes missing, the config panel and the launch error tell you which one to download.

---

Library highlights

- Sort by name, recently played, most played or recently added
- **Collections**: tag games (Racing, Co-op, Backlog…) in their config and filter the library by collection
- The launcher now remembers when you last played each game
- **Import from Heroic**: add the Windows games you installed through Heroic (GOG, Epic and Amazon), native or Flatpak, with their exe found for you. A Proton-style Heroic prefix is kept, so your saves and settings come along
- Page headers fit narrow windows instead of cutting off buttons

---

Updates and releases

- **Self-updates**: the AppImage checks for a new signed release at startup and offers to update and restart
- Every release builds its AppImage and .deb automatically on GitHub, signed with the Mythix key
- The Mythix Loader stubs are built from source for every release; no prebuilt .exe files in the repo anymore
- Settings shows the launcher version, handy for bug reports

---

Quality

- 45 Rust unit tests and the loader's 38-test suite run on every push
- New bug report template asks for the Neutron diag, so problems get sorted faster
- New CONTRIBUTING guide
- README links fixed and a Download section added
- Version bumped to 2.0.0

---

## Installation
**Portable (AppImage)**

Download `mythix_2.0.0_amd64.AppImage` and run it directly — no installation required. It updates itself when a new release is out.

First, navigate to the directory containing the app image:
```
cd /path/to/AppImage
```
Then, make it executable:
```
chmod u+x mythix_2.0.0_amd64.AppImage
```
Then, run the app image using either this or just clicking on the executable itself:
```
./mythix_2.0.0_amd64.AppImage
```
**Debian / Ubuntu / Mint (.deb)**
Just download the .deb file and install by running:
```
sudo apt install /path/to/mythix_2.0.0_amd64.deb
```
Or alternatively, you can just double-click the .deb, which works perfectly fine as well.

Thanks to the Mythix team and everyone who helps make Mythix Launcher better.

Built with steel, grit, and hard work beyond measure, by Mythix :3
