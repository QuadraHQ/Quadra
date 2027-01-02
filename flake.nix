{
  description = "Nix flake for Quadra";

  inputs = {
    nixpkgs.url = "github:nixos/nixpkgs/nixos-unstable";
    flake-utils.url = "github:numtide/flake-utils";
    latest-release = {
      url = "github:QuadraHQ/quadra/v0.55.1";
      flake = false;
    };
    latest-release-x86_64-linux = {
      url = "https://github.com/QuadraHQ/quadra/releases/download/v0.55.1/Quadra-v0.55.1-x86_64.tar.gz";
      flake = false;
    };
    latest-release-aarch64-linux = {
      url = "https://github.com/QuadraHQ/quadra/releases/download/v0.55.1/Quadra-v0.55.1-aarch64.tar.gz";
      flake = false;
    };
    rosemary-kernel-module = {
      url = "github:QuadraHQ/rosemary-fork/v0.6.1-quadra.4";
      flake = false;
    };
  };

  outputs =
    {
      self,
      nixpkgs,
      flake-utils,
      latest-release,
      latest-release-x86_64-linux,
      latest-release-aarch64-linux,
      rosemary-kernel-module,
    }:
    let
      prebuiltReleases = {
        x86_64-linux = latest-release-x86_64-linux;
        aarch64-linux = latest-release-aarch64-linux;
      };

      buildRosemaryKernelModule =
        {
          lib,
          stdenv,
          kernel,
          kernelModuleMakeFlags,
        }:
        stdenv.mkDerivation {
          pname = "rosemary-kernel-module";
          version = "1-${kernel.version}";
          src = "${rosemary-kernel-module}/kernel/linux";

          hardeningDisable = [ "pic" ];
          nativeBuildInputs = kernel.moduleBuildDependencies;
          makeFlags = kernelModuleMakeFlags ++ [
            "KDIR=${kernel.dev}/lib/modules/${kernel.modDirVersion}/build"
          ];

          installTargets = [ "modules_install" ];
          installFlags = [
            "-C"
            "${kernel.dev}/lib/modules/${kernel.modDirVersion}/build"
            "M=$(PWD)"
            "INSTALL_MOD_PATH=${placeholder "out"}"
          ];

          meta = {
            license = lib.licenses.gpl2Only;
            platforms = [ "aarch64-linux" ];
          };
        };
    in
    {
      nixosModules.rosemary-kernel-module =
        { config, ... }:
        {
          boot.extraModulePackages = [
            (config.boot.kernelPackages.callPackage buildRosemaryKernelModule { })
          ];
          boot.kernelModules = [ "rosemary" ];
        };
    }
    // flake-utils.lib.eachSystem (builtins.attrNames prebuiltReleases) (
      system:
      let
        pkgs = nixpkgs.legacyPackages.${system};
        versionOf = src: (fromTOML (builtins.readFile "${src}/Cargo.toml")).package.version;

        libraries = with pkgs; [
          gtk4
          gtk4-layer-shell
          libadwaita
          adwaita-icon-theme
          hicolor-icon-theme
          librsvg
        ];
        addIconThemes = ''
          gappsWrapperArgs+=(
            --prefix XDG_DATA_DIRS : "${pkgs.adwaita-icon-theme}/share"
            --prefix XDG_DATA_DIRS : "${pkgs.hicolor-icon-theme}/share"
          )
        '';

        prebuiltQuadra = pkgs.stdenv.mkDerivation {
          pname = "quadra";
          version = versionOf latest-release;
          src = prebuiltReleases.${system};

          nativeBuildInputs = with pkgs; [
            autoPatchelfHook
            wrapGAppsHook4
          ];
          buildInputs = libraries ++ [
            pkgs.stdenv.cc.cc.lib
            pkgs.webkitgtk_6_0
          ];

          installPhase = ''
            runHook preInstall
            mkdir -p "$out"
            cp -r bin share "$out/"
            install -Dm644 ${latest-release}/data/org.quadrahq.Quadra.xml \
              "$out/share/mime/packages/org.quadrahq.Quadra.xml"
            runHook postInstall
          '';

          preFixup = addIconThemes;
          meta.mainProgram = "quadra";
        };

        compileQuadra =
          src: versionSuffix:
          pkgs.rustPlatform.buildRustPackage {
            pname = "quadra";
            version = versionOf src + versionSuffix;
            inherit src;
            cargoLock.lockFile = "${src}/Cargo.lock";

            nativeBuildInputs = with pkgs; [
              pkg-config
              wrapGAppsHook4
              lld
              clang
            ];
            buildInputs = libraries;

            preFixup = addIconThemes;

            postInstall = ''
              install -Dm644 data/org.quadrahq.Quadra.desktop \
                "$out/share/applications/org.quadrahq.Quadra.desktop"
              install -Dm644 data/org.quadrahq.Quadra.xml \
                "$out/share/mime/packages/org.quadrahq.Quadra.xml"
              mkdir -p "$out/share/icons"
              cp -r data/icons/hicolor "$out/share/icons/"
            '';
          };

        runInFhsEnvironment =
          unwrapped:
          pkgs.buildFHSEnv {
            pname = "quadra";
            inherit (unwrapped) version;
            targetPkgs =
              pkgs: with pkgs; [
                alsa-lib
                curl
                dbus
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
                openxr-loader
                pipewire
                sdl3
                udev
                vulkan-loader
                wayland
                webkitgtk_6_0
                zlib
              ];
            extraBwrapArgs = [ "--ro-bind-try /etc/xdg/openxr /etc/xdg/openxr" ];
            extraPreBwrapCmds = ''
              export QUADRA_FHS_LAUNCHER="$(${pkgs.coreutils}/bin/realpath --no-symlinks "$0")"
            '';
            runScript = "${unwrapped}/bin/quadra";
            extraInstallCommands = ''
              ln -s ${unwrapped}/share "$out/share"
            '';
          };

        thisCheckoutIsANewRelease = versionOf self != versionOf latest-release;
        gitRevision = self.shortRev or self.dirtyShortRev or "unknown";
      in
      {
        packages.quadra =
          if thisCheckoutIsANewRelease then
            self.packages.${system}.quadra-source
          else
            runInFhsEnvironment prebuiltQuadra;
        packages.quadra-source = runInFhsEnvironment (
          compileQuadra (if thisCheckoutIsANewRelease then self else latest-release) ""
        );
        packages.quadra-git = runInFhsEnvironment (compileQuadra self "+git.${gitRevision}");
        packages.default = self.packages.${system}.quadra;
      }
    );
}
