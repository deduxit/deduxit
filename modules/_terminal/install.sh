#!/usr/bin/env bash
# deduxit © Fabian Lukas Grubmüller 2026
# Licensed under the EUPL

# Installs the man pages and the shell completions of the command at
# OUT/bin/deduxit under OUT/share, where a distribution and Nix look for
# them: made by the binary itself (`deduxit man`, `deduxit completions`),
# so that they name every command and flag it has. Elvish, PowerShell and
# carapace have no such place: the manual says where a user puts theirs.
# Usage: install.sh OUT
set -euo pipefail

out=$1
deduxit=$out/bin/deduxit
share=$out/share

"$deduxit" man "$share/man/man1"
mkdir -p "$share/bash-completion/completions" "$share/zsh/site-functions" \
  "$share/fish/vendor_completions.d" "$share/nushell/vendor/autoload"
"$deduxit" completions bash >"$share/bash-completion/completions/deduxit"
"$deduxit" completions zsh >"$share/zsh/site-functions/_deduxit"
"$deduxit" completions fish >"$share/fish/vendor_completions.d/deduxit.fish"
"$deduxit" completions nushell >"$share/nushell/vendor/autoload/deduxit.nu"
