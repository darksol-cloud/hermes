{
  lib,
  buildRustPackage,
  protobuf,
}:

let
  cargoRoot = ../..;
  cargoToml = fromTOML (builtins.readFile "${cargoRoot}/Cargo.toml");

  hermesSrc = lib.cleanSource ../..;
in

buildRustPackage {
  pname = "hermes";
  version = "0.1.1";

  src = hermesSrc;

  cargoLock = {
    lockFile = "${cargoRoot}/Cargo.lock";
    allowBuiltinFetchGit = true;
  };

  nativeBuildInputs = [ protobuf ];
  PROTOC = "${protobuf}/bin/protoc";
}
