# Process Simulator

[![Latest release][release-badge]][latest] [![Windows CI][ci-badge]][ci] [![MIT licence][mit-badge]][mit] [![Windows x64][windows-badge]][latest]

Process Simulator is a portable Windows app that runs idle processes under game
executable names. The games themselves stay closed.

**[Download the latest version for Windows][latest]** · [Українська](README.uk.md)

**Process Simulator v0.1.0** · [Watch the demo directly](https://github.com/user-attachments/assets/c625dca0-03f7-458d-a79e-ce59788db665) (15 seconds, silent)

https://github.com/user-attachments/assets/c625dca0-03f7-458d-a79e-ce59788db665

## Download and verify

Open **Assets** in the [latest release][latest].
Save `process-simulator.exe` and `sha256.txt` from the same release in one folder.
Open PowerShell in that folder and compare the SHA-256 checksum.

```powershell
(Get-FileHash .\process-simulator.exe -Algorithm SHA256).Hash -eq (Get-Content .\sha256.txt)
```

If you see `True`, open `process-simulator.exe` directly. No installation is needed.
If you see `False` or an error, keep the app closed and download both files again.

**v0.1.0 is unsigned.** Use the checksum to verify file integrity. Verifying the
publisher's identity is a separate step that requires a trusted signature.

## Start a Session

1. In **Search games**, search the Catalog by name or alias. Try `Celeste`.
2. Select the Known Game in the results to enable **Start**. If several executable
   names appear, choose one from the drop-down menu.
3. Select **Start**. Each Session has its own timer under **Active sessions**.
4. Select **Stop** next to one Session to end it while the others continue.
   Closing the app ends all Sessions.

## How it works

Each Session runs a small Windows process called a Stub under the chosen
executable name. Start a Session for Celeste and you'll see `celeste.exe` on
the **Details** tab in Task Manager, even without the game installed.
The Stub starts minimised and waits for Windows messages.

In **Settings**, choose the **Stub Root** where the app places files for new
Sessions. Use **Language** to switch between English and Ukrainian.

The bundled Catalog works offline from the first launch. At startup the app
tries to refresh missing or outdated Catalog data in the background. If the
refresh fails, you can keep searching the local Catalog.

## Build on Windows

Install Visual Studio Build Tools with **Desktop development with C++**, the MSVC
x64/x86 tools and a Windows SDK. Install stable Rust (`x86_64-pc-windows-msvc`)
with [rustup](https://rustup.rs/). From the repository root, run these commands in PowerShell.

```powershell
cargo test --workspace --locked
cargo build --release --locked -p process-simulator
```

The build embeds the Stub and the committed Catalog snapshot in
`target\release\process-simulator.exe`.

## Help and licence

- See the [contribution guide](CONTRIBUTING.md) to report a bug, suggest a feature or submit a change.
- [Report a vulnerability privately](https://github.com/xklyptwabe/process-simulator/security/advisories/new) on GitHub. See the [security policy](SECURITY.md).
- [MIT licence][mit]

[latest]: https://github.com/xklyptwabe/process-simulator/releases/latest
[ci]: https://github.com/xklyptwabe/process-simulator/actions/workflows/ci.yml
[mit]: LICENSE
[release-badge]: https://img.shields.io/github/v/release/xklyptwabe/process-simulator
[ci-badge]: https://img.shields.io/github/actions/workflow/status/xklyptwabe/process-simulator/ci.yml?branch=main&label=Windows%20CI
[mit-badge]: https://img.shields.io/badge/licence-MIT-blue
[windows-badge]: https://img.shields.io/badge/Windows-x64-0078D4
