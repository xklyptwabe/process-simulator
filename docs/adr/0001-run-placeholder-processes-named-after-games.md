---
status: accepted
---

# Run placeholder processes named after games

Each Session starts a real Windows process (a Stub) whose executable name and relative path match the selected Catalog entry. The Stub owns a visible top-level window. It starts minimised without taking focus, uses the tool window style to stay off the taskbar and waits for Windows messages without polling. The app stays local, needs no game installs and holds no account credentials.

## Verification

The [prototype](https://github.com/xklyptwabe/process-simulator/issues/3#issuecomment-7918704928) ruled out a windowless Stub. The observer recognised both a visible window and a minimised window for 20 minutes. It recognised `bin/gmad.exe` only with the directory in place.

In the [follow-up](https://github.com/xklyptwabe/process-simulator/issues/14), the observer recognised `celeste.exe` with either a standard minimised window or a minimised tool window. With the same tool window kept hidden, it showed no game during a 20-second check. Both tool windows lacked a taskbar button, so visibility mattered and a taskbar button was unnecessary in this test.

The release Stub was also recognised at three more Catalog paths, `brotato/brotato.exe`, `terraria/terraria.exe` and `hollow_knight.exe`. After allowing one second for startup, Windows reported 0 ms of additional process CPU time over a 10-second idle interval for each.

## Considered Options

- **Launch the real games**: rejected; it requires owning and installing thousands of titles and puts real CPU/GPU load on the machine.
- **Report activity to the remote service directly (account token, API calls)**: rejected; it means handling credentials and sending requests that look unlike a normal client, which is both riskier and easier to detect.
- **Copy the app's own GUI executable under the game's name**: rejected; each copy would be several MB and carry unrelated code. The app embeds a dedicated minimal Stub.

## Consequences

- The Stub must exist on disk under the matched name and path, so the user chooses a Stub Root and the app only ever deletes files it recorded itself.
- Correctness depends on the Catalog's executable names, so the Catalog is refreshed from its upstream source and shipped with a bundled snapshot.
- The Stub requires a Windows desktop. Recognition depends on the observer and may vary across Catalog entries.
