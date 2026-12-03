# deduxit © Fabian Lukas Grubmüller 2026
# Licensed under the EUPL

# The repository's conventions as checks, so that they never regress:
# `conventions' (every source file starts with the licence header, and no
# comment, README line or line of the manual names the plan that organised the work),
# `typos' (spelling, configured by typos.toml), `release-notes' (each
# release's notes, which GitHub shows, keep a paragraph on one line) and
# `shear' (no dependency a crate declares and never uses).
{ lib, ... }:
{
  perSystem =
    {
      craneLib,
      pkgs,
      workspace,
      ...
    }:
    let
      # The tracked tree but the plan's own files and the data, which
      # quote other projects and name the plan by design.
      tree = lib.fileset.toSource {
        root = ../.;
        fileset = lib.fileset.difference ../. (
          lib.fileset.unions [
            ../plan
            ../bench/results
            ../bench/problems
          ]
        );
      };
    in
    {
      checks = {
        conventions = pkgs.runCommand "check-conventions" { nativeBuildInputs = [ pkgs.ripgrep ]; } ''
          cd ${tree}
          status=0
          # The exporter's Rocq snapshots are its output, not sources.
          sources=$(rg --files --hidden --glob '!.git' \
            --glob '*.rs' --glob '*.nix' --glob '*.toml' --glob '*.sh' \
            --glob '*.py' --glob '*.yml' --glob '*.yaml' --glob '*.pl' --glob '*.ml' \
            --glob '*.v' --glob '!core/tests/snapshots/**/*.v')
          for file in $sources; do
            # The iLeanCoP glue follows leanCoP's GPL code, so it is under
            # the GPL; every other source is under the EUPL.
            case "$file" in
              modules/_provers/ileancop_main.pl) licence='SPDX-License-Identifier: GPL-3.0-or-later' ;;
              *) licence='Licensed under the EUPL' ;;
            esac
            # A script's header follows its shebang line.
            if ! head -n 3 "$file" | rg --quiet --fixed-strings 'deduxit © Fabian Lukas Grubmüller 2026' \
              || ! head -n 4 "$file" | rg --quiet --fixed-strings "$licence"; then
              echo "$file: no licence header"
              status=1
            fi
          done
          # A comment says what the code does or why, in terms of the
          # repository: never a step, a decision number or a file of the
          # plan. `.claude/' is the setup of the sessions themselves.
          plan='plan/|\b[Ss]teps? [0-9]+\b|\bD[0-9]{1,2}a?\b|conduct\.md'
          if rg --line-number --glob '!.claude/**' \
            --glob '*.rs' --glob '*.nix' --glob '*.toml' --glob '*.sh' \
            --glob '*.py' --glob '*.yml' --glob '*.yaml' --glob '*.v' \
            "(//|#|\(\*).*($plan)" .; then
            echo "a comment names the plan"
            status=1
          fi
          if rg --line-number 'plan/|\b[Ss]teps? [0-9]+\b' README.md docs/src; then
            echo "README or the manual names the plan"
            status=1
          fi
          [ "$status" = 0 ] && touch $out
          exit "$status"
        '';

        typos = pkgs.runCommand "check-typos" { nativeBuildInputs = [ pkgs.typos ]; } ''
          cd ${tree}
          typos --config typos.toml .
          touch $out
        '';

        # GitHub shows every newline of a release's notes as a line break,
        # so a paragraph or a bullet of `.github/release-notes/` is one
        # line: a line after a non-blank one starts a list item, a heading,
        # a table row or a quote.
        release-notes = pkgs.runCommand "check-release-notes" { } ''
          cd ${tree}
          awk '
            FNR == 1 { prev = ""; fence = 0 }
            /^```/ { fence = !fence; prev = ""; next }
            fence { next }
            prev != "" && $0 != "" && $0 !~ /^( *[-*] |#|\||>|[0-9]+\. )/ {
              printf "%s:%d: a line break inside a paragraph or a bullet\n", FILENAME, FNR
              bad = 1
            }
            { prev = $0 }
            END { exit bad }
          ' .github/release-notes/*.md
          touch $out
        '';

        shear = craneLib.mkCargoDerivation (
          workspace.commonArgs
          // {
            inherit (workspace) cargoArtifacts;
            pnameSuffix = "-shear";
            nativeBuildInputs = [ pkgs.cargo-shear ];
            buildPhaseCargoCommand = "cargo shear";
            doInstallCargoArtifacts = false;
          }
        );
      };
    };
}
