{
  inputs = {
    flake-utils.url = "github:numtide/flake-utils";
    naersk.url = "github:nix-community/naersk";
    nixpkgs.url = "github:NixOS/nixpkgs/nixpkgs-unstable";
    fenix.url = "github:nix-community/fenix";
  };

  outputs = {
    self,
    flake-utils,
    naersk,
    nixpkgs,
    fenix,
  }:
    flake-utils.lib.eachDefaultSystem (system: let
      pkgs = (import nixpkgs) {
        inherit system;
        overlays = [fenix.overlays.default];
      };

      naersk' = pkgs.callPackage naersk {};
      rust-toolchain = fenix.packages.${system}.fromToolchainFile {
        file = ./rust-toolchain.toml;
        sha256 = "sha256-tbL3Qf42g3lOjdr//gz5ZcOdLkLHZGXIPgGiLuThA1s=";
      };

      buildInputs = with pkgs; [
        wayland
        libxkbcommon
        vulkan-loader
        libglvnd
      ];
      nativeBuildInputs = with pkgs; [
        alejandra
        rust-analyzer
        wasm-pack
        rust-toolchain
      ];
    in {
      defaultPackage = naersk'.buildPackage {src = ./.;};

      devShell = pkgs.mkShell {
        inherit nativeBuildInputs buildInputs;
        LD_LIBRARY_PATH = pkgs.lib.makeLibraryPath buildInputs;
      };
    });
}
