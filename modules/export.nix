# deduxit © Fabian Lukas Grubmüller 2026
# Licensed under the EUPL

# The exports compile and render: every document the core tests
# pin in core/tests/snapshots (the fragments inside a document), and a
# proof in each format as the CLI writes it, with pdfLaTeX from a minimal
# TeX Live, Typst with curryst from nixpkgs and resvg, offline; the CLI's
# PNG and PDF are checked with pngcheck, poppler and veraPDF. The curryst here is the version
# `deduxit::export::typst::CURRYST' names, read from the source, so a change of
# one without the other fails to evaluate; fitchcraft, which Fitch proofs
# use in Typst, likewise by `FITCHCRAFT', and TeX Live's `fitch' for them
# in LaTeX. The LaTeX
# and Typst output names no font, so Typst sees only the fonts it embeds;
# resvg sees one math font and no system font: Euler Math for the
# snapshots, and each math font the command offers (`--font') for its
# drawings in that font, the font's own directory of nixpkgs' TeX Live
# alone. Anything either prints fails the check, so a font they cannot
# find, or a glyph one lacks, is not hidden by a fallback.
{
  perSystem =
    {
      config,
      lib,
      pkgs,
      ...
    }:
    let
      # The certificates for deduxit's Rocq library are the rocq-deduxit
      # check's.
      snapshots = lib.fileset.toSource {
        root = ../core/tests/snapshots;
        fileset = lib.fileset.difference ../core/tests/snapshots ../core/tests/snapshots/deduxit;
      };

      latex = pkgs.texliveBasic.withPackages (ps: [
        ps.amsfonts
        ps.cmll
        ps.ebproof
        ps.fitch
        ps.kvoptions
        ps.standalone
      ]);

      # The version the Typst export writes into its import line.
      curryst = builtins.head (
        builtins.match ''.*pub const CURRYST: &str = "([0-9.]+)";.*'' (
          builtins.readFile ../core/src/export/typst.rs
        )
      );

      # The version the Typst export writes into a Fitch proof's import line.
      fitchcraft = builtins.head (
        builtins.match ''.*pub const FITCHCRAFT: &str = "([0-9.]+)";.*'' (
          builtins.readFile ../core/src/export/typst.rs
        )
      );

      typst = pkgs.typst.withPackages (ps: [
        ps."curryst_${lib.replaceStrings [ "." ] [ "_" ] curryst}"
        ps."fitchcraft_${lib.replaceStrings [ "." ] [ "_" ] fitchcraft}"
      ]);

      # Each math font of `--font', the name a PDF embeds it under, and its
      # directory in nixpkgs' TeX Live, which holds no other math font of
      # its family.
      tex = package: "${pkgs.texlivePackages.${package}.tex}/fonts/opentype/public/${package}";
      fonts = [
        {
          name = "euler";
          embedded = "Euler-Math";
          dir = tex "euler-math";
        }
        {
          name = "stix-two";
          embedded = "STIXTwoMath-Regular";
          dir = tex "stix2-otf";
        }
        {
          name = "garamond";
          embedded = "Garamond-Math";
          dir = tex "garamond-math";
        }
        {
          name = "asana";
          embedded = "Asana-Math";
          dir = tex "asana-math";
        }
        # The package holds New Computer Modern's every font, its Regular
        # math font of the same family among them: the Book weight alone,
        # with the licence deduxit gives it, since this path is one file of
        # the package and the public cache may hold it.
        {
          name = "new-computer-modern";
          embedded = "NewCMMath-Book";
          dir = pkgs.runCommand "newcm-math-book" { } ''
            mkdir $out
            cp ${tex "newcomputermodern"}/NewCMMath-Book.otf $out/
            cp ${../cli/fonts/NewCMMath-Book-LICENSE.txt} $out/NewCMMath-Book-LICENSE.txt
          '';
        }
      ];
      eulerMath = tex "euler-math";
    in
    {
      checks.export =
        pkgs.runCommand "check-export"
          {
            nativeBuildInputs = [
              config.packages.deduxit-cli
              latex
              typst
              pkgs.resvg
              pkgs.pngcheck
              pkgs.poppler-utils
              pkgs.verapdf
            ];
          }
          ''
            export HOME=$TMPDIR
            # Every search here decides in well under a second, so a decided
            # answer must not wait on a runner's speed: the command's default
            # limit of 2 s once ran out on a slow one.
            deduxit() { command deduxit "$@" --timeout 60s; }
            cp ${snapshots}/* .
            # The command's fragments, the form it writes by default, beside
            # the library's snapshots.
            deduxit prove linear --mode intuitionistic --format latex '!A, A -o B |- B * !A' >cli-default.frag.tex
            deduxit prove linear --format typst 'A & B, !C |- (B + A) * !C' >cli-default.frag.typ
            # A fragment goes into a document of the packages it names.
            for file in *.frag.tex; do
              {
                printf '\\documentclass{article}\n\\usepackage{amssymb}\n'
                printf '\\usepackage{cmll}\n\\usepackage{ebproof}\n\\begin{document}\n'
                cat "$file"
                printf '\n\\end{document}\n'
              } >"''${file%.frag.tex}-fragment.tex"
              rm "$file"
            done
            for file in *.frag.typ; do
              {
                printf '#import "@preview/curryst:${curryst}": prooftree, rule\n'
                printf '#set page(width: auto, height: auto, margin: 5pt)\n'
                cat "$file"
              } >"''${file%.frag.typ}-fragment.typ"
              rm "$file"
            done
            deduxit prove linear --mode intuitionistic --format latex --standalone --output cli.tex '!A, A -o B |- B * !A'
            deduxit prove linear --format typst --standalone --output cli.typ 'A & B, !C |- (B + A) * !C'
            deduxit prove linear --mode intuitionistic --format svg --output cli.svg '!A, A -o B |- B * !A'
            deduxit prove linear --net --output cli-net.svg 'A -o B, B -o C |- A -o C'
            # The command's PNG and PDF, rendered with the font it embeds: a
            # valid image, and a PDF whose text is text.
            deduxit prove linear --mode intuitionistic --output cli.png '!A, A -o B |- B * !A' 2>/dev/null
            pngcheck -q cli.png
            deduxit prove linear --net --output cli-net.pdf 'A -o B, B -o C |- A -o C' 2>/dev/null
            deduxit prove linear --mode intuitionistic --output cli.pdf '!A, A -o B |- B * !A' 2>/dev/null
            pdffonts cli.pdf | grep -q Euler-Math
            pdftotext cli.pdf - | grep -q '⊢'
            # Every profile conforms, by veraPDF: PDF/A-4 by default,
            # PDF/A-2u compatible, PDF/A-2a and PDF/UA-1 accessible. The
            # date is the build's SOURCE_DATE_EPOCH.
            deduxit prove linear --mode intuitionistic --style compatible=true --output cli-2u.pdf '!A, A -o B |- B * !A' 2>/dev/null
            deduxit prove linear --mode intuitionistic --style accessible=true --output cli-ua.pdf '!A, A -o B |- B * !A' 2>/dev/null
            for check in "cli.pdf 4" "cli-net.pdf 4" "cli-2u.pdf 2u" "cli-ua.pdf 2a" "cli-ua.pdf ua1"; do
              set -- $check
              verapdf --format text --flavour "$2" "$1" >verdict 2>&1
              grep -q '^PASS' verdict || { cat verdict; exit 1; }
            done
            for file in *.tex; do
              pdflatex -interaction=nonstopmode -halt-on-error "$file" >/dev/null ||
                { cat "''${file%.tex}.log"; exit 1; }
            done
            for file in *.typ; do
              typst compile --ignore-system-fonts "$file" 2>log
              if [ -s log ]; then cat log; exit 1; fi
            done
            for file in *.svg; do
              resvg --skip-system-fonts --use-fonts-dir ${eulerMath} "$file" "''${file%.svg}.png" 2>log
              if [ -s log ]; then cat log; exit 1; fi
            done
            # Each math font: drawings that set every connective, unit and
            # the raised ⊥, rendered by resvg with that font alone, and the
            # command's PNG and PDF, the font embedded and the PDF conforming.
            ${lib.concatMapStrings (font: ''
              mkdir ${font.name} && cd ${font.name}
              deduxit prove linear --font ${font.name} --format svg --output tree.svg '|- ~A par A, 0 + top, ?(B * ~B), bot'
              deduxit prove linear --mode intuitionistic --font ${font.name} --format svg --output ill.svg '!A, A -o B, C & D |- B * !A * (C + E)'
              deduxit prove linear --net --font ${font.name} --output net.svg 'A -o B, B -o C |- A -o C'
              for file in *.svg; do
                resvg --skip-system-fonts --use-fonts-dir ${font.dir} "$file" "''${file%.svg}.png" 2>log
                if [ -s log ]; then echo "${font.name}: $file"; cat log; exit 1; fi
              done
              deduxit prove linear --mode intuitionistic --font ${font.name} --output cli.png '!A, A -o B |- B * !A' 2>/dev/null
              pngcheck -q cli.png
              deduxit prove linear --mode intuitionistic --font ${font.name} --output cli.pdf '!A, A -o B, C & D |- B * !A * (C + E)' 2>/dev/null
              pdffonts cli.pdf | grep -q ${font.embedded} || { pdffonts cli.pdf; exit 1; }
              pdftotext cli.pdf - | grep -q '⊸'
              verapdf --format text --flavour 4 cli.pdf >verdict 2>&1
              grep -q '^PASS' verdict || { cat verdict; exit 1; }
              cd ..
            '') fonts}
            touch $out
          '';
    };
}
