# Version-Control

Version control for [Schemify](https://github.com/Scouren), the schematic editor for analog and mixed-signal IC design. Schemify has no version control of its own: this is the plugin, installed from the store. It covers git, Jujutsu, Mercurial, Subversion and Perforce, and picks the one your project uses.

(This repository was called Schemify-Git; the old URL redirects here.)

Each project gets:

- **Source control pane:** the project's changed files, each with a letter: `M` modified, `A` added, `D` deleted, `R` renamed, `U` untracked. Click a row to see what changed. The icon counts them.
- **Marks in the Explorer:** the same letter after each changed file.
- **Changes on the drawing:** an open design file (`.shcomp`, `.shprim`, `.shbench`) shows what changed since the last commit, new in green and gone in red, while you edit it. View > Show turns the colours off.
- **Diffs** of any other file, as text.
- **Who changed each line,** for the blame view (the `vcs.annotate` convention in Schemify's `docs/plugins/vcs.md`).
- **`git.setup`** (git only): sets up Schemify's semantic merge driver in the clone and writes the `.gitattributes` lines for design files. Commit `.gitattributes` so every clone shares it.

Commits, branches and checkouts stay yours, in a terminal or your VCS's own tools. The plugin never changes the repository.

## Install

Open Schemify's **Store**, find **Version-Control** under Plugins (category Version control) and install it. The store shows what it asks for: permission to run `jj`, `git`, `hg`, `svn` and `p4`, and to read and write the project.

The program of your VCS must be on `PATH`. Schemify used to ship these plugins inside the app (`builtin = "git"`); that is gone. A project that still names one gets a message that says to install this package.

## How it picks

When the project opens, the plugin asks each system whether the project is one of its working copies, and uses the first that says yes, in this order:

| Order | System | Asked with |
|---|---|---|
| 1 | Jujutsu | `jj root` |
| 2 | git | `git rev-parse` |
| 3 | Mercurial | `hg root` |
| 4 | Subversion | `svn info` |
| 5 | Perforce | `p4 -ztag info` |

Jujutsu comes before git because a colocated repository is both, and its owner works in Jujutsu. Perforce is last because its answer can wait on a server. A project that no system claims shows git's "not a working copy" note.

## Try a change

To try a change before it ships, build the module and add this checkout as a path package in your `init.lua`:

```sh
nix develop -c ./build.sh          # version-control.wasm
```

```lua
schemify.pack.add{ { path = "/path/to/Version-Control", grant = { "spawn:jj", "spawn:git", "spawn:hg", "spawn:svn", "spawn:p4", "read_project", "write_project", "commands" } } }
```

## Layout

| Path | What it is |
|---|---|
| `schemify.project` | The plugin record and the grants it requests. |
| `version-control.wasm` | The built module, committed: a Schemify package is a prebuilt module at the repository root. |
| `crates/version-control` | The plugin: the detect round, `git.setup`, and the shared driver over the winning system's row. |
| `crates/version-control/tests/real_git.rs` | The git row against real git: status, diff, show, log and annotate in a temporary repository. |
| `build.sh` | Builds the module (wasm32, reproducible in `nix develop`). |

The shared code lives in Schemify, as the [`schemify-vcs`](https://github.com/Scouren/Schemify/tree/main/sdk/vcs) crate:

- the backend rows and their parsers, each tested on its tool's documented output;
- the pane;
- the annotate file;
- the driver.

To add a system of your own, follow the SDK's `docs/plugins/vcs.md`.

## Test

```sh
nix develop -c cargo test           # native: the parsers, the pick and the real-git tests
nix develop -c cargo clippy --all-targets -- -D warnings
nix develop -c ./build.sh           # then commit the changed version-control.wasm
```

## Licence

MIT, see [LICENSE](LICENSE).
