# What this base carries

- **Every service stands on it.** A system service and an application alike attach to a BMO host
  through this base, so what the platform decides every service does is a default here, and a
  service built on it does it from its first line. A new service is built on this base and keeps
  its defaults; a service that stands apart moves onto it one device at a time.
- **One application, one manifest.** Every BMO application declares itself once, in a
  `bmo-app.toml` at its root, and the rest of its declarations are generated readings of it
  (`docs/manifest.md`). The manifest holds only what differs per application: its name, its
  ports, its roots, its prefix, its web half, its person's values, its holder line and skills,
  and the branch its running work takes when it is replaced.
- **The mechanism stands here; the policy stands in the application.** This repository holds
  the generator, the service skeleton, the web defaults, and the install and removal paths.
  An application holds its domain: its routes and stores, its schema, its words and images,
  its design decisions, and its machine facts (the proxy, DNS and firewall rows of its own
  deploy document).
- **The formats are the platform's.** The generator writes the testbed's declaration format
  and the install declaration format as the testbed's own documents state them; it invents no
  parallel schema. The manifest's own file is this repository's reading, like any project's
  syntax.
- **A base never knows its consumers.** Nothing here names an application; the generator runs
  inside an application's checkout on that checkout's manifest, the skeleton serves whatever
  router is handed to it, and the application command finds applications in the machine's
  checkout register as it runs and names none of them.
- **Reuse travels as generated files, not as runtime reads across checkouts.** A release's
  build tree and a placed bench may hold no sibling checkout at the moment a web build runs,
  so every file the generator hands out stands complete inside the application: the
  declarations, the unit files, the check script, the defaults module. The only live path
  dependency is the Rust crate, which the testbed lays by name from the machine's checkout
  register.

- **A service plugs in by saying what it is.** What it offers others is stated to the account
  service at start and followed by revision (`docs/attach.md`), so nothing central names it.

## The pieces

```mermaid
flowchart TD
  M[bmo-app.toml, the application's one manifest] --> F[bmo-app-manifest, the manifest's model]
  F --> D[bmo-app-declare, the generator]
  F --> S
  F --> A2[bmo-app-attach, the contract's client]
  A2 --> S
  F --> C
  D --> T[testbed.toml]
  D --> I[install.toml]
  D --> U[systemd units]
  D --> R[removal script]
  D --> W[web defaults and check script]
  D --> H[brain holder set]
  S[bmo-app-service, the Rust skeleton] --> A[the application's binary]
  X[bmo-app-transport, the road between units] --> S
  S2[bmo-app-store] --> A
  K[bmo-app-call] --> A
  J[bmo-app-record] --> A
  KA[bmo-app-keepalive] --> A
  X --> P[the application's published client]
  G[bmo-app-settings] --> A
  E[bmo-app-events] --> A
  O[bmo-app-openapi] --> A
  O --> M2[bmo-app-mcp]
  M2 --> A
  Q[bmo-app-client] --> P
  R[bmo-app-tool] --> A
  I2[bmo-app-picture] --> A
  G2[bmo-app-testing] -. tests .-> A
  C[bmo-app, the application command] --> D
  C --> N[bin/new-app.sh, the scaffold]
```

