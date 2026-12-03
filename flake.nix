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
        # writeShellApplication does not run pkg-config's setup hook (unlike mkShell):
        # tell it where openssl.pc is, for openssl-sys.
        PKG_CONFIG_PATH = "${pkgs.openssl.dev}/lib/pkgconfig";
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

      # nix run .#vreplicaset
      vhorizontalpodautoscaler = pkgs.writeShellApplication {
        name = "vhorizontalpodautoscaler";
        runtimeInputs = buildTools ++ [ pkgs.patchelf pkgs.kind pkgs.kubectl ];
        runtimeEnv = env;
        text = ''
          # Marche mais crade, ici on se base sur le cache de cargo car le build est relancé dans local-test.sh sans modif
          cargo verus build --release --bin vreplicaset_controller -- --no-verify
          cargo verus build --release --bin vdeployment_controller -- --no-verify
          cargo verus build --release --bin vhorizontalpodautoscaler_controller -- --no-verify
          # use patchelf to avoid nix linking issues (cf . https://antithesis.com/blog/madness/)
          patchelf --set-interpreter /lib64/ld-linux-x86-64.so.2 target/release/vreplicaset_controller
          patchelf --set-interpreter /lib64/ld-linux-x86-64.so.2 target/release/vdeployment_controller
          patchelf --set-interpreter /lib64/ld-linux-x86-64.so.2 target/release/vhorizontalpodautoscaler_controller
          ./tools/local-test.sh vhorizontalpodautoscaler --build
        '';
      };
    in
    {
      apps.${system} = {
        vreplicaset = {
          type = "app";
          program = "${vreplicaset}/bin/vreplicaset";
        };
        vhorizontalpodautoscaler = {
          type = "app";
          program = "${vhorizontalpodautoscaler}/bin/vhorizontalpodautoscaler";
        };
      };

      devShells.${system}.default = pkgs.mkShell {
        inherit env;
        packages = buildTools ++ [
          verus.verus-analyzer
          verus.verusfmt
          pkgs.go
          pkgs.kind
          pkgs.kubectl
          pkgs.patchelf
        ];
      };
    };
}
