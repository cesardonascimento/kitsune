# Security Policy

## Supported versions

Only the latest release is supported. Please update before reporting an
issue.

## Reporting a vulnerability

Please **don't** open a public issue for a security vulnerability. Instead,
email **doodler@nerdydoodles.com** with a description of the issue and
steps to reproduce it. We'll get back to you as soon as possible.

Kitsune itself doesn't handle your Tailscale credentials or network traffic
directly -- it only shells out to the `tailscale` CLI already installed on
your system and renders whatever it reports back (see `CLAUDE.md`'s
architecture notes). Most realistic security concerns are more likely to be
in how Kitsune invokes that CLI (argument handling, the Flatpak sandbox
permissions, etc.) than in anything handling raw tailnet traffic.
