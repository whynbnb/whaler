# macOS packaging (reserved)

The macOS build is **reserved but not yet produced or validated** in this repository.
`Info.plist` is a ready-to-fill bundle template using the application identifier
`me.whynbnb.whaler`.

Planned release flow (run on macOS):

1. Build `target/release/whaler` for `aarch64-apple-darwin` and/or `x86_64-apple-darwin`.
2. Assemble `Whaler.app/Contents/`:
   - `MacOS/whaler` — release binary
   - `Info.plist` — copy from this directory (update versions if needed)
   - `Resources/AppIcon.icns` — copy of `assets/app-icon.icns`
3. Sign with a Developer ID certificate (`codesign --deep --force --options runtime`),
   notarize with `notarytool`, and staple the ticket.
4. Package a DMG (or ZIP) for distribution.
