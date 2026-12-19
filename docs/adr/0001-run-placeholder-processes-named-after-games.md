---
status: accepted
---

# Run placeholder processes named after games

The app makes a game appear to be running by starting a real operating-system process (a Stub) whose executable name and relative path match an entry in the Catalog, instead of launching the actual game or talking to any external service on the user's behalf. Anything that infers a running game from the process list sees the Stub as that game, while the app stays fully local, needs no game installs and holds no account credentials.

## Considered Options

- **Launch the real games**: rejected; it requires owning and installing thousands of titles and puts real CPU/GPU load on the machine.
- **Report activity to the remote service directly (account token, API calls)**: rejected; it means handling credentials and sending requests that look unlike a normal client, which is both riskier and easier to detect.
- **Copy the app's own GUI executable under the game's name**: rejected; each copy would be several MB and carry unrelated code. A dedicated minimal Stub, embedded in the main executable, costs a few KB and 0% CPU.

## Consequences

- The Stub must exist on disk under the matched name and path, so the user chooses a Stub Root and the app only ever deletes files it recorded itself.
- Correctness depends on the Catalog's executable names, so the Catalog is refreshed from its upstream source and shipped with a bundled snapshot.
- Whether a windowless, idle process is enough to be recognised is an assumption to be verified by a prototype before building the GUI.
