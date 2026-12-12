{
  description = "modular-resource-viewer";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
  };

  outputs = { self, nixpkgs }:
    let
      systems = [ "x86_64-linux" "aarch64-linux" ];
      eachSystem = f: nixpkgs.lib.genAttrs systems (system: f (import nixpkgs { inherit system; }));
      runtimeLibs = pkgs: with pkgs; [
        libGL
        wayland
        libxkbcommon
        libX11
        libXcursor
        libXrandr
        libXi
      ];
    in
    {
      devShells = eachSystem (pkgs: {
        default = pkgs.mkShell {
          nativeBuildInputs = with pkgs; [
            cargo
            rustc
            rustfmt
            clippy
            pkg-config
          ];
          buildInputs = runtimeLibs pkgs ++ [ pkgs.xkeyboard-config ];
          XKB_CONFIG_ROOT = "${pkgs.xkeyboard-config}/share/X11/xkb";
          shellHook = ''
            export LD_LIBRARY_PATH="${pkgs.lib.makeLibraryPath (runtimeLibs pkgs)}''${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}"
            echo "modular-resource-viewer dev shell"
            echo "  cargo run -- test.json"
          '';
        };
      });

      packages = eachSystem (pkgs: {
        default = pkgs.rustPlatform.buildRustPackage {
          pname = "modular-resource-viewer";
          version = "0.1.0";
          src = ./.;
          cargoLock.lockFile = ./Cargo.lock;
          nativeBuildInputs = [ pkgs.pkg-config pkgs.makeWrapper ];
          buildInputs = runtimeLibs pkgs;
          postInstall = ''
            wrapProgram $out/bin/modular-resource-viewer \
              --prefix LD_LIBRARY_PATH : "${pkgs.lib.makeLibraryPath (runtimeLibs pkgs)}" \
              --set XKB_CONFIG_ROOT "${pkgs.xkeyboard-config}/share/X11/xkb"
          '';
          meta = with pkgs.lib; {
            description = "A JSON-configured command-output viewer";
            mainProgram = "modular-resource-viewer";
            platforms = platforms.linux;
          };
        };
      });
    };
}
