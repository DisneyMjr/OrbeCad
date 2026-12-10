OrbeCad is open-source parametric 3D CAD in Rust: sketch, constrain, extrude, and change a
parameter to watch the timeline rebuild. [Documentation](https://docs.orbe.io/)
· [try it in the browser](https://orbe.io/app) ·
[contributing](https://github.com/bherbruck/orbe/blob/main/CONTRIBUTING.md) ·
[issues](https://github.com/bherbruck/orbe/issues). AI agents can model with it over MCP:
`orbe-cli mcp` ([how](https://docs.orbe.io/guide/mcp.html)).

**What's new** in OrbeCad {version} is listed below, and the
[roadmap detail](https://github.com/bherbruck/orbe/blob/main/docs/roadmap-detail.md#known-limitations) lists
the known limitations. Designs from every earlier version open in this one.

**New app ID.** The app ID is now `io.tangencylabs.orbe` (it was `ai.storyteller.orbe`): `flatpak update` offers to replace the old app, the
`.deb`, `.rpm` and AppImage remove the old menu entry, and settings stay. On macOS the bundle ID
changed too, so macOS asks once more for the permissions it had granted.

**Old names.** The zip container is the default save format. Want plain JSON? Use
**File ▸ Save As JSON…** or `--save design.json`. Designs saved by earlier versions, including
`.solvecraft` files, still open; the `solvecraft-cli` command, `SOLVECRAFT_*` variables and the
`.solvecraft` file association are gone. Details:
[compatibility notes](https://github.com/bherbruck/orbe/blob/main/docs/compatibility.md).

Documentation, the browser app and the Flatpak feed use the OrbeCad project Pages URLs.

**Which file?**
- **Windows:** `OrbeCad-{version}-windows-x64.exe` runs as is. Or install the `.msi`, or unzip the
  `-portable.zip` (x64, x86 and arm64). IT admins: `orbe-{version}-windows-policy-templates.zip`
  holds the Intune and Group Policy templates ([Managing OrbeCad in an organization](https://github.com/tangency-labs/orbe/blob/main/docs/book/src/guide/managed-deployment.md)).
- **macOS 11+** (Apple silicon and Intel): open the `.dmg` and drag `OrbeCad.app` onto Applications.
  The CLI is in `orbe-cli-{version}-macos-universal.zip`.
- **Linux** (x86_64 and aarch64, glibc 2.35+): the `.AppImage` (`chmod +x`, then run it), the
  `.deb` or `.rpm`, the `.flatpak` (`flatpak install --user <file>`), or the `.tar.gz`.
  For Snap, download `orbe-{version}-linux-x86_64.snap` or `orbe-{version}-linux-aarch64.snap`
  and run `sudo snap install --dangerous ./<file>` with that filename. Local Snap installs do not
  update automatically ([installation instructions](https://docs.orbe.io/guide/getting-started.html#linux-snap)).
- **FreeBSD:** `tar -xzf orbe-{version}-freebsd-x86_64.tar.gz --strip-components 1 -C /usr/local`.
- **Web:** `orbe-web-{version}.zip` is a static site to host yourself.
- `SHA256SUMS.txt`: `sha256sum -c SHA256SUMS.txt --ignore-missing`.
- Files without a version in the name (`orbe-windows-x64.msi`, `orbe-linux-x86_64.AppImage`, …)
  are the same packages under fixed names, for download links that always fetch the latest release.

For Flatpak feed installation and updates, add Flathub for the required runtime before
installing OrbeCad; keep both remotes in the same user installation:

```sh
flatpak remote-add --user --if-not-exists flathub https://dl.flathub.org/repo/flathub.flatpakrepo
flatpak remote-add --user --if-not-exists orbe https://docs.orbe.io/flatpak/orbe.flatpakrepo
flatpak install --user orbe io.tangencylabs.orbe
flatpak run io.tangencylabs.orbe
```

A remote added from the old `bherbruck.github.io` address no longer finds updates: run
`flatpak remote-modify --user --url=https://docs.orbe.io/flatpak/repo/ orbe`, then
`flatpak update --user`.

Flatpak installs under the old ID `ai.storyteller.orbe`: `flatpak update --user` offers to replace it with `io.tangencylabs.orbe`, and settings move along.

Single-file `.flatpak` bundles include the runtime repository address; missing runtimes
still need an internet connection. [Linux installation details](https://docs.orbe.io/guide/getting-started.html#linux-flatpak).

The builds aren't signed yet. On macOS, right-click `OrbeCad.app` in Applications and choose
**Open** the first time (or run `xattr -dr com.apple.quarantine /Applications/OrbeCad.app`).
On Windows, SmartScreen may say "Windows protected your PC": **More info**, then **Run anyway**.
Licences are built in (Help ▸ About ▸ Licences, `orbe-cli licences`); the packages also
install `THIRD-PARTY-LICENSES.txt`.

