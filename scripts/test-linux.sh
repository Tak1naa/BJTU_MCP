#!/usr/bin/env bash
set -euo pipefail
packages=$(realpath "${1:-artifacts/linux}")
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
mkdir "$work"/{tar,deb,rpm}
tar -xzf "$packages"/*.tar.gz -C "$work/tar"
dpkg-deb -x "$packages"/*.deb "$work/deb"
rpm2cpio "$packages"/*.rpm | (cd "$work/rpm" && cpio -idm --quiet --no-absolute-filenames)
for dir in "$work"/{tar,deb,rpm}; do
    exe="$dir/usr/bin/campus"
    docs="$dir/usr/share/doc/bjtu-mcp"
    if [[ "$dir" == "$work/tar" ]]; then
        exe="$dir/campus"
        docs="$dir"
    fi
    test -x "$exe"
    cmp "$work/tar/campus" "$exe"
    test -s "$docs/AGENTS.md"
    test -s "$docs/integrations/codex/config.linux.toml"
    test -s "$docs/integrations/codex/campus-assistant/SKILL.md"
    "$exe" --version
    python3 scripts/agent-smoke.py "$exe"
done
