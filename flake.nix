{
  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-26.05";

    rust-overlay = {
      url = "github:oxalica/rust-overlay";
      inputs.nixpkgs.follows = "nixpkgs";
    };
  };

  outputs =
    {
      self,
      nixpkgs,
      rust-overlay,
    }:
    let
      systems = [
        "x86_64-linux"
      ];

      forAllSystems =
        fn:
        nixpkgs.lib.genAttrs systems (
          system:
          fn rec {
            pkgs = import nixpkgs {
              inherit system;
              overlays = [ (import rust-overlay) ];
            };
          }
        );
    in
    {
      packages = forAllSystems (
        { pkgs, ... }:
        let
          hermes = import ./nix/packages/hermes.nix {
            inherit (pkgs.rustPlatform) buildRustPackage;
            inherit (pkgs) lib protobuf;
          };

        in
        {
          inherit hermes;
          default = hermes;
        }
      );

      nixosModules.default =
        { ... }:
        {
          imports = [
            ./nix/modules/hermes.nix
          ];
        };

      overlays.default = final: prev: {
        inherit (self.packages.${final.stdenv.hostPlatform.system}) hermes;
        # hermes = import ./nix/packages/hermes.nix { pkgs = final; };
      };
    };
}
