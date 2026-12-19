{
  description = "Nix flake for Quadra";

  inputs = {
    nixpkgs.url = "github:nixos/nixpkgs/nixos-unstable";
    flake-utils.url = "github:numtide/flake-utils";
  };

  outputs =
    {
      self,
      nixpkgs,
      flake-utils,
    }:
    flake-utils.lib.eachDefaultSystem (
      system:
      let
        pkgs = nixpkgs.legacyPackages.${system};
        cargoToml = fromTOML (builtins.readFile ./Cargo.toml);
        quadra-unwrapped = pkgs.rustPlatform.buildRustPackage {
          pname = "quadra";
          version = cargoToml.package.version;
          src = ./.;
          cargoLock.lockFile = ./Cargo.lock;

          nativeBuildInputs = with pkgs; [
            pkg-config
            wrapGAppsHook4
            lld
            clang
          ];
          buildInputs = with pkgs; [
            gtk4
            gtk4-layer-shell
            libadwaita
            adwaita-icon-theme
            hicolor-icon-theme
            librsvg
          ];

          preFixup = ''
            gappsWrapperArgs+=(
              --prefix XDG_DATA_DIRS : "${pkgs.adwaita-icon-theme}/share"
              --prefix XDG_DATA_DIRS : "${pkgs.hicolor-icon-theme}/share"
            )
          '';

          postInstall = ''
            install -Dm644 data/org.quadrahq.Quadra.desktop \
              "$out/share/applications/org.quadrahq.Quadra.desktop"
            install -Dm644 data/org.quadrahq.Quadra.xml \
              "$out/share/mime/packages/org.quadrahq.Quadra.xml"
            mkdir -p "$out/share/icons"
            cp -r data/icons/hicolor "$out/share/icons/"
          '';
        };
      in
      {
        packages.quadra = pkgs.buildFHSEnv {
          pname = "quadra";
          inherit (quadra-unwrapped) version;
          targetPkgs = pkgs: [
            quadra-unwrapped
            pkgs.sdl3
            pkgs.vulkan-loader
            pkgs.openxr-loader
          ];
          extraBwrapArgs = [ "--ro-bind-try /etc/xdg/openxr /etc/xdg/openxr" ];
          extraPreBwrapCmds = ''
            export QUADRA_FHS_LAUNCHER="$(${pkgs.coreutils}/bin/realpath --no-symlinks "$0")"
          '';
          runScript = "${quadra-unwrapped}/bin/quadra";
          extraInstallCommands = ''
            ln -s ${quadra-unwrapped}/share "$out/share"
          '';
        };
        packages.default = self.packages.${system}.quadra;
      }
    );
}
