# Releasing roamkey

Releases are currently made by hand, with signed installers. The automated
path with [release-plz](https://release-plz.dev) further down is switched off.

## Cutting a release by hand

1. Bump the version in `Cargo.toml` (workspace version and the internal
   dependencies) and `Cargo.lock`, date the section in `roamkey/CHANGELOG.md`, add
   a `<release>` to `build-aux/com.roamkey.RoamKey.metainfo.xml`, and update the
   download links in `README.md` and `docs/readme/README.zh-CN.md`. Commit. The
   version is always three numbers: RoamKey does not start with `-rc.1` or the
   like in it.
2. From a clean checkout of that commit, run the tests and build both installers
   as described in [Building signed installers locally](#building-signed-installers-locally).
3. Install them and check that RoamKey starts.
4. Push the commit to `main`, tag it `vX.Y.Z`, and create a GitHub Release for the
   tag with both installers and a `SHA256SUMS.txt`. The tag has to contain exactly
   the source the installers were built from. Then
   [bring the same source to Gitee](#gitee-as-a-second-download-point).
5. Offer the version to installed copies as described in
   [Publishing the update information](#publishing-the-update-information). Until
   then nobody is told about it by the app.

The first version that can update itself still has to be installed by hand on
every computer: 0.19.2 and earlier do not look for new versions.

## Publishing the update information

RoamKey looks for new versions in the *update information*, a small signed file
that lists up to five versions with their notes, and the size, SHA-256 and
addresses of their installers. RoamKey asks every place at once and uses the
first valid answer, so all have to serve the same file:

- `roamkey-update.json` in the GitHub pre-release `update-feed`;
- `roamkey-update.json` on the branch `update-info` of the Gitee repository
  (versions after 0.19.5 look there);
- `https://roamkey.ai/update/roamkey-update.json`.

A version is offered from the moment this file lists it, and only then.
`scripts/release-update.py` is the only thing that writes it. It needs macOS,
Python 3, `cargo`, and `gh` signed in to an account that can write to the
repository. The [one-time preparation](#preparing-the-update-information-once) has to be done first.

### Offering a version

Write the notes, one file per language, named after the folders in
`roamkey-i18n/locales`: `notes/en.md`, `notes/zh-Hans.md` and so on. English is
required, the others are optional (their users see the English text), and each
may have up to 4000 characters. Then, from the commit that was released:

```sh
scripts/release-update.py publish --version X.Y.Z \
    --macos target/packages/RoamKey-X.Y.Z-macos-arm64.dmg \
    --windows target/packages/RoamKey-X.Y.Z-windows-x64-setup.exe \
    --notes notes --dry-run
```

`--dry-run` only looks and prints what would happen. Run it again without
`--dry-run` to publish. The very first time, and only then, add `--first` to both.

The script

1. checks the installers, the notes, the GitHub Release and the signing key, and
   reads the update information in effect;
2. uploads the installers to every download point that does not have them yet;
3. downloads each one again from its public address and compares it;
4. only when all are the same: signs new update information, replaces it on
   Gitee, on roamkey.ai and last on GitHub, and reads each back. It waits up to
   five minutes for each (`--wait` changes that); Gitee may show the old file
   for about a minute.

It ends with `RoamKey X.Y.Z is published.` Whenever it stops earlier, it says
what users see at that moment. After removing the cause, run the same command
again: it does only what is missing. It never overwrites an installer. If a
download point has a different file under the same name, find out why, delete
that file there by hand, and run the command again.

`scripts/release-update.py verify` changes nothing. It reads the information at
every place, downloads every installer it lists, and marks each line `ok` or
`BAD`.

If no place has the information any more, do not use `--first`: it would
start counting at 1 again, and installed copies ignore a lower number than they
have seen. Put the last published file back with the website command below or on the
Gitee branch, then continue.

### Taking a version back

```sh
scripts/release-update.py withdraw --version X.Y.Z
```

Computers that have not updated yet stop offering the version at their next
check and can no longer start installing it. Those that already have it keep it;
RoamKey never installs an older version. The number cannot be published again.

The installers are not deleted. Also mark the GitHub Release as not
recommended, make the previous one the latest, and change the download links in
`README.md`, `docs/readme/README.zh-CN.md` and on the website back.

The information must always list at least one version. If the faulty version is
the only one, publish a fixed version with a higher number first and withdraw
the faulty one afterwards.

### The copy on Gitee

`publish` and `withdraw` write it through the interface of Gitee, with
`RELEASE_GITEE_TOKEN`. It is on a branch of its own because replacing a file
there is one step; an attachment would have to be deleted first. The branch
holds only this file and a short README, was created on 2026-12-30, and must
not be deleted: the address is built into the app. In another repository,
create it once:

```sh
readme=$(echo 'Update information of RoamKey. Do not edit.' | git hash-object -w --stdin)
tree=$(printf '100644 blob %s\tREADME.md\n' "$readme" | git mktree)
git push https://gitee.com/OWNER/REPO.git \
    "$(git commit-tree "$tree" -m 'Branch for the update information'):refs/heads/update-info"
```

This copy is needed even for a release with `--channel github`, and while the
download point is off: an old copy there would hide the new version from users
that Gitee answers first. If Gitee cannot be reached, the script stops before
changing anything.

### The copy on roamkey.ai

`RELEASE_SITE_FEED_COMMAND` names the command that publishes this copy. The path
of the file is added as its last argument, and it runs from the root of the
repository. It is split into words like in a shell, but not run by one, so
variables and `&&` need an explicit `sh -c`.

The website (whose source is not in the public repository) is replaced as a
whole each time it is deployed. The file therefore belongs in
`website/public/update/`, so that later deployments include it:

```sh
export RELEASE_SITE_FEED_COMMAND="sh -c 'mkdir -p website/public/update && cp \"\$1\" website/public/update/ && exec website/scripts/deploy.sh' sh"
```

- `website/scripts/deploy.sh` reads its target from the environment
  (`ROAMKEY_DEPLOY_HOST` and `ROAMKEY_DEPLOY_PATH`); set that as well.
- This publishes the whole website from the working copy. Make sure that
  `website/` has nothing in it that is not meant to be online yet.
- Its last lines have to include `deploy finished: current -> releases/…`. The
  script then reads the public address itself.
- Commit `website/public/update/roamkey-update.json` afterwards. Deploying a
  working copy without it takes this copy offline, and an older one brings back
  old information. `verify` finds both.

### Preparing the update information, once

RoamKey accepts update information signed with one of two keys: the main key,
and a reserve key that is kept offline in case the main key is lost. Connect a
USB stick, then:

```sh
scripts/release-update.py keygen --backup /Volumes/STICK/roamkey-reserve.key
```

1. The main key goes into the login keychain as “RoamKey update signing key”.
   Programs running under this account can read it there while the keychain is
   unlocked, so make releases only on a computer you trust.
2. The reserve key goes only into the file given. It is refused inside a
   repository. It is not encrypted; USB sticks often cannot restrict who reads
   a file, so keep the stick in a safe place, away from this computer.
3. The command prints both public keys as the value of `RELEASE_KEYS` in
   `roamkey/src/update/keys.rs`. Put it there and commit it before building the
   first release that can update itself. Copies built without keys never look
   for new versions.

On GitHub, leave release immutability off in the settings of the repository;
the file in `update-feed` has to be replaceable. The script creates that
pre-release the first time. If `RELEASE_BUILD_ENABLED` is `true`, set it to
`false` for that first run, because creating any release starts the packaging
workflows.

If both keys are lost, installed copies can never be updated from within the app
again, only by hand.

### When the main key is lost or has leaked

Installed copies already accept the reserve key, so they can still update.

1. Connect the storage with the reserve key. Sign the information in effect
   again by publishing the newest version once more with it, using the same
   installers and notes:

   ```sh
   scripts/release-update.py publish --key-file /Volumes/STICK/roamkey-reserve.key --version X.Y.Z …
   ```

2. Remove the old main key if it is still there, then make the reserve key the
   main key and create a new reserve key on another stick:

   ```sh
   security delete-generic-password -a roamkey-update -s "RoamKey update signing key"
   scripts/release-update.py keygen --from-backup /Volumes/STICK/roamkey-reserve.key \
       --backup /Volumes/STICK2/roamkey-reserve.key
   ```

3. Put the two keys it prints into `keys.rs`, commit, and release a new version
   in the usual way.

If the key leaked, do this at once. Copies accept the leaked key until they have
that new version. It is not enough to install a foreign program, because
installers must also carry the publisher's code signature, but it can be used to
offer wrong information to someone who can also change one of the two places.

### Gitee as a second download point

Download points are listed in `scripts/packaging/update-channels.json`; the app
needs no change when they do. GitHub has to be the first. The second is
<https://gitee.com/xanto-ai/roamkey>, a copy of the public source with the same
installers. For every version, before `publish`:

1. Bring the source and the tag from GitHub to Gitee. Always start from a fresh
   copy of the public repository, so that nothing else can get there:

   ```sh
   copy=$(mktemp -d)
   git clone --bare https://github.com/xanto-ai/roamkey.git "$copy"
   git -C "$copy" rev-parse main 'vX.Y.Z^{commit}'
   gh api repos/xanto-ai/roamkey/commits/main --jq .sha
   gh api repos/xanto-ai/roamkey/commits/vX.Y.Z --jq .sha
   ```

   The first two numbers have to be the same as the last two. If they are not,
   the copy did not come from GitHub itself, for example because a git setting
   sends `https://github.com/` through a mirror; do not push it. Otherwise:

   ```sh
   git -C "$copy" push https://gitee.com/xanto-ai/roamkey.git main vX.Y.Z
   ```

   `publish` stops if Gitee does not have the tag, because Gitee could otherwise
   create it from an older `main`. It does not check which commit the tag has.
2. Set `RELEASE_GITEE_TOKEN` to a personal access token of Gitee with the
   permission `projects`. `publish` then creates the release on Gitee, uploads
   the installers and compares them like those on GitHub.

To add Gitee to a version that is already offered, publish that version again
with the same files and notes. To use another repository, change `repo` and
`branch` (its default branch) of `gitee` under `channels` in
`update-channels.json`. The entry `gitee` under `feed` is the
[update information](#the-copy-on-gitee) and has to match the address in
`roamkey/src/update/keys.rs`.

Uploading, comparing and `gitee-prune` were tried with Gitee itself on
2026-12-25. Its file server ignores requests for a part of a file, so a download
that breaks off there starts again from the beginning; RoamKey handles that.

To stop using Gitee, set `enabled` to `false`, keep `repo`, and publish the
newest version again. Its addresses disappear from the information. If only one
release has to go out without it, add `--channel github`.

Gitee allows 100 MB for one attachment and 1 GB for all attachments of a
repository. A version takes about 39 MB, so there is room for about 25. `publish`
stops when the space does not suffice. To free some:

```sh
scripts/release-update.py gitee-prune --keep 10 --dry-run
scripts/release-update.py gitee-prune --keep 10
```

This deletes the installers of older versions on Gitee, never those of a version
that the update information at any place still lists, whatever `--keep` says.
If that information cannot be read, nothing is deleted. The releases themselves
and everything on GitHub stay.

### Environment variables

| Variable | Purpose |
| --- | --- |
| `RELEASE_SITE_FEED_COMMAND` | Command that publishes the file given as its last argument at `https://roamkey.ai/update/roamkey-update.json`. Required by `publish` and `withdraw`. |
| `RELEASE_GITEE_TOKEN` | Personal access token of Gitee with the permission `projects`. Required by `publish`, `withdraw` and `gitee-prune`. |
| `RELEASE_UPDATE_KEYCHAIN` | Path of another keychain for the main key. Default: the login keychain. |
| `RELEASE_UPDATE_TOOL` | Path of an already built signing tool (`roamkey/examples/update_feed.rs`). By default `cargo` builds it. |

The private keys and the token are never passed as arguments or printed. After
changing the script, run `python3 -I scripts/test-release-update.py`; it uses
nothing but this computer, and needs a Python that is not the one of macOS, such
as Homebrew's.

## Cutting a release with release-plz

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

These are switched off until their secrets exist. Set the repository variable to
`true` to turn one on:

| Variable | Turns on |
| --- | --- |
| `RELEASE_PLZ_ENABLED` | release-plz |
| `RELEASE_BUILD_ENABLED` | The packaging workflows whenever a GitHub Release is published. They upload packages without the signature of the installers below. Running them by hand always works. |
| `CACHIX_ENABLED` | The Nix cache build |

Repository secrets (Settings → Secrets and variables → Actions):

| Secret | Purpose |
| --- | --- |
| `RELEASE_PLZ_TOKEN` | Fine-grained PAT (`contents: write`, `pull-requests: write`). Required so release-plz's tag/Release events trigger the packaging workflows — the default `GITHUB_TOKEN` cannot. |
| `CARGO_REGISTRY_TOKEN` | crates.io token scoped to publish the `roamkey*` crates. |
| `AUR_SSH_KEY` | Private SSH key registered with the AUR account that maintains `roamkey`. |
| macOS signing (optional) | `MACOS_CERTIFICATE_P12_BASE64`, `MACOS_CERTIFICATE_PASSWORD`, `MACOS_NOTARY_APPLE_ID`, `MACOS_NOTARY_TEAM_ID`, `ROAMKEY_SIGNING_PASSWORD` — without these the macOS build falls back to ad-hoc signing. |

## Building signed installers locally

The packaging workflows ship an unsigned Windows zip. These two scripts build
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
| `RELEASE_MAC_NOTARY_KEYCHAIN_PROFILE` | Optional profile saved with `xcrun notarytool store-credentials`. |
| `RELEASE_MAC_NOTARY_APPLE_ID`, `RELEASE_MAC_NOTARY_TEAM_ID`, `RELEASE_MAC_NOTARY_PASSWORD` | Alternative direct credentials for `xcrun notarytool`. Set all three instead of the keychain profile. |
| `RELEASE_WIN_SIGN_COMMAND` | Command that signs the file given as its last argument in place. |

Without them the packages are ad-hoc signed (macOS) or unsigned (Windows)
and are for local testing only.

A certificate held by SimplySign is reachable only from the Windows desktop
session where SimplySign Desktop is signed in. `scripts/packaging/sign-windows.ps1`
signs one file there; from SSH, start it through a scheduled task with an
interactive logon. `RELEASE_WIN_SIGN_COMMAND` then copies the file over, runs
that task and copies the result back.

Without such a command, sign in two steps, as
`ci/jenkins/Jenkinsfile.roamkey-release` does: run `scripts/package-windows.sh`,
sign `target/packaging/windows/RoamKey/roamkey.exe` and
`target/packaging/windows/uninstall.exe` in place, run
`scripts/package-windows.sh --repack`, and sign the installer it writes. Signing
only the installer is not enough: a program that is not signed itself installs,
but refuses every later update.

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
