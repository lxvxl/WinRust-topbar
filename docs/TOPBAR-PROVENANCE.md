# Source provenance and publication policy

- Upstream: https://github.com/HuhDept/WinRust
- Baseline: v0.9.1, commit `4ff03850167daf2408a3c9e5fb5c513812ba3102`.
- Maintainer: https://github.com/lxvxl
- Scope: touchpad tap fallback and grouped-window thumbnail pairing in topbar.

The initial public commit is a clean source export. Private development history
is not copied. The upstream workspace and resources are kept for reproducible
path dependencies; other component sources are the upstream baseline. Upstream
copyright, license notices and contributor attribution remain intact. Topbar
patch files are under `plugins/topbar/src/ptp.rs`, `touchpad/` and `thumbs/`.
Upstream CI/signing workflows and local assistant configuration are excluded.

Publication excludes personal names/emails in new commit identity, absolute
machine paths, registry/task exports, saved gesture preferences, logs, screenshots,
program backups, compiled executables, credentials and local deployment notes.
New commits use the maintainer's GitHub noreply email. Upstream public contributor
names and documentation examples are upstream attribution, not private machine
configuration. Future changes must follow the same exclusion policy.

The public README records portable build commands rather than a machine-specific
installation procedure. Local installation does not publish a binary release.
