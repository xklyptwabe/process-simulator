# Catalog refresh

[Refresh Catalog](../.github/workflows/catalog.yml) runs weekly or from **Actions → Refresh Catalog → Run workflow** on `main`.
It runs [the existing updater](../scripts/update-snapshot.ps1) on Windows.
If the download fails, parsing fails or fewer than 5,000 Known Games remain, the run
fails before uploading anything. Identical data skips the proposal job entirely.

## One-time setup

Keep the repository's default workflow permissions read-only and leave **Allow
GitHub Actions to create and approve pull requests** disabled. The built-in token
cannot open a PR with these settings. Use a dedicated token for the proposal
so that [pull request checks run automatically](https://docs.github.com/en/actions/concepts/security/github_token).

1. Create a [fine-grained personal access token](https://github.com/settings/personal-access-tokens/new)
   for **only this repository**. Grant **Contents** and **Pull requests** read and
   write. Set an expiry and rotate the token before it expires. Leave all other
   optional permissions disabled. Do not grant a branch rule bypass.
2. Under **Settings → Environments**, create `catalog-updates`. Restrict deployment
   branches to the selected branch `main` and allow no tags. Add the token as the
   environment secret `CATALOG_PR_TOKEN`. Never paste it into a workflow, log or PR.
3. Reserve `automation/catalog` for the workflow. Only the PR action receives the
   token. It replaces the proposal on that branch as the feed changes. Review and
   merge manually. No part of the refresh pushes to `main`.

## Review the changes

The snapshot is a single line of JSON. To compare individual Known Games in
PowerShell 7, fetch both branches and compare their entries. `=>` marks the
proposal and `<=` marks the current snapshot. A changed entry appears on both sides.

```powershell
git fetch origin main automation/catalog
function Read-CatalogEntries($ref) {
    git show "${ref}:crates/core/assets/catalog-snapshot.json" |
        ConvertFrom-Json | ForEach-Object { $_ | ConvertTo-Json -Compress }
}
Compare-Object (Read-CatalogEntries origin/main) (Read-CatalogEntries origin/automation/catalog) -CaseSensitive | Format-List
```

## Verification

Run the controlled cases on Windows with the existing Catalog and fetcher tests.

```powershell
cargo test --locked -p process-simulator-core --example update_snapshot --test catalog --test catalog_store
```

Local results for [#35](https://github.com/xklyptwabe/process-simulator/issues/35) in a disposable checkout

| Input | Observed result |
| --- | --- |
| Changed feed | The live feed yielded 10,472 Known Games. The comparison enabled a proposal and staging just the snapshot produced a one-file diff. |
| Identical feed | A second download preserved the file hash and modification time. Comparing identical data with Git produced no proposal output. |
| Unavailable | A disconnected fetch returned an error and preserved the previous bytes. |
| Invalid | Malformed JSON and the fixture containing four Known Games both failed and preserved the previous bytes. |

The CI verification step accepted the [successful run for PR #41](https://github.com/xklyptwabe/process-simulator/actions/runs/52944706794).
With the same SHA and a different PR number it kept waiting. The job check also
rejected the [failed Windows CI job for PR #42](https://github.com/xklyptwabe/process-simulator/actions/runs/52945724509/job/163922701757).
Both were maintainer PRs. Verification of the first automated PR is pending setup and deployment.

After setup, run the workflow on `main` and inspect its summary. For a changed feed,
confirm the linked PR changes only `crates/core/assets/catalog-snapshot.json` and
the linked **Windows CI** run is a `pull_request` run for the recorded head SHA.
The verification step fails if CI fails or does not complete within 20 minutes.
If an older proposal is still open after an unchanged or failed run, review its
original run before deciding whether to close it.
