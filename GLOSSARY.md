# Process Simulator

A Windows desktop app that runs idle placeholder processes named after well-known games, so that the processes appear in the operating system's process list as if those games were running.

## Language

**Known Game**:
A game that has at least one Windows executable name in the Catalog.
_Avoid_: Supported game, detectable game, title

**Catalog**:
The searchable list of all Known Games, with their executable names, that the user picks from.
_Avoid_: Game list, database, registry

**Stub**:
A tiny executable that does nothing and consumes no meaningful resources while it is alive; its only purpose is to exist as a process with a given name.
_Avoid_: Fake game, dummy, mock, bot

**Stub Root**:
The folder, chosen by the user, under which the app places the Stub files of every Session.
_Avoid_: Output folder, install folder, temp folder

**Session**:
One running Stub, started by the user for a chosen Known Game, until the user stops it or the app closes.
_Avoid_: Job, task, run, instance
