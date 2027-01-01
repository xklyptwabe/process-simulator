# Public launch verification

**2027-01-01** · [#39](https://github.com/xklyptwabe/process-simulator/issues/39)
against [#26](https://github.com/xklyptwabe/process-simulator/issues/26).
The bilingual launch is live on [main at ae5116b](https://github.com/xklyptwabe/process-simulator/commit/ae5116b1b233048d4efec6ac0a060642cba5719d).
Both guides play the accepted demo. The public download still matches v0.1.0.
Windows CI, the Catalog proposal and the hosted rehearsal passed. No new
version was published. No launch blockers remain within the agreed scope.

## Delivery and merge protection

| Delivery | Windows CI evidence |
| --- | --- |
| [#40](https://github.com/xklyptwabe/process-simulator/pull/40) introduced CI | [PR passed](https://github.com/xklyptwabe/process-simulator/actions/runs/51956834543/attempts/2) and [main passed](https://github.com/xklyptwabe/process-simulator/actions/runs/51961337646). |
| [#42](https://github.com/xklyptwabe/process-simulator/pull/42) tested protection | A [deliberate formatting failure](https://github.com/xklyptwabe/process-simulator/actions/runs/52945724509) blocked an otherwise mergeable PR. The [fix passed](https://github.com/xklyptwabe/process-simulator/actions/runs/52945844643), the author squash-merged with zero reviews and [main passed](https://github.com/xklyptwabe/process-simulator/actions/runs/52946228940). |
| [#41](https://github.com/xklyptwabe/process-simulator/pull/41) delivered the launch | [Windows CI passed](https://github.com/xklyptwabe/process-simulator/actions/runs/53129889153) on `9ef51c3` after resolving the workflow conflict. The [push to main](https://github.com/xklyptwabe/process-simulator/actions/runs/53130206241) passed on `ae5116b` with all 76 tests. |

The effective [main rules](https://github.com/xklyptwabe/process-simulator/rules/30968029)
require a PR and **Windows CI** from GitHub Actions with zero required approvals.
There are no bypass actors. Direct pushes, force pushes and deletion are blocked.
Local formatting, Clippy, all 76 workspace tests and the locked Windows
release build also passed on the integrated tree.

## Signed-out visit

- The [repository](https://github.com/xklyptwabe/process-simulator) describes a
  portable Windows app that leaves games closed. All seven topics are present
  (desktop-app, eframe, egui, portable, process-simulator, rust, windows).
  Both social tags point to the same [1280 × 640 preview](social-preview.png).
  The served PNG matched the reviewed file byte for byte.
- Switched from [English](../README.md) to [Ukrainian](../README.uk.md)
  and back on GitHub. Both embedded players advanced after pressing Play.
  The guides share download, demo and reporting destinations.
  All four badge images loaded and showed v0.1.0,
  passing Windows CI, MIT and Windows x64. Their destinations opened the
  latest release, CI workflow and licence.
- The [direct demo](https://github.com/user-attachments/assets/c625dca0-03f7-458d-a79e-ce59788db665)
  returned a silent 1080p MP4 at 30 fps. It decoded through all 450 frames.
  The maintainer accepted the existing 15-second edit for this launch.
  It shows Dota 2, DOOM and Dolphin with timers. Both guides label it v0.1.0.
  The clip does not demonstrate Windows process exit or individual stops.
- The [privacy audit](https://github.com/xklyptwabe/process-simulator/issues/27)
  found no outstanding remediation. Secret scanning and push protection are on
  with zero open alerts. Review of the guides, preview, video metadata, frame
  thumbnails for all 450 frames and selected full-size details showed no private
  paths, private account details, unrelated processes or notifications.
  This was a thumbnail review with selected full-size checks. No issue
  or vulnerability report was submitted.

## Download integrity

[Latest](https://github.com/xklyptwabe/process-simulator/releases/latest)
resolved to [v0.1.0](https://github.com/xklyptwabe/process-simulator/releases/tag/v0.1.0).
The only remote tag still points to `af8bf6fb27595ca52d4d4ca62682b9ac3abe4f72`.
The only release retained ID `498358686` and update time `2026-12-26T11:53:36Z`
from the [baseline](release-rehearsal.md#local-rehearsal-for-36).
Both public downloads matched the original local release files and GitHub digests.
The guides' PowerShell comparison returned `True`.

| Asset | ID | SHA-256 of the file |
| --- | --- | --- |
| process-simulator.exe | 946188413 | `1595ca532df3223009d852f65037e523ffa834e75e78b45563ecae71788d09fb` |
| sha256.txt | 946188416 | `9072d261c4eda1773019642eeb65c428851deea934e73b7f21a10e20fcdcf8a4` |

## Reporting and maintenance

The [Security tab](https://github.com/xklyptwabe/process-simulator/security)
and [policy page](https://github.com/xklyptwabe/process-simulator/security/policy)
show the published [policy](../SECURITY.md). Private reporting is enabled.
Following both **Report a vulnerability** and the policy link led to sign-in
with this repository's private advisory form as the return destination.

The [contribution guide](../CONTRIBUTING.md) opened on main. The
[chooser](https://github.com/xklyptwabe/process-simulator/issues/new/choose)
and both public issue links redirected to sign-in with the correct return URLs.
The published [bug](../.github/ISSUE_TEMPLATE/bug_report.yml) and
[feature](../.github/ISSUE_TEMPLATE/feature_request.yml) definitions warn
before any input, link to private reporting and apply `needs-triage`.
The maintainer waived the signed-in chooser and form layout check.
GitHub's API returned
the [PR template](../.github/pull_request_template.md) with purpose,
testing and user-visible changes.

Dependabot alerts and security updates are enabled and auto-merge is off.
Both [weekly schedules](../.github/dependabot.yml) ran successfully on main
for [Cargo](https://github.com/xklyptwabe/process-simulator/actions/runs/53130210895)
and [GitHub Actions](https://github.com/xklyptwabe/process-simulator/actions/runs/53130211719).
Among the separate dependency proposals, [#43](https://github.com/xklyptwabe/process-simulator/pull/43)
passed CI. [#44](https://github.com/xklyptwabe/process-simulator/pull/44)
and [#45](https://github.com/xklyptwabe/process-simulator/pull/45) failed
compilation and remain outside the verified main revision.

## Automated Catalog proposal

The [Catalog checks](catalog-refresh.md#verification) showed a one-file change
for valid new data, no proposal for identical data and preservation of the
snapshot for unavailable, malformed or undersized input. The environment
restricts deployments to main and has the proposal secret configured.
[Refresh Catalog](https://github.com/xklyptwabe/process-simulator/actions/runs/53130216937)
opened [#46](https://github.com/xklyptwabe/process-simulator/pull/46).
Only `crates/core/assets/catalog-snapshot.json` changed. All 10,472 entries
remain, with two display names updated to KovaaK's and DELTARUNE. Aliases
and executables are unchanged. [Windows CI](https://github.com/xklyptwabe/process-simulator/actions/runs/53130392088)
started automatically on the exact PR head `ab5b9561f5a7b843cb8a2d58d329073adf64d963`
and passed. The workflow's verification step also passed. After manual
review, the proposal was squash-merged as [7098f8d](https://github.com/xklyptwabe/process-simulator/commit/7098f8dd5bfac96bf4f58053a1d7a3f88901b171).
GitHub started [Windows CI on main](https://github.com/xklyptwabe/process-simulator/actions/runs/53131069063).

## Release rehearsal

The manual [Release build](https://github.com/xklyptwabe/process-simulator/actions/runs/53130213105)
passed on `ae5116b1b233048d4efec6ac0a060642cba5719d` with candidate
`v0.1.0` and read-only contents permission. The downloaded artifact contained
only `process-simulator.exe` and `sha256.txt`. Both Windows name fields read
`Process Simulator`. The build log, checksum file, PowerShell and certutil
agreed on the **rehearsal executable** SHA-256
`104a5c7578e902a995b54dbcac275bc322f40550280430546fe2b5f1cb0573af`.
The binary contained the exact Catalog bytes at `ae5116b`, before #46 merged.

With empty app data and an unreachable proxy scoped to this process,
the downloaded app reported a failed refresh. Searching for Celeste
and selecting it displayed `celeste.exe` and enabled **Start**. No Catalog
cache appeared. After the rehearsal the remote tag, release ID, update
time, asset IDs and digests still matched the download baseline above.

Reviewed the [local rehearsals](release-rehearsal.md) and rechecked both saved
packages against their checksums and Windows name fields. Both matched.
With empty app data and failed refresh, the first rehearsal showed
`celeste.exe` and enabled Start. Version mismatch, formatting, test and
metadata failures stopped packaging. Simulated publication rejected altered
downloads, invalid checksums, an existing release and missing or moved tags.

The [read-only build](../.github/workflows/release-build.yml) uses
the source commit's Catalog. Only [publish](../.github/workflows/release.yml)
gets release write access after a successful build for a newly created version
tag. Generated notes and live release downloads can only be verified on
the next intentional publication.
