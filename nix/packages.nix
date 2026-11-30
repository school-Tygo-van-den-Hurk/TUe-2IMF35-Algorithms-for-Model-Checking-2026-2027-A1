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
        inherit (pkgs) typst;
        inherit (pkgs) git;
        inherit (pkgs) act;

        default = pkgs.symlinkJoin {
          name = "2imf35-deliverables";
          paths = [
            presentation
            report
            parser
          ];
        };

        report = pkgs.stdenv.mkDerivation rec {
          name = "2imf35-report";

          src = ../docs;
          buildInputs = [ typst ];

          buildPhase = /* Shell */ ''
            runHook preBuild
            typst compile "report.typ"
            runHook postBuild
          '';

          installPhase = /* Shell */ ''
            runHook preInstall
            mkdir -p "$out/share"
            cp "report.pdf" "$out/share/report.pdf"
            runHook postInstall
          '';
        };

        presentation = pkgs.stdenv.mkDerivation rec {
          name = "2imf35-presentation";

          src = ../docs;
          buildInputs = [ typst ];

          buildPhase = /* Shell */ ''
            runHook preBuild
            typst compile "presentation.typ"
            runHook postBuild
          '';

          installPhase = /* Shell */ ''
            runHook preInstall
            mkdir -p "$out/share"
            cp "presentation.pdf" "$out/share/presentation.pdf"
            runHook postInstall
          '';
        };

        parser = pkgs.rustPlatform.buildRustPackage (finalAttrs: {
          inherit (cargoToml.package) name;
          inherit (cargoToml.package) version;

          src = paths.root;
          cargoLock.lockFile = paths.root + "/Cargo.lock";

          doInstallCheck = true;

          meta = with lib; rec {
            inherit (cargoToml.package) description;
            homepage = "https://github.com/school-Tygo-van-den-Hurk/TUe-2IMF35-Algorithms-for-Model-Checking-2026-2027-A1";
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
