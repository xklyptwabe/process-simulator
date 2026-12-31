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
both Windows name fields and hashes the final executable. Pull requests, pushes
to `main` and manual rehearsals cannot publish a release.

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

## Publish a release

The workflow checks the tag immediately before calling GitHub CLI. To prevent
anyone from moving or deleting it during upload, consider an active
[tag ruleset](https://docs.github.com/en/repositories/configuring-branches-and-merges-in-your-repository/managing-rulesets/available-rules-for-rulesets#restrict-updates)
for `v*` with **Restrict updates** and **Restrict deletions**, no bypass and
tag creation allowed.

1. Review the workspace version in `Cargo.toml`, the lockfile and the bundled
   Catalog on the commit you plan to ship. Rehearse that commit first.
2. To publish, create a **new** tag on that commit and push just that tag to
   `origin`. Use lowercase `v` followed by the exact workspace version. Never
   move an existing tag or reuse `v0.1.0`.
3. In **Actions → Release**, check that **build** passed. The [tag workflow](../.github/workflows/release.yml)
   calls the same **Release build** workflow with the pushed tag name.
   A version mismatch stops the run before Windows checks. Any failed check
   or packaging step blocks **publish**.
4. Only **publish** has write access. It downloads `windows-<commit SHA>` from
   that run, verifies SHA-256 again and checks that the tag still points to
   that commit. It creates a release with generated notes, `process-simulator.exe`
   and `sha256.txt` without rebuilding. Verify the notes and repeat the package
   inspection above on the two release downloads.

If publication fails, check for an existing release or draft before retrying.
The workflow stops if either exists for the tag and never replaces assets.
[GitHub CLI](https://cli.github.com/manual/gh_release_create) uploads the files
to a draft before publishing, so an interrupted upload can leave a draft.

The reviewed snapshot in the tagged commit replaces the release-time download
from [#12](https://github.com/xklyptwabe/process-simulator/issues/12). A feed
outage cannot block packaging or change the Catalog on a rerun. The separate
[weekly refresh](catalog-refresh.md) proposes validated changes for manual
review. Merge the desired update before tagging. Runtime refresh is unchanged.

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

## Local publication checks for [#37](https://github.com/xklyptwabe/process-simulator/issues/37)

On 2026-12-31 the working-tree workflow passed actionlint 1.7.12. The Windows
rehearsal used an archive of [dcef4ea](https://github.com/xklyptwabe/process-simulator/commit/dcef4eaaf630e3b4fc3f0dc0eb4ea7dfa4edbeb3)
and Cargo's offline cache. A local stand-in for `gh` simulated API responses
and recorded the release command without sending it to GitHub.

| Check | Result |
| --- | --- |
| Build gates | `v0.1.1` failed version validation. With `v0.1.0`, a deliberate formatting error in the disposable Stub source stopped the checks. Neither produced a package. |
| Matching tag | After restoring the source, `v0.1.0` passed formatting, Clippy, 76 tests, the locked release build and both Windows metadata checks. The executable contained the exact Stub and Catalog bytes. The lockfile and Catalog hashes stayed unchanged. |
| Events and permissions | A local simulation of the workflow triggers and job dependencies used `@actions/expressions` for the job condition. Only a new version tag with a successful build reached the write-enabled job. A PR, a push to main, manual dispatch, an unrelated tag, tag update or deletion, and failed, cancelled or skipped builds did not. |
| Publication guards | The workflow's Bash steps rejected a changed executable, a malformed checksum, an extra blank line, a failed release lookup and a missing or moved tag. A read-only GitHub lookup found the existing `v0.1.0` release and stopped the script. |
| Simulated new release | After a local ZIP round trip, `certutil` and the workflow both matched `sha256.txt` (`cb3889d8ea7067841c16138ada3e6877dd00407a278287cd4c1f9c1e7c215d8e`). With no existing release in the fixture, the command requested tag verification, generated notes and exactly the two packaged files. |

No tag was pushed. Before and after the run, the remote `v0.1.0` commit,
release ID and update time, asset IDs, sizes and digests matched.
**Real publication remains unverified.** Check the hosted artifact transfer,
generated notes and published downloads on the next intentional release.
