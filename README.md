# rsupdater

A small CLI tool to download and update ElvUI.

![GPL-3.0 License](https://img.shields.io/badge/license-GPLv3-blue.svg)

## Features

- Check local and remote versions for necessary updates.
- Remove old folders, add new ones.
- Grabs WoW install location from the registry, if yours is not there, this won't work, add your own directory before compiling.

## Quick start

Build the project with Rust/Cargo:

```powershell
cargo build --release
```

Run the binary (replace paths/flags as needed):

```powershell
.\target\release\rsupdater --help
```

## License

This project is licensed under the GNU General Public License v3.0 or later. See the `LICENSE` file for details.

## Contributing

Contributions are welcome. Please open issues or pull requests. If you plan to publish a fork or derivative, be sure your distribution complies with GPLv3.