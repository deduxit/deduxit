# deduxit © Fabian Lukas Grubmüller 2026
# Licensed under the EUPL

# The app `check-certificate': `nix run github:deduxit/deduxit#check-certificate
# -- proof.v' checks a Rocq certificate the command wrote, against the
# kernels the checks `rocq' and `rocq-deduxit' use (rocq.nix,
# rocq-deduxit.nix): NanoYalla from the input `nanoyalla', deduxit's library
# from the input `rocq-deduxit', and nixpkgs' Rocq and standard library. All
# are on the load path, and the file's own import lines pick the kernel, so
# no flag names it. The program is check-certificate.sh, also the package
# `check-certificate' for `nix shell' and `nix profile install'. And the
# check `check-certificate', which runs the app on certificates the command
# writes. The NanoYalla library built here is the module argument
# `nanoyalla', which rocq.nix compiles its certificates against too.
{ inputs, ... }:
{
  perSystem =
    {
      config,
      pkgs,
      system,
      ...
    }:
    let
      inherit (pkgs) lib;
      rocq = pkgs.rocq-core;
      stdlib = pkgs.rocqPackages.stdlib;
      library = inputs.rocq-deduxit.packages.${system}.rocq-deduxit;
      userContrib = "lib/coq/${rocq.rocq-version}/user-contrib";

      nanoyallaVersion = builtins.head (
        builtins.match "# This is NanoYalla version ([0-9.]+).*" (
          builtins.readFile "${inputs.nanoyalla}/nanoyalla/README.md"
        )
      );

      # NanoYalla installed as a Rocq library: the two files a certificate
      # needs (`macroll' and the `nanoll' it imports), compiled under their
      # logical name. The cut rules the kernel offers in other files are
      # left out, since no certificate uses a cut. One proof of `macroll',
      # the derived rules (`nanoll' holds the kernel), leans on what
      # `intuition' closed up to Rocq 9.1 and is refused from 9.2 on; its
      # last step is written out here. Rocq checks it as it does the rest.
      nanoyalla =
        pkgs.runCommand "nanoyalla-${nanoyallaVersion}"
          {
            nativeBuildInputs = [
              rocq
              stdlib
            ];
            ROCQPATH = "${stdlib}/${userContrib}";
          }
          ''
            export HOME=$TMPDIR
            dir=$out/${userContrib}/NanoYalla
            mkdir -p $dir
            # The kernel's licence (LGPL 2.1) travels with its compiled files.
            cp ${inputs.nanoyalla}/nanoyalla/{nanoll.v,macroll.v,README.md} ${inputs.nanoyalla}/LICENSE $dir/
            chmod -R u+w $dir
            cd $dir
            substituteInPlace macroll.v --replace-fail \
              'induction l1; intuition.' 'clear; induction l1; cbn; congruence.'
            for file in nanoll macroll; do
              rocq compile -R . NanoYalla $file.v >kernel.log 2>&1 || { cat kernel.log; exit 1; }
            done
            rm -f kernel.log .*.aux
          '';

      app = pkgs.writeShellApplication {
        name = "check-certificate";
        runtimeInputs = [
          rocq
          pkgs.coreutils
          pkgs.gnugrep
          pkgs.gnused
        ];
        inheritPath = false;
        runtimeEnv = {
          ROCQ_LOAD_PATH = lib.concatMapStringsSep ":" (package: "${package}/${userContrib}") [
            stdlib
            nanoyalla
            library
          ];
          ROCQ_VERSION = rocq.version;
          NANOYALLA_VERSION = nanoyallaVersion;
          DEDUXIT_VERSION = library.version;
        };
        text = builtins.readFile ./check-certificate.sh;
      };
    in
    {
      _module.args = { inherit nanoyalla; };

      packages.check-certificate = app;

      apps.check-certificate = {
        program = app;
        meta.description = "Check a Rocq certificate that deduxit wrote, against the kernel it names";
      };

      checks.check-certificate =
        pkgs.runCommand "check-check-certificate"
          {
            nativeBuildInputs = [
              app
              config.packages.deduxit-cli
            ];
          }
          ''
            export HOME=$TMPDIR
            # Every search here decides in well under a second, so a decided
            # answer must not wait on a runner's speed: the command's default
            # limit of 2 s once ran out on a slow one.
            deduxit() { command deduxit "$@" --timeout 60s; }
            # Accepted: one certificate for each kernel, a classical one over
            # Prop, which rests on the excluded middle, and a modal one, which
            # imports Deduxit.Modal. The app's output
            # names the kernel it read from the file.
            deduxit prove linear --format rocq --standalone --output nanoyalla.v 'A * B |- B * A'
            deduxit prove linear --mode intuitionistic --format rocq --standalone --output deduxit.v 'A, A -o B |- B'
            deduxit prove ordinary --logic classical --format rocq --standalone --output prop.v \
              '((a -> b) -> a) -> a'
            deduxit prove modal --system S4 --format rocq --standalone --output modal.v '[]p -> [][]p'
            # Not valid, over Prop: its definitions in a module before the
            # lemma (exit status 1, the verdict).
            deduxit prove ordinary --logic classical --format rocq --standalone --output notvalid.v \
              'a -> b, b |- a' || [ "$?" -eq 1 ]
            accepts() {
              check-certificate "$1" | tee log
              grep -q "$2" log || { echo "$1 was not checked against $2"; exit 1; }
            }
            accepts nanoyalla.v NanoYalla
            accepts deduxit.v rocq-deduxit
            accepts prop.v "its standard library"
            accepts modal.v rocq-deduxit
            accepts notvalid.v "alone"
            # Refused, with exit status 1: a statement its proof does not
            # prove, a lemma left admitted, a modal term the library's checker
            # refuses, a lemma proved in a section from
            # a hypothesis that becomes its premise, and a certificate written
            # without its import lines.
            sed 's/tens B A\]/tens A A]/' nanoyalla.v >wrong.v
            if cmp -s nanoyalla.v wrong.v; then echo "no statement was changed"; exit 1; fi
            sed 's/^Qed\.$/Admitted./' deduxit.v >admitted.v
            if cmp -s deduxit.v admitted.v; then echo "no proof was left admitted"; exit 1; fi
            # A modal term whose transitivity step names its edges wrongly.
            sed 's/Trans "w0" "w1" "w2"/Trans "w0" "w2" "w1"/' modal.v >modal-wrong.v
            if cmp -s modal.v modal-wrong.v; then echo "no modal term was changed"; exit 1; fi
            cat >section.v <<'EOF'
            From NanoYalla Require Import macroll.
            Section Absurd.
            Hypothesis absurd : False.
            Lemma certificate (A B : formula) : ll [A; B].
            Proof. destruct absurd. Qed.
            End Absurd.
            EOF
            deduxit prove linear --format rocq --output fragment.v 'A |- A'
            # A definition of the not-valid certificate's module left
            # admitted, which the lemma's assumptions show, and the module
            # under a name no lemma has.
            sed -E "s/^Definition (t'[0-9]+) : (p'[0-9]+) := I\./Definition \1 : \2.\nAdmitted./" \
              notvalid.v >module-admitted.v
            if cmp -s notvalid.v module-admitted.v; then echo "no definition was admitted"; exit 1; fi
            sed "s/certificate'/other'/g" notvalid.v >module-other.v
            # Inside the module: an axiom and a parameter, which the .glob
            # file names, and a module type; beside it, a functor, which
            # needs a module type.
            sed "/^Module certificate'\./a Axiom bad : False." notvalid.v >module-axiom.v
            sed "/^Module certificate'\./a Parameter bad : Prop." notvalid.v >module-parameter.v
            sed "/^Module certificate'\./a Module Type T. End T." notvalid.v >module-type.v
            sed "s/^Module certificate'\./Module Type T. End T.\nModule F (X : T). End F.\n&/" \
              notvalid.v >module-functor.v
            # Imported after its end, so that its names could stand for the
            # statement's; and a module that takes an axiom from a library,
            # by `Declare Module' or `Include', which its lemma's
            # assumptions show.
            sed "/^End certificate'\./a Import certificate'." notvalid.v >module-import.v
            # Imported as it closes, which the .glob file does not show.
            sed "s/^Module certificate'\./Module Import certificate'./" notvalid.v >module-open.v
            sed "s/^Module certificate'\./Module Export certificate'./" notvalid.v >module-export.v
            cat >module-declare.v <<'EOF'
            From Stdlib Require Import EqdepFacts.
            Declare Module certificate' : EqdepElimination.
            Lemma certificate : forall (U : Type) (p : U) (Q : U -> Type) (x : Q p) (h : p = p),
              x = eq_rect p Q x p h.
            Proof. exact certificate'.eq_rect_eq. Qed.
            EOF
            cat >module-include.v <<'EOF'
            From Stdlib Require Import EqdepFacts.
            Module certificate'.
            Include EqdepElimination.
            End certificate'.
            Lemma certificate : forall (U : Type) (p : U) (Q : U -> Type) (x : Q p) (h : p = p),
              x = eq_rect p Q x p h.
            Proof. exact certificate'.eq_rect_eq. Qed.
            EOF
            for forged in module-axiom module-parameter module-type module-functor module-import \
              module-open module-export; do
              if cmp -s notvalid.v "$forged.v"; then echo "$forged.v is unchanged"; exit 1; fi
            done
            refuses() {
              status=0
              check-certificate "$1" >log 2>&1 || status=$?
              cat log
              [ "$status" -eq 1 ] || { echo "$1: exit status $status, not 1"; exit 1; }
            }
            refuses wrong.v
            refuses admitted.v
            refuses modal-wrong.v
            refuses section.v
            refuses module-admitted.v
            refuses module-other.v
            refuses module-axiom.v
            refuses module-parameter.v
            refuses module-type.v
            refuses module-functor.v
            refuses module-import.v
            refuses module-open.v
            refuses module-export.v
            refuses module-declare.v
            refuses module-include.v
            refuses fragment.v
            grep -q -- --standalone log || { echo "no hint for the fragment"; exit 1; }
            touch $out
          '';
    };
}
