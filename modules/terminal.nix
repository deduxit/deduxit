# deduxit © Fabian Lukas Grubmüller 2026
# Licensed under the EUPL

# The check `terminal': what the `deduxit-cli' package installs for a
# terminal (`_terminal/install.sh'). Each completion script loads in its
# shell (bash registers it, zsh's compinit autoloads it, fish and Nushell
# read it, elvish runs its completer, `_terminal/load.elv`), the carapace
# spec reads as YAML, and
# every man page renders under `mandoc -T lint' without a warning.
# PowerShell is left out: its closure is a .NET runtime, much more than its
# check would show.
{
  perSystem =
    {
      config,
      pkgs,
      ...
    }:
    {
      checks.terminal =
        pkgs.runCommand "check-terminal"
          {
            nativeBuildInputs = [
              pkgs.bash
              pkgs.zsh
              pkgs.fish
              pkgs.elvish
              pkgs.nushell
              pkgs.mandoc
              (pkgs.python3.withPackages (python: [ python.pyyaml ]))
            ];
          }
          ''
            export HOME=$TMPDIR
            deduxit=${config.packages.deduxit-cli}/bin/deduxit
            share=${config.packages.deduxit-cli}/share
            bash -c "source $share/bash-completion/completions/deduxit && complete -p deduxit"
            zsh -f -c "fpath=($share/zsh/site-functions \$fpath); autoload -Uz compinit; \
              compinit -u -D; autoload -Uz +X _deduxit"
            fish --no-execute $share/fish/vendor_completions.d/deduxit.fish
            "$deduxit" completions elvish > deduxit.elv
            elvish -norc ${./_terminal/load.elv}
            nu --no-config-file --commands "source $share/nushell/vendor/autoload/deduxit.nu"
            "$deduxit" completions carapace | python3 -c \
              'import sys, yaml; spec = yaml.safe_load(sys.stdin); assert spec["name"] == "deduxit", spec["name"]'
            "$deduxit" completions powershell | grep -q Register-ArgumentCompleter
            # The fixup phase gzips the pages, and `mandoc -T lint' reads
            # them only unpacked.
            pages=$share/man/man1
            test -f $pages/deduxit.1.gz
            test -f $pages/deduxit-prove-linear.1.gz
            mkdir unpacked
            for page in $pages/*.1.gz; do
              name=$(basename $page .gz)
              gzip -dc $page > unpacked/$name
            done
            warnings=$(mandoc -T lint -W warning unpacked/*.1 2>&1 || true)
            if [ -n "$warnings" ]; then
              echo "$warnings"
              exit 1
            fi
            ls $pages | wc -l > $out
          '';
    };
}
