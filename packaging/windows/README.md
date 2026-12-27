# Windows packaging (reserved)

The Windows build is **reserved but not yet produced or validated** in this repository.
These files are the starting point for a future release:

- `whaler.rc` — Win32 resource template with icon ID `1` (GPUI loads icon resource `1`
  for the window/taskbar icon) and version metadata.
- `../../assets/app-icon.ico` — multi-size Windows icon (16–256 px).

Planned release flow (run on Windows or a Windows cross-compilation host):

1. Build with Rust (`x86_64-pc-windows-msvc`).
2. Embed `whaler.rc` (for example with the `embed-resource` crate in `build.rs`), so
   `whaler.exe` carries the icon and version resource.
3. Ship a portable ZIP and/or an installer (WiX MSI or NSIS).
4. Set the AppUserModelID to `me.whynbnb.whaler` — the app already calls
   `cx.set_app_identity("me.whynbnb.whaler", "Whaler")`, which sets the process AUMID
   on Windows.

The application identifier is `me.whynbnb.whaler`; keep it in sync with shortcuts,
uninstall metadata, and future Store/MSIX manifests.
