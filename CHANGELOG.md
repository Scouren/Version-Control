# Changelog

## 0.3.0

- Ready for Schemify's sandbox: the programs run confined to the permissions you allow. New ones,
  needed only for a Subversion or Perforce server: `network` and the `P4...` variables. Refuse them
  and git, Jujutsu, Mercurial and local Subversion still work. Perforce is untested in the sandbox.
- In the sandbox `git.setup` cannot write the settings of a repository above the project or of a
  worktree; it says so.

## 0.2.0

- Built on the SDK 2.0: the Zig core behind its C ABI, through the Rust binding. Nothing it does changed.
- A logo, shown in the store.

## 0.1.0

First store release. The five version-control plugins that shipped inside Schemify as built-ins (git, Mercurial, Jujutsu, Subversion, Perforce) are one package now: it picks the system the project uses when the project opens. Renamed from Schemify-Git.
