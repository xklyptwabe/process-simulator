# Process Simulator

Process Simulator is a portable Windows app for running idle placeholder processes.
Choose an entry from the Catalog, start a Session, and see how long it has been running.
Stop Sessions individually or close the app to end them all.

## Download and verify

Download `process-simulator.exe` and `sha256.txt` from the same
[release](https://github.com/xklyptwabe/process-simulator/releases).
In that folder, run this command in PowerShell to compare the SHA-256 checksum.

```powershell
(Get-FileHash .\process-simulator.exe -Algorithm SHA256).Hash -eq (Get-Content .\sha256.txt)
```

If the result is `True`, open `process-simulator.exe` directly. No installer is required.
The app includes the Stub and a Catalog snapshot, so it works offline on first launch.

## Build on Windows

With the Rust MSVC toolchain, Visual Studio C++ Build Tools and Windows SDK installed,
run the following command from the repository root.

```powershell
cargo build --release --locked -p process-simulator
```

The build compiles the Stub and embeds it in `target\release\process-simulator.exe`.
Pushing a version tag such as `v0.1.0` triggers the release workflow, which refreshes
the Catalog snapshot before building and publishes the executable and its checksum.

## Contributing

See the [contribution guide](CONTRIBUTING.md) to report a bug, suggest a feature or test a change on Windows.
For suspected vulnerabilities, follow the [security policy](SECURITY.md).
