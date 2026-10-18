{
  description = "An FFI bindings generator for Dodo";
  inputs = {
    nixpkgs.url = "github:nixos/nixpkgs/release-26.05";
    rust-overlay = {
      url = "github:oxalica/rust-overlay";
      inputs.nixpkgs.follows = "nixpkgs";
    };
    flake-parts = {
      url = "github:hercules-ci/flake-parts";
      inputs.nixpkgs-lib.follows = "nixpkgs";
    };
    crane.url = "github:ipetkov/crane";
    shelly.url = "github:CertainLach/shelly";
  };
  outputs =
    inputs@{
      nixpkgs,
      flake-parts,
      shelly,
      rust-overlay,
      crane,
      ...
    }:
    flake-parts.lib.mkFlake { inherit inputs; } {
      systems = nixpkgs.lib.systems.flakeExposed;
      imports = [ shelly.flakeModule ];
      perSystem =
        {
          system,
          pkgs,
          config,
          ...
        }:
        let
          rust = pkgs.rust-bin.fromRustupToolchainFile ./rust-toolchain.toml;
          rustDev = rust.override {
            extensions = [
              "rust-src"
              "rust-analyzer"
            ];
          };
          craneLib = (crane.mkLib pkgs).overrideToolchain rust;
          craneLibDev = (crane.mkLib pkgs).overrideToolchain rustDev;
          workspace = (pkgs.lib.importTOML ./Cargo.toml).workspace.package;
        in
        {
          _module.args.pkgs = import nixpkgs {
            inherit system;
            overlays = [ rust-overlay.overlays.default ];
          };
          packages = {
            default = config.packages.dodo-bindgen-cli;
            dodo-bindgen-cli = craneLib.buildPackage {
              pname = "dodo-bindgen-cli";
              inherit (workspace) version;
              src = craneLib.cleanCargoSource ./.;
              strictDeps = true;
              cargoExtraArgs = "--locked -p dodo-bindgen-cli";
              meta.mainProgram = "dodo-bindgen";
            };
          };
          shelly.shells.default = {
            factory = craneLibDev.devShell;
            packages = with pkgs; [
              cargo-insta
              deno
            ];
          };
          formatter = pkgs.nixfmt;
        };
    };
}
