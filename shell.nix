# Development shell providing the system libraries Tauri needs on NixOS.
#
# Usage:
#   nix-shell                       # enter a shell with all build deps
#   nix-shell --run "npm run tauri dev"
#   nix-shell --run "cd src-tauri && cargo test"
#
# On non-NixOS Linux these libraries come from the distro instead, e.g. Debian:
#   sudo apt install libwebkit2gtk-4.1-dev libgtk-3-dev librsvg2-dev \
#                    libsoup-3.0-dev libdbus-1-dev pkg-config

{ pkgs ? import <nixpkgs> { } }:

pkgs.mkShell {
  nativeBuildInputs = with pkgs; [
    pkg-config
    gobject-introspection
  ];

  buildInputs = with pkgs; [
    gtk3
    webkitgtk_4_1
    librsvg
    libsoup_3
    dbus
    openssl
    glib-networking
  ];

  # Ensure the libraries are also discoverable at run time (e.g. `tauri dev`).
  shellHook = ''
    export LD_LIBRARY_PATH="${pkgs.lib.makeLibraryPath [
      pkgs.gtk3
      pkgs.webkitgtk_4_1
      pkgs.librsvg
      pkgs.libsoup_3
      pkgs.dbus
      pkgs.openssl
      pkgs.glib
      pkgs.cairo
      pkgs.pango
      pkgs.gdk-pixbuf
      pkgs.atk
    ]}:''${LD_LIBRARY_PATH:-}"
  '';
}
