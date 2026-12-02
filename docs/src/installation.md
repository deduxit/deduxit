# Install deduxit

The command `deduxit` is the package `deduxit-cli`. The shortest ways
in:
- download the package for your system from a
  [release on GitHub](https://github.com/deduxit/deduxit/releases),
  built for Linux, macOS and Windows (the sections below give the
  commands);
- with Rust 1.92 or later, `cargo install --locked deduxit-cli`, from
  [crates.io](https://crates.io/crates/deduxit-cli);
- with Nix, `nix run github:deduxit/deduxit -- --help`, which runs it
  without installing.

| system | install | needs |
|---|---|---|
| Debian, Ubuntu | the release's `.deb` | nothing |
| Fedora | the release's `.rpm` | nothing |
| Arch Linux | the release's package | nothing |
| any Linux | the release's archive, one static binary | nothing |
| NixOS, Nix | the flake | flakes enabled |
| macOS | the release's archive | nothing |
| Windows | the release's `.zip` | nothing |
| any system | `cargo install --locked deduxit-cli` | Rust 1.92 or later |

The files below are those of version 0.8.0; a later release names its
own. For long searches on Linux, a build of your own is faster
([Long searches](#long-searches)).

Every release lists the SHA-256 sums of its files in `SHA256SUMS`. It
also carries an attestation of where they were built, which the GitHub
command checks: `gh attestation verify FILE --repo deduxit/deduxit`. The
files of 0.2.0 and earlier were attested under the repository's former
name, so for them it is `gh attestation verify FILE --repo
linlog-prover/linlog`. The packages and binaries are not signed: each
system's section says what that means there.

## Debian and Ubuntu

```sh
curl -LO https://github.com/deduxit/deduxit/releases/download/v0.8.0/deduxit_0.8.0-1_amd64.deb
sudo apt install ./deduxit_0.8.0-1_amd64.deb
deduxit --version
```

`arm64` instead of `amd64` on an ARM machine. The package holds the
binary, `/usr/bin/deduxit`, the licences under `/usr/share/doc/deduxit`,
and the man pages and shell completions under `/usr/share`; it depends
on nothing. To update, install the
next release's `.deb` the same way; to remove, `sudo apt remove deduxit`.

## Fedora

```sh
sudo dnf install https://github.com/deduxit/deduxit/releases/download/v0.8.0/deduxit-0.8.0-1.x86_64.rpm
deduxit --version
```

`aarch64` instead of `x86_64` on an ARM machine. The package is not
signed, which dnf accepts for a package named on its command line. To
update, install the next release's `.rpm`; to remove, `sudo dnf remove
deduxit`.

## Arch Linux

```sh
curl -LO https://github.com/deduxit/deduxit/releases/download/v0.8.0/deduxit-0.8.0-1-x86_64.pkg.tar.zst
sudo pacman -U ./deduxit-0.8.0-1-x86_64.pkg.tar.zst
deduxit --version
```

The package is for x86_64; on Arch Linux ARM, take the archive below.
It is not signed. pacman checks the signatures of packages from its
repositories, but asks nothing for a file named on its command line. To update, install the next
release's package; to remove, `sudo pacman -R deduxit`.

## Any Linux

The archive holds one statically linked binary, which runs on any
distribution, with README, the licences, the man pages (`man/`) and the
shell completions (`completions/`):

```sh
curl -LO https://github.com/deduxit/deduxit/releases/download/v0.8.0/deduxit-0.8.0-x86_64-unknown-linux-musl.tar.gz
curl -LO https://github.com/deduxit/deduxit/releases/download/v0.8.0/SHA256SUMS
sha256sum --check --ignore-missing SHA256SUMS
tar -xzf deduxit-0.8.0-x86_64-unknown-linux-musl.tar.gz
install -D deduxit-0.8.0-x86_64-unknown-linux-musl/deduxit ~/.local/bin/deduxit
deduxit --version
```

`aarch64` instead of `x86_64` on an ARM machine; `~/.local/bin` is on
the path of most distributions' shells. To update, do the same with the
next release; to remove, `rm ~/.local/bin/deduxit`.

## NixOS and Nix

The flake's default package is the command. Flakes are on with
Determinate Systems' installer; with the official installer, add
`experimental-features = nix-command flakes` to `~/.config/nix/nix.conf`
once.

```sh
nix run github:deduxit/deduxit -- --help                   # run it once, without installing
nix profile add github:deduxit/deduxit/v0.8.0#deduxit-cli   # install a release into your profile
nix profile remove deduxit-cli                                    # and to remove it
```

An entry added by a release's tag stays that release: to update,
remove it and add the next release's tag. One added without a tag
(`github:deduxit/deduxit#deduxit-cli`, the `main` branch, which may
be ahead of the last release) follows it with `nix profile upgrade
deduxit-cli`. The profile names an entry after the package installed,
here `deduxit-cli`.
On Nix before 2.30, `nix profile add` is `nix profile install`. The
package carries the EUPL and the embedded fonts' licences under
`share/doc/deduxit-cli/`.

In a flake of your own, a NixOS or Home Manager configuration say, take
it as an input:

```nix
{
  inputs.nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
  inputs.deduxit.url = "github:deduxit/deduxit/v0.8.0";

  outputs = { nixpkgs, deduxit, ... }: {
    nixosConfigurations.HOST = nixpkgs.lib.nixosSystem {
      system = "x86_64-linux";
      modules = [
        ({ pkgs, ... }: {
          environment.systemPackages = [
            deduxit.packages.${pkgs.stdenv.hostPlatform.system}.default
          ];
        })
      ];
    };
  };
}
```

(`home.packages` takes it the same way.) To update, move the input's tag
and rebuild; to remove, take it out of the list. Nix builds it from
source on first use, which takes a few minutes. The binary cache that
[Development](development.md) names holds the builds of `main` for
x86_64-linux and saves that time once you trust it.

## macOS

```sh
curl -LO https://github.com/deduxit/deduxit/releases/download/v0.8.0/deduxit-0.8.0-aarch64-apple-darwin.tar.gz
curl -LO https://github.com/deduxit/deduxit/releases/download/v0.8.0/SHA256SUMS
shasum -a 256 --check --ignore-missing SHA256SUMS
tar -xzf deduxit-0.8.0-aarch64-apple-darwin.tar.gz
mkdir -p ~/.local/bin
cp deduxit-0.8.0-aarch64-apple-darwin/deduxit ~/.local/bin/
~/.local/bin/deduxit --version
```

`x86_64` instead of `aarch64` on an Intel Mac; add `~/.local/bin` to
your shell's path (`echo 'export PATH="$HOME/.local/bin:$PATH"' >>
~/.zprofile`). The binary is not signed by an Apple developer. Fetched
with `curl` as above it runs; fetched with a browser, macOS marks it and
refuses to open it the first time ("cannot be opened because Apple
cannot check it for malicious software"): remove the mark with `xattr
-d com.apple.quarantine ~/.local/bin/deduxit`, or allow it once under
System Settings, Privacy & Security, "Open Anyway". To update, do the
same with the next release; to remove, `rm ~/.local/bin/deduxit`.

## Windows

In PowerShell:

```powershell
Invoke-WebRequest -OutFile deduxit.zip https://github.com/deduxit/deduxit/releases/download/v0.8.0/deduxit-0.8.0-x86_64-pc-windows-msvc.zip
(Get-FileHash deduxit.zip -Algorithm SHA256).Hash    # compare with the line of SHA256SUMS
Expand-Archive deduxit.zip -DestinationPath "$env:LOCALAPPDATA\Programs"
Rename-Item "$env:LOCALAPPDATA\Programs\deduxit-0.8.0-x86_64-pc-windows-msvc" deduxit
$bin = "$env:LOCALAPPDATA\Programs\deduxit"
[Environment]::SetEnvironmentVariable("Path", [Environment]::GetEnvironmentVariable("Path", "User") + ";$bin", "User")
& "$bin\deduxit.exe" --version
```

`aarch64` instead of `x86_64` on an ARM machine. A new terminal finds
`deduxit` on its path. The program is not signed: if Windows shows
"Windows protected your PC" when it first starts, choose More info, then
Run anyway, or clear the download's mark beforehand with `Unblock-File
"$bin\deduxit.exe"`. To update, replace the folder with the next
release's; to remove, delete it and its entry of the user's `Path`
(Settings, System, About, Advanced system settings, Environment
Variables).

## Any system, with Rust

`cargo install` builds the command from crates.io:

```sh
cargo install --locked deduxit-cli
cargo install --locked deduxit-cli      # later: the newest release
cargo uninstall deduxit-cli             # and to remove it
```

It needs Rust 1.92 or later (a release raises that only with its second
number, 0.2 to 0.3, and never to a Rust less than six months old) and a
C compiler, which links the program. Not every
distribution's own Rust reaches 1.92: Fedora's (`sudo dnf install cargo
gcc`), Arch's (`sudo pacman -S rust gcc`), Ubuntu 26.04's (`sudo apt
install cargo build-essential`) and Homebrew's (`brew install rust`) do;
Debian 13's (1.85; 1.96 in `trixie-backports`) and Ubuntu 24.04's
(1.75) do not. Elsewhere, install Rust with
[rustup](https://rustup.rs), after the C compiler (`sudo apt install
build-essential` on Debian and Ubuntu, `xcode-select --install` on
macOS): on Linux and macOS

```sh
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

and on Windows `rustup-init.exe` from [rustup.rs](https://rustup.rs),
which needs Microsoft's C++ build tools (Visual Studio's "Desktop
development with C++", which rustup-init offers to install). `rustup
update` keeps it current and `rustup self uninstall` removes it.

## Completions and man pages

The packages and Nix install both: the man pages, a page per command
and suite (`man deduxit-prove-linear`), and the completions of bash, zsh,
fish and Nushell. After `cargo install`, or for another shell, write them
yourself. `deduxit completions SHELL` writes a shell's completion
script to standard output, for `bash`, `zsh`, `fish`, `elvish`,
`powershell`, `nushell`, and `carapace`, the completion engine many
shells share:

```console
$ deduxit completions zsh | head -1
#compdef deduxit
```

Put the script where your shell reads completions:

| shell | where |
|---|---|
| bash | `~/.local/share/bash-completion/completions/deduxit` |
| zsh | `_deduxit` in a folder of `$fpath` |
| fish | `~/.config/fish/completions/deduxit.fish` |
| elvish | `eval (deduxit completions elvish \| slurp)` in `rc.elv` |
| PowerShell | `deduxit completions powershell \| Out-String \| Invoke-Expression` in your profile |
| Nushell | `deduxit.nu` in a folder of `$nu.user-autoload-dirs` |
| carapace | `~/.config/carapace/specs/deduxit.yaml` |

`deduxit man DIR` writes the man pages into the folder DIR. `man` reads
them from the `man1` folder of a folder on its path, such as
`~/.local/share/man/man1`.

## Long searches

The release's Linux files hold one binary linked statically against
musl, so that it runs on every distribution. musl's C library is slower
than glibc's at what a search does most. On two searches of about four
seconds (cores of one machine, 2026-11-02), the static binary took 1.26
to 1.45 times as long as a build against glibc, on one thread and on
four alike. For long searches on Linux, build the command on your
machine with `cargo install` or Nix, which link against glibc. For
everything else, the packages are the quicker way in.

## The library

The library is the crate [`deduxit`](https://crates.io/crates/deduxit):

```toml
[dependencies]
deduxit = "0.8"
```

Its features:

| feature | on by default | what it adds | dependencies it brings |
|---|---|---|---|
| `parse` | yes | the text syntaxes, the LLTP, TPTP and `.spec` readers | none |
| `serde` | yes | the JSON forms, and the built-in rule files, which are JSON | `serde` |
| `search` | yes | the engines of every suite and the calls that run them; without it, the data model, the readers, the checkers of proofs, derivations, countermodels and refutations, and the exports, for a program with an engine of its own | none |
| `interactive` | yes | proving step by step; needs `search` | none |
| `export` | yes | LaTeX, Typst and SVG | none |
| `rocq` | yes | the Rocq certificates | none |
| `sat` | yes | the SAT solver that decides ordinary logic by default; needs `search` | `batsat` |
| `protocol` | yes | what each suite offers, run over JSON, and the workspace; needs `parse`, `serde` and `interactive` | `serde_json` |
| `parallel` | no | the search on a thread pool, not for WebAssembly; needs `search` | `rayon` |
| `png`, `pdf` | no | the SVG drawings rendered as PNG and PDF; each turns `export` on | `resvg` with `png` or with `krilla` and `krilla-svg` |

The documentation's examples read and write JSON with `serde_json`,
which you add yourself.
[Use the library](library.md) shows how to call it.

## The Rocq library

The Rocq certificates the command writes (`--format rocq`) are checked
by the NanoYalla kernel or by deduxit's own Rocq library, `rocq-deduxit`,
in its repository
[deduxit/rocq-deduxit](https://github.com/deduxit/rocq-deduxit).
[Check a certificate in Rocq](rocq.md) says how to install each and
check a certificate.
