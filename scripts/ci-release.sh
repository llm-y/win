#!/usr/bin/env bash
# The release steps of .github/workflows/release.yml that need no Windows. Needs bash and OpenSSL 3.
#   ci-release.sh keygen                  once, on your own PC: a new update key. The private half goes to
#                                         ~/.winy/update-signing.key, the public half to update-key.pub (commit that one)
#   ci-release.sh check-key               the key in $UPDATE_SIGNING_KEY is the private half of update-key.pub
#   ci-release.sh next-version            the version after the highest v* tag; Cargo.toml's own when that is higher (a manual
#                                         bump). Without any tag: the one after Cargo.toml's
#   ci-release.sh sign <version> <dir>    writes manifest.txt and manifest.sig next to <dir>/Winy.exe
# The key file is the one tools/winy-sign uses: the 32 byte ed25519 seed in hex.
set -euo pipefail
cd "$(dirname "$0")/.."
umask 077

fail() { echo "ci-release: $*" >&2; exit 1; }
unhex() { sed 's/../\\x&/g' | xargs -0 printf '%b'; }
tohex() { od -An -v -tx1 | tr -d ' \n'; }
# PKCS#8 header of an ed25519 key, then the seed
pem() { { printf '302e020100300506032b657004220420%s' "$1" | unhex; } | openssl pkey -inform DER -out "$2" 2>/dev/null; }
public() { openssl pkey -in "$1" -pubout -outform DER | tail -c 32 | tohex; }

tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT

load_key() {
    local seed
    seed=$(printf '%s' "${UPDATE_SIGNING_KEY:-}" | tr -d ' \r\n')
    [ -n "$seed" ] || fail "the secret UPDATE_SIGNING_KEY is not set (Settings > Secrets and variables > Actions)"
    [[ $seed =~ ^[0-9a-fA-F]{64}$ ]] || fail "UPDATE_SIGNING_KEY is not a key: 64 hex digits expected"
    pem "$seed" "$tmp/key.pem" || fail "UPDATE_SIGNING_KEY cannot be read"
    # a release signed with another key would be refused by every installed copy
    [ "$(public "$tmp/key.pem")" = "$(tr -d ' \r\n' < update-key.pub)" ] || fail "UPDATE_SIGNING_KEY does not belong to update-key.pub"
}

case "${1:-}" in
keygen)
    key="$HOME/.winy/update-signing.key"
    [ ! -e "$key" ] || fail "$key already exists: refusing to replace a key that installed copies trust"
    mkdir -p "$(dirname "$key")"
    seed=$(openssl rand -hex 32)
    pem "$seed" "$tmp/key.pem"
    printf '%s' "$seed" > "$key"
    printf '%s\n' "$(public "$tmp/key.pem")" > update-key.pub
    echo "private key: $key (back it up offline, never commit it)"
    echo "public key: update-key.pub (commit it)"
    ;;
check-key)
    load_key
    echo "the signing key matches update-key.pub"
    ;;
next-version)
    cargo=$(sed -n 's/^version = "\([0-9]*\.[0-9]*\.[0-9]*\)"$/\1/p' Cargo.toml | head -n 1)
    [ -n "$cargo" ] || fail "no version in Cargo.toml"
    tag=$(git tag --list 'v*' | sed -n 's/^v\([0-9]*\.[0-9]*\.[0-9]*\)$/\1/p' | sort -V | tail -n 1)
    top=$(printf '%s\n' "$cargo" "$tag" | sort -V | tail -n 1)
    if [ -n "$tag" ] && [ "$top" != "$tag" ]; then
        echo "v$cargo"
    else
        echo "v${top%.*}.$((${top##*.} + 1))"
    fi
    ;;
sign)
    version=${2:?version} dir=${3:?folder}
    [[ $version =~ ^v[0-9]+\.[0-9]+\.[0-9]+$ ]] || fail "version must look like v0.2.0"
    [ -s "$dir/Winy.exe" ] || fail "$dir/Winy.exe is missing"
    load_key
    sha=$(sha256sum < "$dir/Winy.exe" | cut -d ' ' -f 1)
    printf 'winy-manifest 1\nversion %s\n%s Winy.exe\n' "$version" "$sha" > "$dir/manifest.txt"
    openssl pkeyutl -sign -rawin -inkey "$tmp/key.pem" -in "$dir/manifest.txt" -out "$tmp/sig"
    printf '%s\n' "$(tohex < "$tmp/sig")" > "$dir/manifest.sig"
    chmod 644 "$dir/manifest.txt" "$dir/manifest.sig"
    ;;
*) fail "usage: ci-release.sh keygen | check-key | next-version | sign <version> <dir>" ;;
esac
