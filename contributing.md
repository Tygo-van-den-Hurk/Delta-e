# Contributing

To start contributing make sure you have [Nix](http://nixos.org) installed.
Using the exposed development shell will install all required dependencies:

```Shell
nix develop
```

This will also install git pre-commit hooks. Respect these hooks, they count
towards CI/CD.

Make sure you update/add the documentation when you add a feature or new
behavior, and add tests to the relevant code.

Make sure that your commit follows the [conventional commit spec][ccs]. The
pre-commit hooks will remind you of this.

[ccs]: https://www.conventionalcommits.org/en/v1.0.0/
