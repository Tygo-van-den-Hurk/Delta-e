let
  paths = rec {
    root = ../.;
    share = root + "/share";
    cargoToml = root + "/Cargo.toml";
  };

  cargoTomlStr = builtins.readFile paths.cargoToml;
  cargoToml = builtins.fromTOML cargoTomlStr;
in
{
  perSystem =
    {
      pkgs,
      lib,
      ...
    }:
    {
      packages = rec {
        inherit (pkgs) rust-analyzer;
        inherit (pkgs) stdenv;
        inherit (pkgs) rustc;
        inherit (pkgs) cargo;
        inherit (pkgs) git;
        inherit (pkgs) act;

        default = delta-e;
        delta-e = pkgs.rustPlatform.buildRustPackage (finalAttrs: {
          inherit (cargoToml.package) name;
          inherit (cargoToml.package) version;

          src = paths.root;
          cargoLock.lockFile = paths.root + "/Cargo.lock";

          doInstallCheck = true;
          passthru.updateScript = pkgs.nix-update-script { };
          nativeInstallCheckInputs = with pkgs; [
            versionCheckHook
          ];

          meta = with lib; rec {
            inherit (cargoToml.package) description;
            homepage = "https://github.com/Tygo-van-den-Hurk/Delta-e";
            changelog = "${homepage}/releases/tag/v${finalAttrs.version}";
            license = with licenses; [ mit ];
            maintainers = with maintainers; [ Tygo-van-den-Hurk ];
            platforms = with pkgs.lib.platforms; unix;
            mainProgram = cargoToml.package.name;
          };
        });
      };
    };
}
