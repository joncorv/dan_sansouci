{
  lib,
  craneLib,
  openssl,
  pkg-config,
}:
let
  src = lib.fileset.toSource {
    root = ./.;
    fileset = lib.fileset.unions [
      (craneLib.fileset.commonCargoSources ./.)
      ./.sqlx
    ];
  };

  commonArgs = {
    inherit src;
    strictDeps = true;
    nativeBuildInputs = [ pkg-config ];
    buildInputs = [ openssl ];
    SQLX_OFFLINE = "true";
  };

  cargoArtifacts = craneLib.buildDepsOnly commonArgs;
in
craneLib.buildPackage (
  commonArgs
  // {
    inherit cargoArtifacts;

    meta = {
      description = "Bedrock: The backend for Big-Sky";
      homepage = "https://github.com/joncorv/dan_sansouci";
      license = lib.licenses.mit;
      mainProgram = "bedrock";
    };
  }
)
