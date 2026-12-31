# Changelog

## 0.5.0

- What changed since the last commit is drawn on the schematic: new is green, gone is red. A click on a
  changed design file in the pane opens its drawing with Before and After, in place of a text diff.
- The Source control icon counts the changed files, and the pane's letters have the Explorer's colours.
- A large file no longer stops the plugin: files up to 900 KB are compared.

## 0.4.0

- A design file's diff names the part and says what changed: `M1: nfin 2 -> 8` in place of an id and
  `[fields]`. In Schemify's text tab added and removed lines have their colours.
- The pane's group title, its rows' letters and Refresh line up, with a margin at the pane's edge.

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
