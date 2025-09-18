{ pkgs ? import <nixpkgs> { } }:
pkgs.rustPlatform.buildRustPackage rec {
  pname = "hermes";
  version = "1.0.0";
  src = pkgs.lib.cleanSource ./.;
  cargoLock.lockFile = ./Cargo.lock;
  buildInputs = [ pkgs.protobuf ];
  PROTOC = "${pkgs.protobuf}/bin/protoc";
}
