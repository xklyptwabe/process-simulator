# Merging into main

Open a pull request for every change to `main`, including maintainer changes.
The [branch rules](https://github.com/xklyptwabe/process-simulator/rules/30968029)
block direct pushes, force pushes and deletion.

Wait for [Windows CI](../.github/workflows/ci.yml) to pass. It checks formatting,
runs Clippy and the workspace tests, and builds the Windows release executable.
The maintainer can merge without a second reviewer. Prefer **Squash and merge**
with a title that summarises the change.

After merging, check the [CI run on main](https://github.com/xklyptwabe/process-simulator/actions/workflows/ci.yml?query=branch%3Amain)
for the merged commit.
