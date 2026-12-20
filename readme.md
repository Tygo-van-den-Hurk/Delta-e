<div align="center" style="display:none">
  
# $\delta(e)$

A model checking and mu-calculus validation program. 

  <br>
  <!--~###################################~-->
  <!--~####    Open issues and PRs    ####~-->
  <!--~###################################~-->
  <a href="https://github.com/Tygo-van-den-Hurk/Delta-e/issues?q=is%3Aissue%20state%3Aopen%20label%3Afix">
    <picture>
      <source srcset="https://img.shields.io/github/issues/Tygo-van-den-Hurk/Delta-e/fix?style=flat&labelColor=FFFFFF&color=5277c3&logoColor=5E2751&label=Bug%20Reports" media="(prefers-color-scheme: light)" />
      <img src="https://img.shields.io/github/issues/Tygo-van-den-Hurk/Delta-e/fix?style=flat&labelColor=2F363D&color=415e9a&logoColor=8F5C86&label=Bug%20Reports" alt="open bug reports" />
    </picture>
  </a>
  <a href="https://github.com/Tygo-van-den-Hurk/Delta-e/issues?q=is%3Aissue%20state%3Aopen%20label%3Afeat">
    <picture>
      <source srcset="https://img.shields.io/github/issues/Tygo-van-den-Hurk/Delta-e/feat?style=flat&labelColor=FFFFFF&color=5277c3&logoColor=5E2751&label=Feature%20Requests" media="(prefers-color-scheme: light)" />
      <img src="https://img.shields.io/github/issues/Tygo-van-den-Hurk/Delta-e/feat?style=flat&labelColor=2F363D&color=415e9a&logoColor=8F5C86&label=Feature%20Requests" alt="open feature requests" />
    </picture>
  </a>
  <br>
  <!--~###################################~-->
  <!--~####     Repository Stats      ####~-->
  <!--~###################################~-->
  <a href="./LICENSE">
    <picture>
      <source srcset="https://img.shields.io/github/license/Tygo-van-den-Hurk/Delta-e?style=flat&labelColor=FFFFFF&color=5277c3&logoColor=5E2751&label=Licence" media="(prefers-color-scheme: light)" />
      <img src="https://img.shields.io/github/license/Tygo-van-den-Hurk/Delta-e?style=flat&labelColor=2F363D&color=415e9a&logoColor=8F5C86&label=Licence" alt="The Repository License badge" />
    </picture>
  </a>
  <a href="https://github.com/Tygo-van-den-Hurk/Delta-e/stargazers">
    <picture>
      <source srcset="https://img.shields.io/github/stars/Tygo-van-den-Hurk/Delta-e?style=flat&labelColor=FFFFFF&color=5277c3&label=Stars" media="(prefers-color-scheme: light)" />
      <img src="https://img.shields.io/github/stars/Tygo-van-den-Hurk/Delta-e?style=flat&labelColor=2F363D&color=415e9a&label=Stars" alt="amount of stars on GitHub" />
    </picture>
  </a>
  <a href="https://github.com/Tygo-van-den-Hurk/Delta-e/releases">
  <picture>
      <source srcset="https://img.shields.io/github/release/Tygo-van-den-Hurk/Delta-e?style=flat&display_name=release&label=Release&labelColor=FFFFFF&color=5277c3" media="(prefers-color-scheme: light)" />
      <img src="https://img.shields.io/github/release/Tygo-van-den-Hurk/Delta-e?style=flat&display_name=release&label=Release&labelColor=2F363D&color=415e9a" alt="newest release" />
  </picture>
  </a>
  <br>
  <!--~###################################~-->
  <!--~####      Repository CI/CD     ####~-->
  <!--~###################################~-->
  <a href="https://github.com/Tygo-van-den-Hurk/Delta-e/actions/workflows/many--check-code-build.yaml">
    <picture>
      <source srcset="https://img.shields.io/github/actions/workflow/status/Tygo-van-den-Hurk/Delta-e/many--check-code-build.yaml?style=flat&labelColor=FFFFFF&color=5277c3&logo=GitHub%20Actions&logoColor=000000&branch=main&event=push&label=CI" media="(prefers-color-scheme: light)" />
      <img src="https://img.shields.io/github/actions/workflow/status/Tygo-van-den-Hurk/Delta-e/many--check-code-build.yaml?style=flat&labelColor=2F363D&color=415e9a&logo=GitHub%20Actions&logoColor=FFFFFF&branch=main&event=push&label=CI" alt="Basic CI/CD Checks" />
    </picture>
  </a>
  <a href="https://github.com/Tygo-van-den-Hurk/Delta-e/actions/workflows/push--update-github-pages.yaml">
    <picture>
      <source srcset="https://img.shields.io/github/actions/workflow/status/Tygo-van-den-Hurk/Delta-e/push--update-github-pages.yaml?style=flat&labelColor=FFFFFF&color=5277c3&logo=readthedocs&logoColor=000000&branch=main&event=push&label=Docs" media="(prefers-color-scheme: light)" />
      <img src="https://img.shields.io/github/actions/workflow/status/Tygo-van-den-Hurk/Delta-e/push--update-github-pages.yaml?style=flat&labelColor=2F363D&color=415e9a&logo=readthedocs&logoColor=FFFFFF&branch=main&event=push&label=Docs" alt="Documentation build status" />
    </picture>
  </a>
</div>

## Usage

To check whether a formula holds for a given machine use the `eval` command:

```Shell
$ delta-e eval \
  --state-machine "$DEFINITION" \
  --formula "..."
```

You can either use the `--state-machine` or the `--state-machine-file` option to provide the state-machine definition. For formulas you can use `--formula` or the `--formula-file` options.

If your input is malformed then $\delta(e)$ will give you feedback:

```
$ delta-e ... "[a]<b>" ...
[ERROR]: not valid formula --> 1:7
  |
1 | [a]<b>
  |       ^---
  |
  = expected Expression
```

```
$ delta-e ... "[a]<>true" ...
[ERROR]: not valid formula --> 1:5
  |
1 | [a]< >true
  |     ^---
  |
  = expected Action
```

```
$ delta-e ... "mu .true" ...
[ERROR]: not valid formula --> 1:4
  |
1 | mu  .true
  |    ^---
  |
  = expected FixedPoint
```

## Shell Completions

To generate the completions for your shell run:

```Shell
delta-e completions bash > ~/.local/share/bash-completion/completions/delta-e
delta-e completions zsh  > ~/.local/share/zsh/site-functions/_delta-e
delta-e completions fish > ~/.config/fish/completions/delta-e.fish
```

## License

All files in this repository fall under a [license](./license). Any contributions made will fall under the same [license](./license).
