{
  description = "Tai Chi Wayfarer blog";

  inputs = {
    nixpkgs.url = "github:nixos/nixpkgs?ref=nixos-unstable";
    rust-overlay.url = "github:oxalica/rust-overlay";
    flake-utils.url  = "github:numtide/flake-utils";
    crane.url = "github:ipetkov/crane/v0.24.0";
  };

  outputs = { self, nixpkgs, rust-overlay, flake-utils, crane, ... }:
    {
      # Runs the blog as a systemd service, see nix/module.nix
      nixosModules.default = import ./nix/module.nix;
    }
    // flake-utils.lib.eachDefaultSystem (system:
      let
        overlays = [ (import rust-overlay) ];
        pkgs = import nixpkgs {
          inherit system overlays;
        };
        # rust-toolchain.toml's Rust: rustc, cargo, clippy, rustfmt and
        # rust-analyzer, the same version as the other projects
        rustOf = p: p.rust-bin.fromRustupToolchainFile ./rust-toolchain.toml;
      in
      with pkgs;
      {
        packages.default = callPackage ./nix/package.nix { craneLib = (crane.mkLib pkgs).overrideToolchain rustOf; };

        # Checks the posts and makes their photos ready, see nix/prepare-content.nix
        packages.prepare-content = callPackage ./nix/prepare-content.nix {
          site = self.packages.${system}.default;
        };

        # The module in a virtual machine, see nix/test.nix
        checks.module = import ./nix/test.nix { inherit pkgs self; };

        devShells.default = mkShell {
          shellHook = ''
            # Use the versioned hooks in .githooks (cargo fmt check before commit)
            git config core.hooksPath .githooks 2>/dev/null || true
          '';
          buildInputs = [
            (rustOf pkgs)
            just
            cargo-audit
            watchexec
            watchman
            tailwindcss_4
            exiftool
            vips
          ];
        };
      }
    );
}
