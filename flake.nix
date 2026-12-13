{
  description = "OpenFNV";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
    rust-overlay = {
      url = "github:oxalica/rust-overlay";
      inputs.nixpkgs.follows = "nixpkgs";
    };
  };

  outputs =
    { nixpkgs, rust-overlay, ... }:
    let
      systems = [
        "x86_64-linux"
        "aarch64-linux"
      ];

      forAllSystems =
        function:
        nixpkgs.lib.genAttrs systems (
          system:
          let
            pkgs = import nixpkgs {
              inherit system;
              overlays = [ (import rust-overlay) ];
            };
          in
          function pkgs
        );
    in
    {
      devShells = forAllSystems (
        pkgs:
        let
          rust = pkgs.rust-bin.stable."1.100.1".default;
          runtime = with pkgs; [
            alsa-lib
            libx11
            libxcursor
            libxi
            libxkbcommon
            udev
            vulkan-loader
            wayland
          ];
        in
        {
          default = pkgs.mkShell {
            packages = [
              rust
              pkgs.cargo-deny
              pkgs.cargo-mutants
              pkgs.cargo-nextest
              pkgs.nixfmt
              pkgs.pkg-config
              pkgs.prettier
              pkgs.ruff
              pkgs.shfmt
              pkgs.stdenv.cc
              pkgs.taplo
            ]
            ++ runtime
            ++ (with pkgs; [
              ffmpeg
              grim
              jq
              python3
              sway
              vulkan-tools
              wtype
            ]);

            shellHook = ''
              export LD_LIBRARY_PATH=${pkgs.lib.makeLibraryPath runtime}''${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}
            '';
          };

          format = pkgs.mkShell {
            packages = [
              rust
              pkgs.nixfmt
              pkgs.prettier
              pkgs.ruff
              pkgs.shfmt
              pkgs.taplo
            ];
          };
        }
      );
    };
}
