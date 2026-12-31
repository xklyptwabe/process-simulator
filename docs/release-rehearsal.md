# Release rehearsal

## Build without publishing

1. In **Actions → Release build → Run workflow**, select the branch containing
   the build scripts. Leave **revision** empty to build that commit or enter the
   full SHA of a trusted source commit. The build uses its `Cargo.lock` and
   bundled Catalog. [Weekly Catalog updates](catalog-refresh.md) run separately.
2. Set **candidate_tag** to `v` followed by the exact workspace version, for
   example `v0.1.0`. This is a string comparison. Do not push a tag for a rehearsal.
3. Check that **package** passed. Download `windows-<source SHA>` from the run
   and extract both files into an empty folder.

[Release build](../.github/workflows/release-build.yml) has read-only repository
access. It runs the [Windows CI checks](../scripts/check-windows.ps1), verifies
both Windows name fields and hashes the final executable. A future tag workflow
can call it with `candidate_tag` set to `github.ref_name` and download the
artifact from that run after success. The existing [tag workflow](../.github/workflows/release.yml)
is separate until [#37](https://github.com/xklyptwabe/process-simulator/issues/37).

### Local Windows run

With the [Windows build tools](../CONTRIBUTING.md#build-and-test-on-windows)
and PowerShell 7.4 or later, start at the repository root. Replace `HEAD` with
the desired revision and use a fresh directory for each run.

```powershell
& {
    $ErrorActionPreference = 'Stop'
    $PSNativeCommandUseErrorActionPreference = $true
    $revision = git rev-parse --verify 'HEAD^{commit}'
    $run = New-Item -ItemType Directory -Path "target/rehearsal-$revision"
    git archive -o "$run/source.zip" $revision
    Expand-Archive "$run/source.zip" "$run/source"
    Push-Location "$run/source"
    try {
        ../../../scripts/build-release.ps1 -CandidateTag v0.1.0
    } finally {
        Pop-Location
    }
}
```

The script prints the package directory after a successful run.

## Inspect the package

In the extracted package folder, check the two names and compare the checksum
with an independent Windows tool. Both names must be `Process Simulator` and
the SHA-256 output must match the single line in `sha256.txt` ignoring case.

```powershell
(Get-Item ./process-simulator.exe).VersionInfo | Select-Object ProductName, FileDescription
certutil -hashfile process-simulator.exe SHA256
Get-Content ./sha256.txt
```

Open the executable in a fresh Windows profile without network access or a
cached Catalog. Search for a Known Game in the selected snapshot and confirm
its executable appears even when background refresh fails.
Compare `git ls-remote --tags origin` and the GitHub releases and assets before
and after the run. Record the source SHA, checksum and inspection results.

## Local rehearsal for [#36](https://github.com/xklyptwabe/process-simulator/issues/36)

On 2026-12-31 the working-tree scripts ran on Windows 10 Pro with Rust 1.100.1
against an archive of [a0d6320](https://github.com/xklyptwabe/process-simulator/commit/a0d6320d75a54f237228593c4d050da1528627b8).
Cargo used its offline cache. A hosted run and artifact download remain unverified.

| Check | Result |
| --- | --- |
| Version | `v0.1.0` matched. `v0.1.1` and `V0.1.0` failed before the checks. |
| Windows checks | Formatting, Clippy, 76 tests and the locked release build passed. The lockfile and snapshot hashes stayed unchanged. |
| Failure cases | A formatting error in the disposable source tree stopped the build. A small test workspace with a failing test or either Windows name set to `Wrong` produced no package. |
| Executable | Product name and file description both read `Process Simulator`. The exact Stub and Catalog bytes were present in the executable. |
| SHA-256 | Both `certutil` and `Get-FileHash` matched `sha256.txt` with `d0d2b5b96ef2abf63ae2652be47bb3fa488f0532c44623d5942ad74e5085b193`. |
| Offline startup | With empty app data and an unreachable local HTTPS proxy, refresh failed and no cache appeared. Selecting Celeste from the bundled Catalog showed `celeste.exe` and enabled Start. |

Before and after the rehearsal the only remote tag was `v0.1.0` at
`af8bf6fb27595ca52d4d4ca62682b9ac3abe4f72`. GitHub's release list matched
byte for byte after excluding download counts. The only [release](https://github.com/xklyptwabe/process-simulator/releases/tag/v0.1.0)
retained ID `498358686`, update time `2026-12-26T11:53:36Z` and the same asset
IDs and digests for `process-simulator.exe` (`946188413`) and `sha256.txt` (`946188416`).
