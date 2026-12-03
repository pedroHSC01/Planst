#!/usr/bin/env bash
# Publishes a new Planst version on GitHub Releases, which is where the app looks for updates.
#
#   scripts/release.sh 0.2.0
#
# 1. sets the version in tauri.conf.json and Cargo.toml (and commits it);
# 2. runs the tests;
# 3. builds the AppImage signed with your update key;
# 4. writes latest.json (the file every installed Planst reads to find updates);
# 5. tags, pushes and creates the release with the AppImage, its signature and latest.json;
# 6. GitHub Actions (.github/workflows/windows.yml) then builds the Windows MSI and portable zip
#    and attaches them to the same release.
#
# The release notes are the "## <version>" section of CHANGELOG.md: write it before running this.
# The signing key is read from $PLANST_SIGNING_KEY (default: ~/.tauri/planst.key). Without it the
# installed apps refuse the update, so keep a backup of that file somewhere safe.
set -euo pipefail

die() { echo "error: $*" >&2; exit 1; }

VERSION="${1:-}"
[[ "$VERSION" =~ ^[0-9]+\.[0-9]+\.[0-9]+(-(alpha|beta|rc)\.[0-9]+)?$ ]] || die "usage: scripts/release.sh <version>, e.g. scripts/release.sh 0.2.0 or 0.3.0-beta.1"
# A pre-release (0.3.0-beta.1) is published as a GitHub pre-release: "releases/latest", where the
# installed apps look for updates, skips it, so only people who download it get the beta.
PRERELEASE=()
[[ "$VERSION" == *-* ]] && PRERELEASE=(--prerelease)
KEY="${PLANST_SIGNING_KEY:-$HOME/.tauri/planst.key}"
TAG="v$VERSION"

cd "$(dirname "$0")/.."
[ -f "$KEY" ] || die "signing key not found at $KEY (set PLANST_SIGNING_KEY)"
command -v gh >/dev/null || die "GitHub CLI (gh) is not installed"
gh auth status >/dev/null 2>&1 || die "run 'gh auth login' first"
cargo tauri --version >/dev/null 2>&1 || die "tauri-cli is missing: cargo install tauri-cli --version '^2' --locked"
git diff --quiet && git diff --cached --quiet || die "commit or stash your changes first"
git rev-parse -q --verify "refs/tags/$TAG" >/dev/null && die "tag $TAG already exists"

REPO="$(gh repo view --json nameWithOwner -q .nameWithOwner)"
OUT="$(mktemp -d)"
trap 'rm -rf "$OUT"' EXIT

# release notes: the "## <version>" section of CHANGELOG.md
python3 - "$VERSION" "$OUT/notes.md" <<'EOF'
import re, sys
version, out = sys.argv[1], sys.argv[2]
text = open("CHANGELOG.md", encoding="utf-8").read()
m = re.search(rf"^## {re.escape(version)}\s*\n(.*?)(?=^## |\Z)", text, re.S | re.M)
if not m or not m.group(1).strip():
    sys.exit(f"error: CHANGELOG.md has no '## {version}' section")
open(out, "w", encoding="utf-8").write(m.group(1).strip() + "\n")
EOF

echo "==> Version $VERSION"
python3 - "$VERSION" <<'EOF'
import json, re, sys
v = sys.argv[1]
p = "src-tauri/tauri.conf.json"
conf = json.load(open(p, encoding="utf-8"))
conf["version"] = v
open(p, "w", encoding="utf-8").write(json.dumps(conf, indent=2, ensure_ascii=False) + "\n")
p = "src-tauri/Cargo.toml"
toml = open(p, encoding="utf-8").read()
toml = re.sub(r'(?m)^version = "[^"]*"', f'version = "{v}"', toml, count=1)
open(p, "w", encoding="utf-8").write(toml)
EOF

echo "==> Tests"
(cd src-tauri && cargo test --quiet)
node tests/check-frontend.mjs

git add src-tauri/tauri.conf.json src-tauri/Cargo.toml src-tauri/Cargo.lock
git diff --cached --quiet || git commit -q -m "Release $TAG"

echo "==> Signed AppImage"
(cd src-tauri && TAURI_SIGNING_PRIVATE_KEY="$(cat "$KEY")" \
  TAURI_SIGNING_PRIVATE_KEY_PASSWORD="${TAURI_SIGNING_PRIVATE_KEY_PASSWORD:-}" \
  cargo tauri build --bundles appimage)
APP="src-tauri/target/release/bundle/appimage/Planst_${VERSION}_amd64.AppImage"
[ -f "$APP" ] && [ -f "$APP.sig" ] || die "build did not produce $APP and its .sig"

echo "==> latest.json"
python3 - "$VERSION" "$APP.sig" "$OUT/notes.md" "https://github.com/$REPO/releases/download/$TAG/$(basename "$APP")" "$OUT/latest.json" <<'EOF'
import json, sys
from datetime import datetime, timezone
version, sig, notes, url, out = sys.argv[1:]
json.dump({
    "version": version,
    "notes": open(notes, encoding="utf-8").read(),
    "pub_date": datetime.now(timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ"),
    "platforms": {"linux-x86_64": {"signature": open(sig).read().strip(), "url": url}},
}, open(out, "w", encoding="utf-8"), indent=2, ensure_ascii=False)
EOF

echo "==> Publishing $TAG"
git tag -a "$TAG" -m "Planst $VERSION"
git push -q origin HEAD
git push -q origin "$TAG"
gh release create "$TAG" "$APP" "$APP.sig" "$OUT/latest.json" \
  --repo "$REPO" --title "Planst $VERSION" --notes-file "$OUT/notes.md" --verify-tag "${PRERELEASE[@]}"

echo "Done: https://github.com/$REPO/releases/tag/$TAG"
echo "The Windows MSI and portable zip are being built by GitHub Actions (workflow \"Windows build\")"
echo "and will be attached to the same release in about 15 minutes."
