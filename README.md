# File Utilities Rust CLI

This is a sandbox project I wrote to learn Rust. It's not meant to be anything more than that.

Currently, it has two subcommands.

## Stat All

The `stat-all` command recursively prints out information related to all files in a given subdirectory:

```sh
Usage: rust_cli stat-all [OPTIONS] --path <PATH>

Options:
  -p, --path <PATH>    The path to search for file recursively
  -d, --depth <DEPTH>  The number of subfolders to traverse [default: 5]
  -h, --help           Print help
```

### Example

```sh
rust_cli stat-all --path ./ --depth 1

Filename: ./Cargo.toml
    Size: 260 B
   Owner: 1000
   Group: 1000
   Perms: -rx-rx-r-- (664)
 Created: 2025-12-26 13:55:40.563467552 -05:00
Accessed: 2025-12-26 13:55:46.825745355 -05:00
Modified: 2025-12-26 13:55:46.804605292 -05:00


Filename: ./README.md
    Size: 321 B
   Owner: 1000
   Group: 1000
   Perms: -rx-rx-r-- (664)
 Created: 2025-12-26 13:58:32.375246 -05:00
Accessed: 2025-12-26 14:00:08.940365778 -05:00
Modified: 2025-12-26 14:00:08.926745200 -05:00


Filename: ./Cargo.lock
    Size: 51.39 kB
   Owner: 1000
   Group: 1000
   Perms: -rx-rx-r-- (664)
 Created: 2025-12-25 18:15:48.203777559 -05:00
Accessed: 2025-12-26 13:55:51.196702200 -05:00
Modified: 2025-12-26 13:55:50.855694676 -05:00


Filename: ./.gitignore
    Size: 8 B
   Owner: 1000
   Group: 1000
   Perms: -rx-rx-r-- (664)
 Created: 2025-12-25 18:15:32.656227434 -05:00
Accessed: 2025-12-25 18:15:40.719633835 -05:00
Modified: 2025-12-25 18:15:32.656227434 -05:00
```

## Serve

The `serve` command starts a simple file server which indexes your file system using [Actix](https://actix.rs/docs/static-files). The files can then be accessed at `<HOST>:<PORT>/static`.

```sh
Starts a file server on the given host and port

Usage: rust_cli serve [OPTIONS]

Options:
  -r, --root-path <ROOT_PATH>  The path to search for file recursively [default: ./]
      --host <HOST>            The host to run on [default: 127.0.0.1]
  -p, --port <PORT>            [default: 8080]
  -h, --help                   Print help
```