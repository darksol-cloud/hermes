{ pkgs ? import <nixpkgs> { } }:

let
  # Build Hermes
  hermes = pkgs.rustPlatform.buildRustPackage rec {
    pname = "hermes";
    version = "1.0.0";
    src = pkgs.lib.cleanSource ./.;
    cargoLock.lockFile = ./Cargo.lock;
    buildInputs = [ pkgs.protobuf ];
    PROTOC = "${pkgs.protobuf}/bin/protoc";
  };

  # Provide a default hermesd configuration
  defaultConfig = pkgs.writeTextFile {
    name = "hermesd-config";
    destination = "/etc/hermesd/config.toml";
    text = ''
      # Example hermesd configuration

      bgp_daemon = "bird"
      bp_daemon = "ud3tn"
      
      [ud3tn]
      socket = "/socket/path/ud3tn.aap2.socket"
      reader_secret = "a reader secret 23"
      writer_secret = "a writer secret 42"
      
      [bird]
      socket = "/tmp/bird.ctl"
      config = "/etc/bird/bird.conf"
    '';
  };

  # Build a container image
  image = pkgs.dockerTools.buildImage {
    name = "hermes";
    tag = "1.0.0";
    copyToRoot = pkgs.buildEnv {
      name = "hermes-root";
      paths = [ hermes defaultConfig ];
      pathsToLink = [ "/bin" "/etc" ];
    };
    config = {
      Cmd = [ "hermesd" ];
      Env = [
        "HERMESD_CONFIG=/etc/hermesd/config.toml"
      ];
    };
  };
in
{
  inherit hermes image;
}

