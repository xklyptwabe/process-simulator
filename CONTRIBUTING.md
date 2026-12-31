# Contributing to Process Simulator

## Where to report a problem

- **Suspected vulnerability** — [report it privately](https://github.com/xklyptwabe/process-simulator/security/advisories/new).
  Keep details out of public issues and pull requests. See the [security policy](SECURITY.md).
- **Bug** — [file a bug report](https://github.com/xklyptwabe/process-simulator/issues/new?template=bug_report.yml)
  with steps to reproduce it, expected and actual behaviour, and your app and Windows versions.
- **Feature** — [request a feature](https://github.com/xklyptwabe/process-simulator/issues/new?template=feature_request.yml)
  by describing what you're trying to do, what gets in the way and what would help.

Search [existing issues](https://github.com/xklyptwabe/process-simulator/issues) before opening a public report.
Remove credentials, personal paths and other private data from text, logs and screenshots.

## Build and test on Windows

1. Install Git and Visual Studio Build Tools. Select **Desktop development with C++**
   with the MSVC x64/x86 build tools and a Windows SDK.
2. Install stable Rust with [rustup](https://rustup.rs/) using the
   `x86_64-pc-windows-msvc` toolchain.
3. Fork the repository. In a new PowerShell window, replace `YOUR-USERNAME` with your GitHub username.

```powershell
git clone https://github.com/YOUR-USERNAME/process-simulator.git
cd process-simulator
git switch -c my-change
rustup component add rustfmt clippy
```

Run the same checks as [Windows CI](.github/workflows/ci.yml) from the repository root.

```powershell
cargo fmt --all --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
cargo build --release --locked -p process-simulator
```

The build uses the committed Catalog snapshot and embeds the Stub automatically.
Run `.\target\release\process-simulator.exe` to check the app. If formatting fails,
run `cargo fmt --all` and review the diff.

## Open a pull request

Push your branch to your fork and open a pull request against `main`. Keep it focused
on one change. Explain why it helps, link relevant issues and describe any changes
users will notice. List the checks you ran and their results, including how you
verified any changes to the interface.

## Rehearse or publish a Windows release

Follow [Release rehearsal](docs/release-rehearsal.md) to check a candidate tag,
download the portable executable and verify it offline without publishing.
Only push a [new version tag](docs/release-rehearsal.md#publish-a-release)
when you intend to publish the tagged commit.

## Review dependency updates

[Dependabot](.github/dependabot.yml) checks Cargo and GitHub Actions weekly.
Security fixes can arrive between scheduled checks. The maintainer must review
each dependency diff and merge the pull request manually after Windows CI passes.

## Review Catalog updates

[Refresh Catalog](.github/workflows/catalog.yml) runs on Mondays at 06:17 UTC.
Review the snapshot diff and the linked Windows CI result before merging manually.
See [Catalog refresh](docs/catalog-refresh.md) for setup and verification.
