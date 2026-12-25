# Settings and the files of a machine: `bmo-app-settings`

The library a service reads its settings through and writes and tidies the files around them with. It
holds the mechanism alone: the shape of the settings, their keys and their defaults are each service's.

## The layered read

- **Four layers, a later one over an earlier:** the defaults the service builds in, the settings
  folder's `settings.toml`, its `settings.local.toml`, then the environment. A file that does not stand
  is passed over; one that does not read fails the read.
- **An environment variable begins with the service's prefix** and `_`, and `__` steps into a table.
- **The settings folder** is the one the service's own variable names, else the folder above the one
  holding the binary, a deployment's root.
- **The data root** is the one the settings name, else `.local/share/bmo/data` under `HOME`; with
  neither it is an error, never a relative path.
- **The base address** of a service is the loopback's where it listens on every address, else the
  address it listens on, an IPv6 one in brackets.

## The tool's env file

A service writes the address and the token its tool program reads into a file under the data root, the
address first, as `NAME=value` lines standing bare: a value that is empty or holds whitespace, a quote,
`#`, `$` or `\` is refused. The file is readable and written by its owner alone and is rewritten only
where its text would change.
Writing it stands on a Unix platform alone; the rest of the crate builds on every platform.

## Reading an env file

A machine's secret files hold one `KEY=value` a line, the value everything after the first `=`,
trimmed. A value may hold spaces and stands unquoted, so they are not read as dotenv files. Where a key
stands twice the last one counts, and an empty value counts as none.

## What an earlier release wrote

Both run before a release reads what they tidy, and both leave a file that holds nothing of theirs
untouched.

- **The console's lines:** `<PREFIX>_ADDRESS=` and `<PREFIX>_TOKEN=` are taken out of
  `env/web-console.env` of the data root (`BMO_DATA_DIR`, else under `HOME`), every other line staying.
  The file a link names is the one written, whole and with its mode.
- **Retired settings:** named tables and `table.key`s are taken out of a settings file, which keeps its
  mode and every other comment; a comment standing directly above a table taken out goes with it. The
  file as it was is kept beside it as `<name>.toml.before-drop`.
