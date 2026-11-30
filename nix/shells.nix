{
  perSystem =
    {
      config,
      self',
      pkgs,
      ...
    }:
    let
      formatters = builtins.attrValues config.treefmt.build.programs;
      hooks = config.pre-commit.settings.enabledPackages;
      packages = with self'.packages; [
        rust-analyzer
        stdenv.cc
        cargo
        rustc
        typst
        git
        act
      ];

      buildInputs = packages ++ formatters ++ hooks;

      shellHook = /* Shell */ ''
        ${config.pre-commit.shellHook}
        if [ -f .env ]; then
          source .env
        fi
      '';
    in
    rec {
      devShells.default = devShells.development;
      devShells.development = pkgs.mkShell {
        inherit buildInputs;
        inherit shellHook;
      };
    };
}
