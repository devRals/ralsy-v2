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
        sha256 = "sha256-03GgftrzpyK+NMd15fp9oF19r816OaKPbAEKBXLJf3o=";
      };

      buildInputs = with pkgs; [
        # WARN: Added only dependencies can run on devRals's device
        wayland
        libxkbcommon
        vulkan-loader
        libglvnd
      ];
      nativeBuildInputs = with pkgs; [
        alejandra
        wgsl-analyzer
        rust-analyzer
        pnpm
        nodejs
        wasm-pack
        rust-toolchain
      ];
      packages = with pkgs; [
        # WDYM IS NO LONGER SUPPORTED FOR NEVER VERSIONS!?
        #   vitejs
      ];
    in {
      defaultPackage = naersk'.buildPackage {src = ./.;};

      devShell = pkgs.mkShell {
        inherit nativeBuildInputs buildInputs packages;
        LD_LIBRARY_PATH = pkgs.lib.makeLibraryPath buildInputs;
      };
    });
}
