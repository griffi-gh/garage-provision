{
  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixpkgs-unstable";

    flake-parts.url = "github:hercules-ci/flake-parts";
    systems.url = "github:nix-systems/default";

    rust-overlay = {
      url = "github:oxalica/rust-overlay";
      inputs.nixpkgs.follows = "nixpkgs";
    };
    crane.url = "github:ipetkov/crane";

    process-compose-flake.url = "github:Platonic-Systems/process-compose-flake";
    services-flake.url = "github:juspay/services-flake";
  };

  outputs =
    inputs@{
      nixpkgs,
      flake-parts,
      systems,
      rust-overlay,
      crane,
      ...
    }:
    flake-parts.lib.mkFlake { inherit inputs; } {
      systems = import systems;
      perSystem =
        { system, ... }:
        let
          overlays = [ (import rust-overlay) ];
          pkgs = import nixpkgs { inherit system overlays; };
          rustToolchain = pkgs.rust-bin.fromRustupToolchainFile ./rust-toolchain.toml;
          craneLib = (crane.mkLib pkgs).overrideToolchain rustToolchain;
          stdenv =
            pkgs:
            if pkgs.stdenv.isLinux then
              pkgs.stdenvAdapters.useMoldLinker pkgs.clangStdenv
            else
              pkgs.clangStdenv;
        in
        {
          devShells.default =
            (craneLib.devShell.override {
              mkShell = pkgs.mkShell.override {
                stdenv = stdenv pkgs;
              };
            })
              rec {
                packages = with pkgs; [
                  nil
                  nixd
                  nixfmt-tree
                  nixfmt-rfc-style
                  taplo-cli
                  taplo-lsp

                  garage_2
                ];

                buildInputs = with pkgs; [
                  cmake
                  pkg-config
                  libclang
                  openssl
                  curl
                ];

                LD_LIBRARY_PATH = pkgs.lib.makeLibraryPath buildInputs;
                RUST_SRC_PATH = "${rustToolchain.availableComponents.rust-src}/lib/rustlib/src/rust/library/";
              };

          formatter = pkgs.nixfmt-tree;
        };
    };
}
