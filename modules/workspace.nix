# deduxit © Fabian Lukas Grubmüller 2026
# Licensed under the EUPL

# The cargo workspace through crane. The dependencies are built once
# (`buildDepsOnly', from Cargo.lock) and the CLI and every check start from
# them; `workspace' passes the shared arguments on to checks.nix. A C library
# a crate links goes into `buildInputs' here.
{
  perSystem =
    {
      config,
      craneLib,
      lib,
      pkgs,
      ...
    }:
    let
      inherit (lib) fileset;

      # What each crate is built and tested from. A check's source is the
      # parts it needs, so that a change elsewhere leaves its derivation,
      # and its cached result, as they were: the core crate's tests do not
      # see the command's code, and no Rust check sees the prose (README,
      # the manual and the guide for AI models aside, whose examples the
      # command's tests run), the scripts or the
      # benchmark data. The core crate's export tests draw with the font the
      # command embeds, and its tests of the fonts' tables read the fonts'
      # files.
      parts = {
        core = fileset.unions [
          ../core/Cargo.toml
          # Clippy's configuration for the crate (`disallowed-types`),
          # which crane's cargo sources leave out.
          ../core/clippy.toml
          (craneLib.fileset.commonCargoSources ../core/src)
          # The rule files and their schema, which the library includes
          # as text.
          (fileset.fileFilter (file: file.hasExt "json") ../core/src/rules)
        ];
        core-tests = fileset.unions [
          ../core/tests
          ../cli/fonts
        ];
        cli = fileset.unions [
          ../cli/Cargo.toml
          (craneLib.fileset.commonCargoSources ../cli/src)
          ../cli/fonts
          ../cli/about.toml
          ../cli/about.hbs
          ../LICENSE
        ];
        cli-tests = fileset.unions [
          ../cli/tests
          ../README.md
          ../skills
          ../docs/src
        ];
        # The guide for AI models, an Agent Skill, which the rustdoc site
        # serves.
        guide = ../skills;
        bench = fileset.unions [
          ../bench/Cargo.toml
          (craneLib.fileset.commonCargoSources ../bench/src)
        ];
        # The harness's tests check the manual's chapters on it against its
        # help and its scripts.
        bench-tests = fileset.unions [
          ../bench/tests
          ../docs/src
          (fileset.fileFilter (file: file.hasExt "sh") ../bench)
        ];
        # The bindings, the renderers' module beside them and the tab's
        # settings both read.
        web = fileset.unions [
          ../web/Cargo.toml
          ../web/build.rs
          ../web/about.toml
          ../web/about.hbs
          (craneLib.fileset.commonCargoSources ../web/src)
          ../web-render/Cargo.toml
          ../web-render/build.rs
          (craneLib.fileset.commonCargoSources ../web-render/src)
          ../web-tab/Cargo.toml
          (craneLib.fileset.commonCargoSources ../web-tab/src)
          ../LICENSE
        ];
        # The bindings' tests render with the font the command embeds, and
        # hold the protocol's kinds to the schema the manual publishes.
        web-tests = fileset.unions [
          ../web/tests
          ../web-render/tests
          ../cli/fonts
          ../docs/src/wire.schema.json
        ];
        # The last releases under the old names, linlog and linlog-cli.
        compat = fileset.unions [
          ../compat/linlog/Cargo.toml
          ../compat/linlog-cli/Cargo.toml
          (craneLib.fileset.commonCargoSources ../compat/linlog/src)
          (craneLib.fileset.commonCargoSources ../compat/linlog-cli/src)
        ];
      };

      # cargo loads every member of the workspace, so every source keeps
      # every member's manifest, and `stubMembers' gives a member left out
      # an empty file for each target its manifest names; nothing builds
      # them.
      filesetOf =
        names:
        fileset.unions (
          [
            ../Cargo.toml
            ../Cargo.lock
            ../core/Cargo.toml
            ../cli/Cargo.toml
            ../bench/Cargo.toml
            ../web/Cargo.toml
            ../web-render/Cargo.toml
            ../web-tab/Cargo.toml
            ../compat/linlog/Cargo.toml
            ../compat/linlog-cli/Cargo.toml
          ]
          ++ map (name: parts.${name}) names
        );
      srcOf =
        names:
        fileset.toSource {
          root = ../.;
          fileset = filesetOf names;
        };
      everything = builtins.attrNames parts;

      stubMembers = ''
        for target in cli/src/lib.rs cli/src/main.rs bench/src/main.rs web/src/lib.rs \
          web-render/src/lib.rs web-tab/src/lib.rs \
          compat/linlog/src/lib.rs compat/linlog-cli/src/main.rs; do
          if [ ! -e "$target" ]; then
            mkdir -p "$(dirname "$target")"
            touch "$target"
          fi
        done
      '';

      # The crane arguments of a build from the named parts.
      argsOf =
        names:
        commonArgs
        // {
          src = srcOf names;
          postPatch = stubMembers;
        };

      # Every crate with its tests: the dependencies' build, which reads the
      # manifests alone, and the checks that read the whole workspace.
      commonArgs = {
        src = srcOf everything;
        strictDeps = true;

        buildInputs = lib.optionals pkgs.stdenv.hostPlatform.isDarwin [ pkgs.libiconv ];
      };

      # How cargo selects each crate for its checks. cargo resolves the
      # dependencies' features for the packages it selects, so a crate
      # alone builds some of them otherwise than the whole workspace does:
      # the core crate without the command's `serde_json` features, the
      # harness without `png` and `pdf`.
      selections = {
        core = "--package deduxit --all-features";
        cli = "--package deduxit-cli";
        bench = "--package deduxit-bench";
        web = "--package deduxit-web --package deduxit-web-render --package deduxit-web-tab";
        compat = "--package linlog --package linlog-cli";
      };

      # The dependencies of every crate as its checks and packages select
      # it, in one build tree, so that none of them builds a dependency
      # again.
      depsOnly =
        args:
        craneLib.buildDepsOnly (
          args
          // {
            buildPhaseCargoCommand = lib.concatMapStrings (selection: ''
              cargoWithProfile check --locked --all-targets ${selection}
              cargoWithProfile build --locked ${selection}
            '') (builtins.attrValues selections);
            checkPhaseCargoCommand = lib.concatMapStrings (selection: ''
              cargoWithProfile test --locked --no-run ${selection}
            '') (builtins.attrValues selections);
          }
        );

      cargoArtifacts = depsOnly commonArgs;

      # The API documentation: both crates' rustdoc in one tree. rustdoc
      # writes no top-level index, so one redirects to the core crate.
      # Beside it the guide for AI models: its summary as `llms.txt' (the
      # Agent Skill's body, without its front matter) and its reference as
      # `llms-full.txt' and as the `reference.md' the summary links to.
      rustdoc = craneLib.cargoDoc (
        argsOf [
          "core"
          "cli"
          "guide"
        ]
        // {
          inherit cargoArtifacts;
          cargoDocExtraArgs = "--no-deps --package deduxit --package deduxit-cli";
          env.RUSTDOCFLAGS = "--deny warnings";
          postInstall = ''
            cat > $out/share/doc/index.html <<'EOF'
            <!DOCTYPE html>
            <meta charset="utf-8">
            <title>deduxit</title>
            <meta http-equiv="refresh" content="0; url=deduxit/">
            <a href="deduxit/">deduxit</a>
            EOF
            awk 'n >= 2 && (body || NF) { body = 1; print } /^---$/ { n++ }' \
              skills/deduxit/SKILL.md > $out/share/doc/llms.txt
            install -Dm644 skills/deduxit/reference.md $out/share/doc/reference.md
            install -Dm644 skills/deduxit/reference.md $out/share/doc/llms-full.txt
          '';
        }
      );

      # The dependencies once more with the debug assertions and overflow
      # checks the `test-debug-assertions-*' checks turn on: the flags are
      # part of every artifact, so each of those checks would rebuild them.
      debugAssertions = {
        CARGO_PROFILE_RELEASE_DEBUG_ASSERTIONS = "true";
        CARGO_PROFILE_RELEASE_OVERFLOW_CHECKS = "true";
      };
      cargoArtifactsDebugAssertions = depsOnly (
        commonArgs
        // debugAssertions
        // {
          pname = "deduxit-workspace-debug-assertions";
        }
      );
    in
    {
      _module.args.workspace = {
        # Every crate with its tests, for the checks that read all of it.
        fileset = filesetOf everything;
        inherit
          argsOf
          selections
          commonArgs
          cargoArtifacts
          cargoArtifactsDebugAssertions
          debugAssertions
          ;
      };

      packages = {
        deduxit-cli = craneLib.buildPackage (
          argsOf [
            "core"
            "cli"
          ]
          // {
            inherit cargoArtifacts;
            inherit (craneLib.crateNameFromCargoToml { cargoToml = ../cli/Cargo.toml; }) pname;
            # The crates inherit the workspace's version.
            inherit (craneLib.crateNameFromCargoToml { cargoToml = ../Cargo.toml; }) version;
            cargoExtraArgs = "--locked --package deduxit-cli";
            # The `test-cli' check runs them.
            doCheck = false;
            # A copy of the binary carries the licences of what it contains:
            # the EUPL's text, each embedded font's OFL with its notice, and
            # the notices of the crates compiled into it (`dist.nix`).
            # And the man pages and the shell completions, under share/.
            postInstall = ''
              install -Dm644 LICENSE $out/share/doc/deduxit-cli/LICENSE
              install -Dm644 -t $out/share/doc/deduxit-cli cli/fonts/*.txt
              install -Dm644 ${config.packages.notices} $out/share/doc/deduxit-cli/THIRD-PARTY-NOTICES.txt
              bash ${./_terminal/install.sh} $out
            '';
            # The binary is `deduxit', not the package name `nix run' assumes.
            meta.mainProgram = "deduxit";
          }
        );

        # The site CI publishes to GitHub Pages, the `doc' check, which it
        # builds once: the rustdoc of both crates, `deduxit' and `deduxit_cli', in
        # one tree, and the manual under `manual/' (`manual.nix'), put
        # together after both are built, so that a change of either leaves
        # the other's build as it was.
        doc = pkgs.runCommand "deduxit-doc" { } ''
          mkdir -p $out/share
          cp -r ${rustdoc}/share/doc $out/share/doc
          chmod u+w $out/share/doc
          cp -r ${config.packages.manual} $out/share/doc/manual
        '';

        default = config.packages.deduxit-cli;
      };
    };
}
