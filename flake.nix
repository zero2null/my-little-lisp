{
  description = "My Litte Lisp Interpreter.";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-25.05";
    flake-utils.url = "github:numtide/flake-utils";
    rust-overlay.url = "github:oxalica/rust-overlay";
  };

  outputs =
    {
      self,
      nixpkgs,
      flake-utils,
      rust-overlay,
    }:
    flake-utils.lib.eachDefaultSystem (
      system:
      let
        overlays = [
          (import rust-overlay)
        ];
        pkgs = import nixpkgs {
          inherit system overlays;
        };
        rust = pkgs.rust-bin.stable.latest.default.override {
            extensions = [
              "rust-src" # for rust-analyzer
              "rust-analyzer"
            ];
          };
      in
      with pkgs;
      {
        devShells.default = mkShell {
          buildInputs = [
            dotacat
            cowsay

            rust
          ];

          GREETING = "YET-ANOTHER_GALLERY dev environment";
          shellHook = ''
              echo $GREETING | cowsay | dotacat
          '';
        };

        packages = {

        };
      }
    );
}
