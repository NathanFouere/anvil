{
  description = "Anvil: formally verified Kubernetes controllers (dev environment)";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
    verus-flake.url = "github:NathanFouere/verus-flake";
  };

  outputs = { self, nixpkgs, verus-flake }:
    let
      system = "x86_64-linux";
      pkgs = nixpkgs.legacyPackages.${system};
      verus = verus-flake.packages.${system};

      buildTools = [
        verus.rust-bin
        verus.verus
        pkgs.pkg-config
        pkgs.openssl
      ];
      env = {
        # Use the Nix toolchain instead of asking rustup for one.
        VERUS_USE_RUSTUP = "0";
      };

      # nix run .#vreplicaset
      vreplicaset = pkgs.writeShellApplication {
        name = "vreplicaset";
        runtimeInputs = buildTools ++ [ pkgs.patchelf pkgs.kind pkgs.kubectl ];
        runtimeEnv = env;
        text = ''
          cargo verus build --release --bin vreplicaset_controller -- --no-verify
          # use patchelf to avoid nix linking issues (cf . https://antithesis.com/blog/madness/)
          patchelf --set-interpreter /lib64/ld-linux-x86-64.so.2 target/release/vreplicaset_controller
          ./tools/local-test.sh vreplicaset --build
        '';
      };
    in
    {
      apps.${system}.vreplicaset = {
        type = "app";
        program = "${vreplicaset}/bin/vreplicaset";
      };

      devShells.${system}.default = pkgs.mkShell {
        packages = [
          verus.rust-bin
          verus.verus
          pkgs.go
          pkgs.kind
          pkgs.kubectl
        ];
      };
    };
}
