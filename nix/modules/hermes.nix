{
  config,
  lib,
  pkgs,
  ...
}:
let
  cfg = config.services.hermes;

in

{
  options.services.hermes = {
    enable = lib.mkEnableOption "Hermes";
    package = lib.mkPackageOption pkgs "hermes" { };
    logLevel = lib.mkOption {
      default = "error";
      description = "Log level of the Hermes service.";
      type = lib.types.enum [
        "trace"
        "debug"
        "info"
        "warn"
        "error"
      ];
    };
    config = lib.mkOption {
      type = lib.types.lines;
      description = "Hermes configuration file.";
    };
  };

  config = lib.mkIf cfg.enable {
    environment.systemPackages = [ cfg.package ];

    environment.etc."hermesd/config.toml".source = pkgs.writeTextFile {
      name = "hermesd";
      text = cfg.config;
    };

    systemd.services.hermes = {
      description = "Hermes, DTN-BGP translator";
      wantedBy = [ "multi-user.target" ];
      environment = {
        HERMESD_CONFIG = "/etc/hermesd/config.toml";
        RUST_LOG = cfg.logLevel;
      };
      serviceConfig = {
        Restart = "always";
        RestartSec = 1;
        User = "hermes";
        Group = "hermes";
        ExecStart = "${lib.getExe' cfg.package "hermesd"}";
      };
    };
    users = {
      users.hermes = {
        description = "Hermes user";
        group = "hermes";
        isSystemUser = true;
      };
      groups.hermes = { };
    };
  };
}
