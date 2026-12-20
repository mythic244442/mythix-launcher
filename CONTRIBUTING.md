# Contributing to Mythix Launcher

Thanks for helping out!

- **Bugs:** open an issue with the bug report template. The Neutron diag
  (Compat Tools → Run diag → Copy raw) and the end of `/tmp/mythix_launch.log`
  answer most questions before they're asked.
- **Pull requests:** branch from `main`, keep each PR to one change, and make
  sure CI passes. Locally that's `npm run build`, `cargo test` in `src-tauri/`
  and `python3 -m unittest discover -s loader/tests`.
- **Building** needs the packages listed in the README, plus the MinGW-w64
  cross compilers for the loader stubs.
