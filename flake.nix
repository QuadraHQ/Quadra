{
  description = "Nix flake for Quadra";

  inputs = {
    nixpkgs.url = "github:nixos/nixpkgs/nixos-unstable";
    flake-utils.url = "github:numtide/flake-utils";
    latest-release = {
      url = "github:QuadraHQ/quadra/v0.54.0";
      flake = false;
    };
  };

  outputs =
    {
      self,
      nixpkgs,
      flake-utils,
      latest-release,
    }:
    flake-utils.lib.eachDefaultSystem (
      system:
      let
        pkgs = nixpkgs.legacyPackages.${system};
        versionOf = src: (fromTOML (builtins.readFile "${src}/Cargo.toml")).package.version;
        buildQuadra =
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

        thisCheckoutIsANewRelease = versionOf self != versionOf latest-release;
        releaseSource = if thisCheckoutIsANewRelease then self else latest-release;
        gitRevision = self.shortRev or self.dirtyShortRev or "unknown";
      in
      {
        packages.quadra = buildQuadra releaseSource "";
        packages.quadra-git = buildQuadra self "+git.${gitRevision}";
        packages.default = self.packages.${system}.quadra;
      }
    );
}
