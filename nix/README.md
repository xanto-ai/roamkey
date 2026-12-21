# Nix Flake Usage

## Run

```bash
nix run github:xanto-ai/roamkey

# With params
nix run github:xanto-ai/roamkey -- --help

```

## Home-manager module

Add input:

```nix
inputs = {
    roamkey.url = "github:xanto-ai/roamkey";
}
```

Optional: once a [cachix cache](https://app.cachix.org/cache/roamkey) is set up
for this fork, add it as a binary cache for faster package installs.

```nix
nixConfig = {
    extra-substituters = [
        "https://roamkey.cachix.org/"
    ];
    extra-trusted-public-keys = [
        # TODO: add the public key for the `roamkey` cachix cache once it
        # exists, e.g. "roamkey.cachix.org-1:<public-key>"
    ];
};
```

Enable roamkey:

``` nix
{
  inputs,
  ...
}: {
  # Add the Home Manager module
  imports = [inputs.roamkey.homeManagerModules.default];

  programs.roamkey = {
    enable = true;
    # systemd = false;
    # package = inputs.roamkey.packages.${pkgs.stdenv.hostPlatform.system}.default
    # Optional configuration in nix syntax, see config.toml for available options
    # settings = { };
    };
  };
}

```
