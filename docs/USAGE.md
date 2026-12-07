<p align="center">🇧🇷 <a href="USAGE.pt-BR.md">Português</a></p>

# Using Kitsune

A quick tour of every screen in the app and what you can do on each one.

## The sidebar

The sidebar is always visible and has three parts:

- **Header** — the Kitsune logo and name, plus a sun/moon button in the
  top-right corner to switch between dark and light themes.
- **Connection card** — your device name, the active account's email, and a
  big switch to connect or disconnect from your tailnet.
- **Navigation** — one entry per screen, covered below.

At the very bottom of the window there's also a slim **Terminal** bar. Click
it to expand a panel showing every `tailscale` command Kitsune has run and
its raw output — useful if you want to see exactly what's happening under
the hood, or to grab a command to run yourself.

## Status

<img src="../assets/screenshots/status.png" alt="Status screen" width="700">

Your device at a glance: connection state, current tailnet, your Tailscale
IPs (click the copy icon next to one to copy it), and the exit node you're
using, if any.

- If this device still needs to log in, you'll see a link to finish
  authentication, with an "Open in browser" shortcut.
- **Log out** signs this device out of Tailscale entirely.
- **Admin console** opens your tailnet's admin console in the browser.
- Any health warnings Tailscale reports show up in a card below.

## Peers

<img src="../assets/screenshots/peers.png" alt="Peers screen" width="700">

Every other machine on your tailnet, with its online/offline status, IP
address, and operating system. Click **Ping** on a peer to jump to the Tools
screen and ping it right away. Peers that can act as an exit node are marked
with an "exit node" tag.

## Exit node

<img src="../assets/screenshots/exit-node.png" alt="Exit node screen" width="700">

Route all of this device's internet traffic — not just tailnet traffic —
through another machine on your tailnet, like a personal VPN exit. Pick
**None** for a direct connection, or any peer that advertises itself as an
exit node. **Allow LAN access** keeps you able to reach your local network
directly while an exit node is active. If no peers currently offer to be an
exit node, Kitsune tells you how to set one up (tap the "?" for the exact
command).

## Preferences

<img src="../assets/screenshots/preferences.png" alt="Preferences screen" width="700">

Settings that control how this device behaves on the network: accepting DNS
configuration and subnet routes from the admin console, Shields Up (blocks
incoming connections), the SSH server, and the web client. Settings with a
"?" next to them have a short explanation a tap away. If this device has an
operator user configured, it's shown at the bottom.

## Accounts

<img src="../assets/screenshots/accounts.png" alt="Accounts screen" width="700">

Every account/tailnet you've logged into on this device. The active one is
marked **Active**; pick **Switch** (or **Log in**, if nothing is active
right now) on any other to reconnect using it — Kitsune asks you to confirm
first. **Remove** forgets an account on this device entirely (you can always
add it back later by logging in again); this also asks for confirmation,
since it can't be undone from inside the app.

## Tools

<img src="../assets/screenshots/tools.png" alt="Tools screen" width="700">

Two quick diagnostics: **Ping** a hostname or IP on your tailnet, or **Run
netcheck** to check your connectivity to Tailscale's own network. Output
shows up right below each one.

## Settings

<img src="../assets/screenshots/settings.png" alt="Settings screen" width="700">

How Kitsune itself behaves, as opposed to Tailscale settings:

- **Start at login** launches Kitsune automatically, minimized to the tray.
- **Close button minimizes to tray** keeps it running in the background
  instead of quitting when you close the window (only available where a
  system tray exists).
- The **About** card shows the installed Kitsune and Tailscale versions, and
  a **Sponsor this project** button if you'd like to support development.
