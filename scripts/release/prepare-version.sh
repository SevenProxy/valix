#!/usr/bin/env bash
set -euo pipefail

BUMP_TYPE="${1:-}"
ROOT_CARGO_TOML="Cargo.toml"
TAURI_CONF="apps/frontend/src-tauri/tauri.conf.json"

if [[ -z "$BUMP_TYPE" ]]; then
  echo "Usage: $0 <auto|patch|minor|major>" >&2
  exit 1
fi

case "$BUMP_TYPE" in
  auto|patch|minor|major) ;;
  *)
    echo "Invalid bump type: $BUMP_TYPE" >&2
    echo "Expected one of: auto, patch, minor, major" >&2
    exit 1
    ;;
esac

current_version="$(sed -n 's/^version = "\(.*\)"/\1/p' "$ROOT_CARGO_TOML" | head -n 1)"
if [[ -z "$current_version" ]]; then
  echo "Could not read workspace version from $ROOT_CARGO_TOML" >&2
  exit 1
fi

if [[ ! "$current_version" =~ ^([0-9]+)\.([0-9]+)\.([0-9]+)$ ]]; then
  echo "Current version is not plain SemVer (X.Y.Z): $current_version" >&2
  exit 1
fi

major="${BASH_REMATCH[1]}"
minor="${BASH_REMATCH[2]}"
patch="${BASH_REMATCH[3]}"

compute_next_version() {
  case "$BUMP_TYPE" in
    major)
      echo "$((major + 1)).0.0"
      ;;
    minor)
      echo "${major}.$((minor + 1)).0"
      ;;
    patch)
      echo "${major}.${minor}.$((patch + 1))"
      ;;
    auto)
      local bumped
      if ! command -v git-cliff >/dev/null 2>&1; then
        echo "git-cliff is required for auto bump" >&2
        exit 1
      fi
      bumped="$(git-cliff --config cliff.toml --bumped-version 2>/dev/null || true)"
      bumped="${bumped#v}"
      if [[ -z "$bumped" ]]; then
        echo "Could not determine next version automatically (no releasable conventional commits or no tags yet?)." >&2
        echo "Use patch/minor/major explicitly for the first or manual release." >&2
        exit 1
      fi
      if [[ ! "$bumped" =~ ^[0-9]+\.[0-9]+\.[0-9]+$ ]]; then
        echo "git-cliff returned an invalid version: $bumped" >&2
        exit 1
      fi
      echo "$bumped"
      ;;
  esac
}

next_version="$(compute_next_version)"

if [[ "$next_version" == "$current_version" ]]; then
  echo "Next version ($next_version) is the same as current version ($current_version)." >&2
  exit 1
fi

IFS='.' read -r next_major next_minor next_patch <<< "$next_version"
next_version_code=$((10#$next_major * 1000000 + 10#$next_minor * 1000 + 10#$next_patch))

# Update workspace version (single source of truth).
tmp_file="$(mktemp)"
awk -v new_version="$next_version" '
  BEGIN { replaced = 0 }
  !replaced && /^version = ".*"$/ {
    print "version = \"" new_version "\""
    replaced = 1
    next
  }
  { print }
  END {
    if (!replaced) {
      print "Failed to replace workspace version" > "/dev/stderr"
      exit 1
    }
  }
' "$ROOT_CARGO_TOML" > "$tmp_file"
mv "$tmp_file" "$ROOT_CARGO_TOML"

# Sync Tauri Android versionCode (version name is inherited from Cargo.toml).
if [[ -f "$TAURI_CONF" ]]; then
  tmp_file="$(mktemp)"
  awk -v code="$next_version_code" '
    BEGIN { replaced = 0 }
    /"versionCode"[[:space:]]*:/ {
      sub(/"versionCode"[[:space:]]*:[[:space:]]*[0-9]+/, "\"versionCode\": " code)
      replaced = 1
    }
    { print }
    END {
      if (!replaced) {
        print "Warning: versionCode field not found in " FILENAME > "/dev/stderr"
      }
    }
  ' "$TAURI_CONF" > "$tmp_file"
  mv "$tmp_file" "$TAURI_CONF"
fi

echo "current_version=$current_version"
echo "next_version=$next_version"
echo "next_version_code=$next_version_code"
