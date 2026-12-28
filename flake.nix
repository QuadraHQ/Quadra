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
    flake-utils.lib.eachSystem [ "x86_64-linux" "aarch64-linux" ] (
      system:
      let
        pkgs = nixpkgs.legacyPackages.${system};
        cargoToml = fromTOML (builtins.readFile ./Cargo.toml);

        quadra = pkgs.rustPlatform.buildRustPackage {
          pname = "quadra";
          version = cargoToml.package.version;
          src = self;
          cargoLock.lockFile = ./Cargo.lock;

          nativeBuildInputs = with pkgs; [
            lld
            clang
          ];

          postFixup = ''
            patchelf --add-rpath ${
              pkgs.lib.makeLibraryPath (
                with pkgs;
                [
                  libGL
                  libxkbcommon
                  vulkan-loader
                  wayland
                  libx11
                  libxcursor
                  libxi
                  libxrandr
                ]
              )
            } "$out/bin/quadra"
          '';

          postInstall = ''
            install -Dm644 data/org.quadrahq.Quadra.desktop \
              "$out/share/applications/org.quadrahq.Quadra.desktop"
            install -Dm644 data/org.quadrahq.Quadra.xml \
              "$out/share/mime/packages/org.quadrahq.Quadra.xml"
            mkdir -p "$out/share/icons"
            cp -r data/icons/hicolor "$out/share/icons/"
          '';

          meta.mainProgram = "quadra";
        };
      in
      {
        packages.quadra = pkgs.lib.makeOverridable (
          { quadra }:
          pkgs.buildFHSEnv {
            pname = "quadra";
            inherit (quadra) version;
            targetPkgs =
              pkgs: with pkgs; [
                alsa-lib
                curl
                dbus
                glib
                glib-networking
                libdecor
                libdrm
                libgbm
                libGL
                libpulseaudio
                libx11
                libxcursor
                libxext
                libxfixes
                libxi
                libxkbcommon
                libxrandr
                libxscrnsaver
                libxtst
                pipewire
                udev
                vulkan-loader
                wayland
                webkitgtk_6_0
                xdg-utils
                zlib
              ];
            extraPreBwrapCmds = ''
              export QUADRA_FHS_LAUNCHER="$(${pkgs.coreutils}/bin/realpath --no-symlinks "$0")"
            '';
            runScript = "${quadra}/bin/quadra";
            extraInstallCommands = ''
              ln -s ${quadra}/share "$out/share"
            '';
          }
        ) { inherit quadra; };
        packages.quadra-unwrapped = quadra;
        packages.default = self.packages.${system}.quadra;
      }
    );
}
