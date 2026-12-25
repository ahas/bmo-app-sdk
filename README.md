# bmo-app-sdk

The shared base of every BMO application. An application declares itself once, in a
`bmo-app.toml`, and this repository generates its testbed declaration, its install
declaration, its systemd units, its removal script and its web scaffold from that one file,
while its binary stands on the service skeleton crate here for the answers, the serving loop
and the health checks. What an application is — its domain, its data, its words — stays its
own.

The documents state the whole: `docs/design.md` (what is shared and what stays per
application), `docs/manifest.md` (the manifest and its readings), `docs/app-command.md` (the
`bmo app` command), `docs/install.md` (installing), `docs/removal.md` (removing),
`docs/service.md` (the Rust skeleton), `docs/settings.md` (settings and env files), `docs/events.md` (the event window),
`docs/openapi.md` (the API document's parts), `docs/tool.md` (the tool program), `docs/mcp.md` (the MCP server),
`docs/client.md` (the published client's plumbing), `docs/picture.md` (pictures), `docs/store.md` (the database), `docs/call.md` (one tool call), `docs/record.md` (a harness's record), `docs/keepalive.md` (the keepalive rule), `docs/testing.md` (shared tests), `docs/transport.md` (the road between units, and the one
opening of a path a caller names) and `docs/web.md` (the Nuxt defaults).

## Folders

| Folder | What it holds |
|---|---|
| `crates` | The Rust crates: `manifest`, the manifest's model every other crate reads, `service`, the library every service binary stands on with the platform's defaults, `attach`, the client of what attaches, `settings`, the layered read and the files of a machine, `events`, the window of published events, `openapi`, the parts of an API document, `tool`, a service's tool program, `mcp`, the harness plugin's server, `client`, the plumbing under a published client, `picture`, pictures read and redrawn, `testing`, what services' tests share, `store`, the way to a service's database, `call`, one call of the tool host's protocol, `record`, a harness's record read, `keepalive`, the keepalive schedule's rule, `transport`, the road a call between units travels, `declare`, the generator that reads a manifest and writes its declarations, and `app`, the `bmo app` unit command |
| `templates` | The text the removal script, the web check and the web defaults are made of |
| `bin` | The scaffold that stands a new application up and the generator's build |
| `docs` | The base's own documents: design, manifest, install, removal, service, attach, settings, events, openapi, tool, mcp, client, picture, store, call, record, keepalive, testing, transport, web |

## This repository's own checks

Its suite is Cargo's, run through the testbed's queue: `bmo check` for a change,
`bmo-testbed cargo test` for the whole. It installs no service and deploys none of its own:
a base library is cloned by its consumers and built inside their builds. What it deploys is
the one command it lends the machine, `bmo-app`, linked beside `bmo` (`docs/app-command.md`).

## Starting a new application

On a machine whose checkout register names this repository, or with `BMO_APP_SDK` set to its
checkout:

```
bmo app new <name> --port <service-port> \
  [--pages-port <n> --dev-port <n> --public-url <url>] [--description <text>] \
  [<path>]
```

The command fronts this repository's scaffold. An application of the set stands in a group
folder of the set index and reads this base through the index's `base/app-sdk`, where the
presets file clones it; with no path and this checkout standing at an index's `base/app-sdk`,
the new checkout stands in that index's `apps/` folder, named for the application. Anywhere
else a path is needed and the scaffold names this checkout outright in the new manifest.
`docs/app-command.md` states its verbs.

It stands the checkout up with the manifest, the generated declarations, the units, the
removal script and a binary that serves and answers health, ready for the application's own
domain. Then, in order:

1. **Write the domain.** Routes and stores in `src/`, every answer through
   `bmo_app_service::answer`; the web app under `web/`, its config composed with
   `withAppDefaults` (`docs/web.md`). `docs/service.md` states the binary's shape the units
   expect.
2. **Check it.** `bmo check` inside the new checkout; its own suite follows the testbed's
   declaration that was generated for it.
3. **Give it a remote** under the organisation and push `main`.
4. **Say where it stands:** add its path to the machine's checkout register
   (the data root's `testbed/checkouts.toml`), and its row to the set index's `presets.toml`
   with the folder of the index it stands in. The checkout stands in that folder itself:
   its own manifests name the base libraries by paths through the index, which resolve only
   from a checkout standing there (`docs/install.md`).
5. **Register it with the agency:** `bmo repository add <name> --path <checkout>`, and set
   its label, preamble, rules and dev command on the console's repository tab.
6. **Ask for its install and its first release:** `bmo install --add <name> --dry-run` shows
   the plan whole; the install and the deployment are the supervisor's, on the owner's word.

To change any declaration later, change the manifest and run `bmo app declare` in the
application's checkout, or `bmo-app-declare bmo-app.toml` directly on it, and commit the
manifest with its readings. `bmo app list` shows every application the machine carries and
whether its readings stand in step; `bmo app check` adds the repository's own check.
