set working-directory := ".."

# Publish the mancer crate. Extra args go to cargo publish, for example `just publish::mancer --dry-run`.
mancer *args:
    cargo publish -p mancer {{ args }}

# Publish the mancer-common crate. Extra args go to cargo publish, for example `just publish::common --dry-run`.
common *args:
    cargo publish -p mancer-common {{ args }}

# Publish the mancer-nyx crate. Extra args go to cargo publish, for example `just publish::nyx --dry-run`.
nyx *args:
    cargo publish -p mancer-nyx {{ args }}

# Publish the mancer-rem crate. Extra args go to cargo publish, for example `just publish::rem --dry-run`.
rem *args:
    cargo publish -p mancer-rem {{ args }}

# Publish mancer/morpheus to the `morpheus` git remote. Extra args go to git push, for example `just publish::morpheus --dry-run`.
# .packagist is gitignored and holds PACKAGIST_USERNAME and PACKAGIST_TOKEN.
morpheus *args:
    #!/usr/bin/env bash
    set -euo pipefail
    version="$(php -r 'echo json_decode(file_get_contents("packages/morpheus/composer.json"))->version;')"
    split="$(git subtree split --prefix=packages/morpheus HEAD)"
    git push {{ args }} morpheus "$split:refs/heads/main"
    git push {{ args }} morpheus "$split:refs/tags/v${version}"
    [[ " {{ args }} " == *" --dry-run "* ]] && exit 0
    source .packagist
    packagist() {
        curl -fsS -X POST -H 'Content-Type: application/json' \
            -H "Authorization: Bearer ${PACKAGIST_USERNAME}:${PACKAGIST_TOKEN}" \
            "https://packagist.org/api/$1" \
            -d '{"repository":"https://github.com/afteralec/mancer-morpheus"}'
    }
    packagist update-package || packagist create-package
