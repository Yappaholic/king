{pkgs ? import <nixos> {}}:
with pkgs; let
  packages = [
    wayland
    wayland-protocols
    libx11
    libGL
    xorg.libxcb
    openssl
    pkg-config
    qt6.qtbase
    xorg.libXi
    xorg.libXcursor
    libxkbcommon
    slint-lsp
    slint-viewer
  ];
in
  clangStdenv.mkDerivation {
    name = "Rust-app-dev";
    buildInputs = packages;
    LD_LIBRARY_PATH = pkgs.lib.makeLibraryPath packages;
  }
