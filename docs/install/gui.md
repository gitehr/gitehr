# Install the GUI

The desktop app is the recommended interface for clinicians and patients trying GitEHR. The preview runs from a source checkout.

!!! note "CLI first"
    [Install the command-line tool](cli.md) first. The app needs it to read and write records.

## Prerequisites

- `cargo` available on your PATH.
- `npm` (Node.js) available on your PATH for the GUI tooling.

### Linux system dependencies

The Tauri GUI on Linux needs WebKit2GTK and a few other system libraries. The list below is for Debian and Ubuntu; adjust for your distribution.

```sh
sudo apt install libwebkit2gtk-4.1-dev \
  build-essential \
  curl \
  wget \
  file \
  libxdo-dev \
  libssl-dev \
  libayatana-appindicator3-dev \
  librsvg2-dev
```

See the [Tauri prerequisites guide](https://tauri.app/start/prerequisites/) for the current package names for your distribution and any additional requirements.

## Run from source

From the repo root:

```sh
s/gui-dev
```

This launches the desktop app in development mode. It runs the same command as `npm run tauri dev` from `gui/`. The app uses [Tauri](https://tauri.app/) with a Rust backend and a React and Mantine interface.

## What's next

- [GUI Quick Start](../gui/quick-start.md) - first-time use.
- [GUI overview](../gui/gui.md) - walkthrough of the main panels.