| Piece | What it is |
|---|---|
| `crates/manifest` | The library `bmo-app-manifest`: the manifest's model and its checks, read by the generator, the skeleton and the command alike, so none of them reads the manifest apart (`docs/manifest.md`) |
| `crates/declare` | The generator binary `bmo-app-declare`: reads a manifest, writes or checks its readings; its library holds the readings' read, check and write, and one renderer a reading (the testbed declaration, the install declaration, the systemd units, the brain holder set, the web scaffold's defaults and the removal script), each a module of its own |
| `crates/service` | The library `bmo-app-service`: the runtime devices every service takes, which are the answer envelope, the refusal and the notice, the delegation chain's reach with its default refusal, the five-verb frame with its patch, the branch running work takes and the serving loop that stops by it, and the health verb's checks (`docs/service.md`) |
| `crates/attach` | The library `bmo-app-attach`: the client of what attaches, which states and withdraws an attachment, reads the list, writes and reads owner records and follows them (`docs/attach.md`); a service takes it alone, as it takes the transport |
| `crates/settings` | The library `bmo-app-settings`: the layered read of a service's settings, its tool's env file, the env-file reader, and the tidying of what an earlier release wrote (`docs/settings.md`) |
| `crates/events` | The library `bmo-app-events`: the window of the events a service publishes, the live tail after a number and the server-sent event (`docs/events.md`) |
| `crates/openapi` | The library `bmo-app-openapi`: the generator of schemas, a schema made to stand on its own, and the parts of an API document's routes (`docs/openapi.md`) |
| `crates/tool` | The library `bmo-app-tool`: the plumbing of a service's tool program, in its route form and its entry form (`docs/tool.md`) |
| `crates/call` | The library `bmo-app-call`: one call of the tool host's protocol, what a placed program is handed, answers and asks on its sockets (`docs/call.md`) |
| `crates/record` | The library `bmo-app-record`: a harness's record read, JSON with its order kept and the pure readings of a tool's answer and a rollout (`docs/record.md`) |
| `crates/keepalive` | The library `bmo-app-keepalive`: the keepalive schedule's rule, when a kept prefix is due a ping and in what order (`docs/keepalive.md`) |
| `crates/mcp` | The library `bmo-app-mcp`: the harness plugin's MCP server over a service's tool list, and a thin tool's failure (`docs/mcp.md`) |
| `crates/client` | The library `bmo-app-client`: the error shape, the call's failures and the sending under a published client (`docs/client.md`) |
| `crates/picture` | The library `bmo-app-picture`: a picture's type, its decoding and its redrawing (`docs/picture.md`) |
| `crates/store` | The library `bmo-app-store`: statements and pools on a service's database, the retry of a plan the schema outlived and the adoption of an earlier record of migrations (`docs/store.md`) |
| `crates/testing` | The library `bmo-app-testing`, for tests alone: the road checks, the stand-in account service, scratch databases, a test run alone and the deployment-mode step check (`docs/testing.md`) |
| `crates/transport` | The library `bmo-app-transport`: the road under a call between units, the socket a unit answers beside its port and the client that takes it, the one opening of a path a caller names, and which addresses are the internet's (`docs/transport.md`). The skeleton serves through it, and a published client takes it alone, so a caller needs none of the skeleton to travel a socket |
| `crates/app` | The unit command `bmo-app`: the `bmo app` verbs that front the scaffold and the generator from one place (`docs/app-command.md`) |
| `templates/` | The text every application's removal script, web check and web defaults are made of |
| `bin/` | The scaffold that stands a new application up, and the generator build (`README.md`) |

## What stays each application's own

- Its Cargo and package manifests beyond the path to this base, its routes, stores and schema.
- Its console bundle under `client/` and the app declaration its deployment publishes, where
  its screen is the console's.
- Its Korean: every string a person reads, in its locale files.
- Its ports and roots as values: the manifest names them; the unit and install readings are
  written from the manifest, never from a central table.
- Its docs: its design, its API, its machine table.
- Its console screen, where it brings one: that contract belongs to the platform's UI base,
  not here.

## The defaults a service gets

The skeleton supplies each device with a safe default and the extension point a service's policy
fills; the service names only what is its own.

| Device | The default | What the service says |
|---|---|---|
| The delegation chain's reach | Refused: a row is reached by its own person and its unit's heads, nothing else, the superadministrator's call included | Whose each row is, by its two owner columns, the people a row is designated to, and the kind its units' rows are guarded by |
| The five-verb frame | Every verb answers; one the noun does not allow is refused as nobody's | The noun, its fields and what each verb does |
| A change | A patch: a field left out stays, a list moves by its additions and removals | Which fields a change takes |
| A refusal | Says who may and what to do next | The sentence, who may, the next step |
| A notice | Carries the fact, the next step and the reason | The three |
| Running work | Runs to its end when the service is replaced or a row changes | Another branch, in the manifest or on a noun, where its work cannot go on or must stop |
| The road a call travels (docs/transport.md) | A socket beside the port for a call within the machine, TCP for one from elsewhere, both answered by the same router | Nothing of its own: the machine's settings name the socket folder, its mode and the pin back to TCP |
| The opening of a path a caller names (docs/transport.md) | Opened beneath a folder of the ground handed to it, with nothing followed outward; anything outside refused in one sentence that tells nothing of the file | Whose ground the call reaches: the folders that are the caller's own, from the unit's record of the account it acts for, or the whole machine for the caller that keeps it |

## Boundaries

- Each crate stands on registry crates and on its siblings here; the skeleton and the attach
  client take the one base library `bmo-chain`, the delegation chain's client, and the attach
  client takes nothing of the skeleton.
- The generator writes text and imports nothing from the skeleton; the two share the manifest's
  model, the manifest crate.
- This repository installs no service and deploys none of its own: like every base library,
  it is cloned by its consumers and built inside their builds. What it deploys is the one
  command it lends the machine, linked beside the entry command (`docs/app-command.md`).
