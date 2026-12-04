{
  pkgs,
  config,
  crane,
  ...
}:
let
  craneLib = (crane.mkLib pkgs).overrideToolchain (p: p.rust-bin.stable.latest.minimal);
  bedrock = pkgs.callPackage ../bedrock/package.nix { inherit craneLib; };
in
{

  # All secrets
  sops.secrets.DATABASE_URL = { };
  sops.secrets.TCP_ADDR = { };
  sops.secrets.S3_BUCKET_NAME = { };
  sops.secrets.S3_API_TOKEN = { };
  sops.secrets.S3_ACCOUNT_ID = { };
  sops.secrets.S3_ACCESS_KEY_ID = { };
  sops.secrets.S3_ACCESS_KEY_SECRET = { };
  sops.secrets.S3_API_ENDPOINT = { };
  sops.secrets.DUMMY_DIR = { };

  # auth secrets
  sops.secrets.USERNAME_1 = { };
  sops.secrets.PASSWORD_1 = { };
  sops.secrets.PASSHASH_1 = { };
  sops.secrets.USERNAME_2 = { };
  sops.secrets.PASSWORD_2 = { };
  sops.secrets.PASSHASH_2 = { };
  sops.secrets.COOKIE_VAL = { };

  sops.templates."bedrock.env" = {
    content = ''
      DATABASE_URL=${config.sops.placeholder.DATABASE_URL}
      TCP_ADDR=${config.sops.placeholder.TCP_ADDR}
      S3_BUCKET_NAME=${config.sops.placeholder.S3_BUCKET_NAME}
      S3_API_TOKEN=${config.sops.placeholder.S3_API_TOKEN}
      S3_ACCOUNT_ID=${config.sops.placeholder.S3_ACCOUNT_ID}
      S3_ACCESS_KEY_ID=${config.sops.placeholder.S3_ACCESS_KEY_ID}
      S3_ACCESS_KEY_SECRET=${config.sops.placeholder.S3_ACCESS_KEY_SECRET}
      S3_API_ENDPOINT=${config.sops.placeholder.S3_API_ENDPOINT}
      DUMMY_DIR=${config.sops.placeholder.DUMMY_DIR}

      USERNAME_1=${config.sops.placeholder.USERNAME_1}
      PASSWORD_1=${config.sops.placeholder.PASSWORD_1}
      PASSHASH_1=${config.sops.placeholder.PASSHASH_1}
      USERNAME_2=${config.sops.placeholder.USERNAME_2}
      PASSWORD_2=${config.sops.placeholder.PASSWORD_2}
      PASSHASH_2=${config.sops.placeholder.PASSHASH_2}
      COOKIE_VAL=${config.sops.placeholder.COOKIE_VAL}
    '';
    restartUnits = [ "bedrock.service" ];
  };

  systemd.services.bedrock = {
    description = "Dan Sansouci's Bedrock";
    wantedBy = [ "multi-user.target" ];
    after = [ "network-online.target" ];
    wants = [ "network-online.target" ];

    serviceConfig = {
      ExecStart = "${bedrock}/bin/bedrock";
      Restart = "on-failure";
      DynamicUser = true;
      StateDirectory = "bedrock";
      EnvironmentFile = config.sops.templates."bedrock.env".path;
    };

    environment = {
      RUST_LOG = "info";
      APP_ENV = "prod";
    };
  };
}
