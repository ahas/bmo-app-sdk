# Changelog

All notable changes to this project are documented in this file.
The format is based on Keep a Changelog, and this project adheres to Semantic Versioning.

## Unreleased

### Added

- `bmo-app.toml` takes `[[prompt]]`, the pieces of prompt text written into the holder set
  (`docs/manifest.md`).
- `bmo-app-testing` holds a port nobody answers (`HeldPort`, `docs/testing.md`).
- `bmo-app.toml` takes `[[check_rule]]`, written into the testbed reading as the `rules` sweep
  (`docs/manifest.md`).
- `bmo-app-store` (`docs/store.md`), `bmo-app-call` (`docs/call.md`), `bmo-app-record`
  (`docs/record.md`) and `bmo-app-keepalive` (`docs/keepalive.md`). `bmo-app-transport` tells which
  addresses are the internet's, `bmo-app-openapi` writes query parameters with null dropped, and
  `bmo-app-testing` runs a test alone, checks a deployment's platform-mode step and, behind `postgres`,
  makes scratch databases.
- `bmo-app-attach`, the client of what attaches (`docs/attach.md`): attachments, owner records and
  following them. `bmo-app.toml` takes `[attach]`, the skeleton states it as it serves, and the
  removal script withdraws it.
- `bmo-app-settings` (`docs/settings.md`), `bmo-app-events` (`docs/events.md`) and `bmo-app-openapi`
  (`docs/openapi.md`). `bmo-app-service` reads a call's credential, and `bmo-app-attach` states a
  listener's address and reads attachment words.
- `bmo-app-tool` (`docs/tool.md`), `bmo-app-mcp` (`docs/mcp.md`), `bmo-app-client` (`docs/client.md`),
  `bmo-app-picture` (`docs/picture.md`) and `bmo-app-testing` (`docs/testing.md`).

### Removed

- From `bmo-app-service`: `serve` and `serve_until` (`serve_as` and `serve_as_until` serve),
  `health_check_as`, `CodeProblem` and `code_problem`, `Problem` and `problem`, `RESUME_GRACE`,
  `flag`, `units_of`, and the re-exports `Bound`, `Serving` and `serving` of the transport.
- From `bmo-app-transport`: `Serving::socket_paths` and `Standing::path`.
- From `bmo-app-manifest`: `Manifest::holds`, `RunningWork::word`, `default_bundle`, and
  `home_paths`, in whose place stand `deploy_home` and `data_home`.
- From `bmo-app.toml`'s `[[memory]]` row: `recall_condition`; `situations` and `always` say it.
- From `bmo-app`: the public modules `register` and `verbs`; the library answers through `run`.

### Changes

- A scratch template whose preparation fails in `bmo-app-testing` is dropped and made anew by the next
  test, a set number of times, and every failure from it says the first reason.
- No value stands in for one that is missing: the `app` command refuses a register no variable
  names (`BMO_TESTBED_CHECKOUTS`, `BMO_DATA_DIR`, `HOME`) instead of reading a relative path,
  and leaves a manifest whose `~/` checkout no `HOME` resolves unread; the generator's readings
  of a web app's `public_url` and a build-time bundle's `release_out` take the value the
  manifest's check guarantees and no empty text, and `shutdown_signal` fails where the stop
  signal cannot be listened for instead of waiting on the interrupt alone.
- Applications of the set read this base through the index: their manifests name the skeleton
  at the index's `base/app-sdk`, the folder the set's presets file clones, the scaffold writes
  that path for a target standing in an index group folder, `bmo app new` defaults its checkout
  to that index's `apps/` folder, and this crate reads `bmo-chain` from the index's `base/chat`
  beside it.

### Features

- The transport crate `bmo-app-transport`: the road under a call between units. A unit answers
  the machine's Unix socket standing beside its TCP port as well as the port, the client takes
  that socket for a call within the machine and the address for one from elsewhere, and the
  unit's documented API is the same down either road (`docs/transport.md`). A build target
  whose platform has no Unix sockets has no socket road: it answers its address, and every call
  of every client, over TCP alone.
- The manifest crate `bmo-app-manifest`, the one model the generator, the skeleton and the
  command read: a typed holder line and skills, the running-work branch, and the artifact.
- `bmo-app-service`'s runtime devices: the delegation chain's reach with its default refusal,
  `Refused`, the five-verb frame with `Patch` and `ListPatch`, `Changed` naming its
  `runningWork`, and `serve_as`, which stops by the manifest's branch.
- The generator writes the holder set `deploy/brain-holder.toml`, the unit's stop by the
  running-work branch, and the artifact's readings.

## 0.1.0

### Features

- The application manifest `bmo-app.toml` and its generator `bmo-app-declare`, writing an
  application's `testbed.toml`, `install.toml`, systemd units, removal script, web check
  script and Nuxt defaults from the one declaration.
- The service skeleton crate `bmo-app-service`: the JSON answer envelope, the serving loop
  with its graceful stop, and the health verb's checks.
- The console family of the manifest: a `[console]` half, a `[tool]`, the install's `[[token]]`,
  `[[settings]]` and `[[line]]`, the testbed's sweeps and shared versions, the install port name,
  the data folder and the checkout path, with the family's generated build and deploy steps, its
  settings-conditioned unit and its guarded removal.
- `bmo-app-service`'s `serve_until`, the serving loop ended by a stop the application hands in,
  and `code_problem`, the coded failure envelope the console family's consumers read.
- The scaffold `bin/new-app.sh`, which stands a new application checkout up from nothing.
- The `bmo app` unit command `bmo-app`: `new`, `declare`, `list` and `check`, fronting the
  scaffold and the generator from one place (`docs/app-command.md`).
- Documents for the manifest, the install path, the removal path, the service skeleton and
  the web defaults.
