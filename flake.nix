{
  description = "A randomly generated christmas tree cli program in rust";

  inputs.nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";

  outputs = { self, nixpkgs }:
    let
      systems = [ "x86_64-linux" ];
      forAllSystems = nixpkgs.lib.genAttrs systems;
    in {
      packages = forAllSystems (system:
        let
          pkgs = nixpkgs.legacyPackages.${system};
        in {
          default = pkgs.rustPlatform.buildRustPackage {
            pname = "rustmas-tree";
            version = "0.1.1";
            src = self;
            cargoLock.lockFile = ./Cargo.lock;

            meta = {
              description = "A randomly generated christmas tree cli program in rust";
              mainProgram = "rustmas-tree";
              platforms = systems;
            };
          };
        });

      devShells = forAllSystems (system:
        let
          pkgs = nixpkgs.legacyPackages.${system};
        in {
          default = pkgs.mkShell {
            packages = with pkgs; [
              rustc
              cargo
              rustfmt
              clippy
              rust-analyzer
              fish
            ];

            shellHook = ''
              exec fish
            '';
          };
        });
    };
}
