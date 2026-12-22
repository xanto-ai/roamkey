# Releasing roamkey

Releases are automated by [release-plz](https://release-plz.dev) — there
is no release script to run.

## Cutting a release

1. Land changes on `main` using [Conventional Commits](https://www.conventionalcommits.org)
   (`feat:`, `fix:`, `feat!:` …) — release-plz reads them to pick the
   next version.
2. release-plz keeps a **release PR** open that bumps the workspace
   version and updates `CHANGELOG.md`. Review it.
3. **Merge the release PR.** release-plz then:
   - publishes every workspace crate to crates.io in dependency order;
   - creates the `vX.Y.Z` tag and the GitHub Release.
4. The GitHub Release fires the packaging workflows automatically:
   - `release.yml` — Linux / Windows / macOS binaries + DMGs, and the
     Flatpak bundle;
   - `aur-publish.yml` — pushes the updated package to the AUR.

No local steps, no `release.sh`.

## One-time setup

release-plz and the Nix cache build are switched off until their secrets
exist. Set these repository variables to `true` to turn them on:
`RELEASE_PLZ_ENABLED`, `CACHIX_ENABLED`.

Repository secrets (Settings → Secrets and variables → Actions):

| Secret | Purpose |
| --- | --- |
| `RELEASE_PLZ_TOKEN` | Fine-grained PAT (`contents: write`, `pull-requests: write`). Required so release-plz's tag/Release events trigger the packaging workflows — the default `GITHUB_TOKEN` cannot. |
| `CARGO_REGISTRY_TOKEN` | crates.io token scoped to publish the `roamkey*` crates. |
| `AUR_SSH_KEY` | Private SSH key registered with the AUR account that maintains `roamkey`. |
| macOS signing (optional) | `MACOS_CERTIFICATE_P12_BASE64`, `MACOS_CERTIFICATE_PASSWORD`, `MACOS_NOTARY_APPLE_ID`, `MACOS_NOTARY_TEAM_ID`, `ROAMKEY_SIGNING_PASSWORD` — without these the macOS build falls back to ad-hoc signing. |

## Building signed installers locally

The workflows above ship an unsigned Windows zip. These two scripts build
the installers with a Developer ID and an Authenticode certificate, from a
clean checkout on an Apple silicon Mac:

```sh
scripts/package-macos.sh      # target/packages/RoamKey-<version>-macos-arm64.dmg
scripts/package-windows.sh    # target/packages/RoamKey-<version>-windows-x64-setup.exe
```

Bump and commit the version first; never reuse one that was handed out.
Credentials come from the environment and stay out of the repository:

| Variable | Purpose |
| --- | --- |
| `RELEASE_MAC_CODESIGN_IDENTITY` | Developer ID Application identity in the login keychain. |
| `RELEASE_MAC_NOTARY_KEYCHAIN_PROFILE` | Profile saved with `xcrun notarytool store-credentials`. |
| `RELEASE_WIN_SIGN_COMMAND` | Command that signs the file given as its last argument in place. |

Without them the packages are ad-hoc signed (macOS) or unsigned (Windows)
and are for local testing only.

A certificate held by SimplySign is reachable only from the Windows desktop
session where SimplySign Desktop is signed in. `scripts/packaging/sign-windows.ps1`
signs one file there; from SSH, start it through a scheduled task with an
interactive logon. `RELEASE_WIN_SIGN_COMMAND` then copies the file over, runs
that task and copies the result back.

The macOS package needs macOS 15 and Apple silicon. The Windows installer
needs 64-bit Windows 10, installs for the current user without administrator
rights, and keeps the settings when uninstalled.

## The AUR package

`packaging/aur/PKGBUILD` is the source of truth. `aur-publish.yml`
copies it, pins `pkgver`/`pkgrel`, refreshes `sha256sums` with
`updpkgsums`, regenerates `.SRCINFO`, and pushes to
`ssh://aur@aur.archlinux.org/roamkey.git` — creating the package on
the first run. Edit `depends`, `package()`, etc. in
`packaging/aur/PKGBUILD`; never edit the AUR repo directly.

## Re-running a step

Each packaging workflow has a `workflow_dispatch` trigger with a `tag`
input, so a failed binary build, Flatpak build, or AUR push can be
re-run by hand against an existing release tag.

## Recovering a skipped publish

With `release_always = false`, release-plz publishes only when the latest
commit came from a PR whose source branch starts with `release-plz-`. If a
release PR must be prepared or repaired manually, keep that prefix (for
example, `release-plz-fix-ci`) so merging it triggers publication.

release-plz only opens a release PR when a Cargo-packaged file changes. Use
`cargo package --list` to check that boundary. A change outside it can require
a manual release PR; do not increment an already prepared version again when
that version is still unpublished.
