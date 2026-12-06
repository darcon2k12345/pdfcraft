# craft-update (vendored)

A copy of `crates/update` from https://github.com/storytold/craft-libs at commit
`e2dc681a3ad8a47038da2f11ddd2c5e1c0454991` (MIT OR Apache-2.0; see LICENSE-MIT, LICENSE-APACHE and NOTICE here). The manifest was
made standalone (workspace-inherited fields written out; the screenshot tests and their
dev-dependencies were left out). Four behavioural changes:

- `src/detect.rs`: a Windows Installer entry counts as ours when its publisher is `Patronus` (as
  well as the previous publisher, `Learning Machines LLC`, so installs made before the rename are
  still found and upgraded). Upstream only accepts `Learning Machines LLC`, so without this the
  launcher could not tell that a Patronus-published MSI is installed.
- `src/msi_migrate.rs`: the suite folder under Programs is `Patronus` rather than `ArtCraft`.
- `src/detect.rs` and `src/msi_migrate.rs`: finding a Windows install and keeping per-user updates in place. Upstream looked for the install folder
  (`Software\<App>\InstallDir`) and the exe (`App Paths`) only under `HKEY_LOCAL_MACHINE`, but an
  install for one account is registered under `HKEY_CURRENT_USER`, so it was reported as installed with
  no program file (the location became the app's bare name and "Open" failed). Now both hives are read,
  the package's own `Craft.<id>` uninstall entry is used when Windows' entry has no `InstallLocation`,
  and the per-user default folders (`%LOCALAPPDATA%\\Programs\\Patronus\\<App>`, then `Programs\\<App>`)
  are searched as a last resort.
- `src/msi_migrate.rs`: `MOVE_PER_USER_TO_EVERYONE` is `false`, so updating a per-user copy keeps it a
  per-user copy instead of turning it into an install for everyone under Program Files (a UAC prompt and
  a removed old copy). The planner itself is unchanged and still tested with the move switched on.

To move to a newer craft-libs revision, copy `crates/update` again and re-apply those changes.
