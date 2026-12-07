# Contributing to Kitsune

Thanks for considering it! Kitsune is a small project maintained in spare
time, so a few guidelines help keep things manageable.

## Before you start

For anything more than a small fix, open an issue or a
[discussion](https://github.com/nerdydoodles/kitsune/discussions) first --
it's a quick way to confirm the approach before you put time into a PR.

## Setting up

You'll need:

- The [Rust toolchain](https://rustup.rs)
- The `tailscale` CLI installed and `tailscaled` running (see the
  [README](README.md#installation))

```sh
git clone https://github.com/nerdydoodles/kitsune.git
cd kitsune
cargo run
```

## Making a change

```sh
cargo build       # debug build, fast iteration
cargo test        # unit tests (pure logic only -- see CLAUDE.md)
cargo clippy      # lint
```

There's no automated UI test suite -- `egui`'s immediate-mode rendering
isn't practically unit-testable. If your change touches a screen, actually
run the app and look at it before opening the PR.

`CLAUDE.md` in the repo root documents the architecture, the UI conventions,
and a handful of non-obvious pitfalls (window-backend quirks, Flatpak
sandboxing, font rendering bugs, ...) that have already been hit once --
worth a skim before touching `ui/`, `widgets/`, or the packaging configs.

## Submitting a pull request

- Keep PRs focused on one change.
- All changes land via pull request -- direct pushes to `main` aren't
  accepted (branch protection enforces this).
- CI runs `cargo build`, `cargo clippy`, and `cargo test` on every PR; make
  sure it's green.
- If you're adding a user-facing string, add the key to **every** file in
  `locales/`, not just `en.yml` -- a missing key renders as the raw key
  name instead of falling back silently.

## Reporting bugs / requesting features

Use the issue templates -- they ask for the handful of details (version,
install method, distro) that otherwise get asked for in a follow-up comment
anyway.
