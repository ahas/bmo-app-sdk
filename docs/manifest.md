# The application manifest: `bmo-app.toml`

- **One file at the application's root,** read through `bmo-app-manifest` by the generator, the
  skeleton at run time and the application command alike. It is where everything
  that differs between applications stands, once. Its generated readings go into the
  repository and are committed, because the testbed and the install verb read those files as
  the commit holds them; the manifest is the source an edit answers to.
- **It is TOML,** read against the schema below; a key the schema does not name is refused,
  naming it. Paths beginning `~/` read under the home directory, as everywhere on the
  platform; `/srv/` roots stand outside the home where a web server must read the tree.

## The families

An application belongs to one of three families, and the family is what it declares itself to
have:

- **A web half (`[web]`)**: a Nuxt app of its own, rendered by a page server unit and reached
  at a public URL. Its readings carry the site build and placement, the pages unit, the web
  check script and the Nuxt defaults.
- **A console half (`[console]`)**: a bundle the service itself serves into the platform's
  console. Its readings carry the bundle's project line and build, the console reach probe and
  the optional app publication, the settings-file unit and the install's tokens, settings and
  lines.
- **Neither**: the service alone.

At most one of `[web]` and `[console]` stands in a manifest; a manifest carrying both is
refused.

## The fields

| Key | Type | Meaning |
|---|---|---|
| `app` | integer | The major of this schema: `1` |
| `name` | string | The application's name, in the small alphabet: it becomes the unit names, the deploy binary, the agency repository row and the install port prefix |
| `description` | string | One English sentence, carried into unit descriptions and crate metadata |
| `env_prefix` | string | The capitals prefix its environment variables carry (`docs/service.md`) |
| `deploy_root` | path | Where its deploy tree's link and releases stand |
| `data_root` | path | Where its runtime data stands; for a console application this is the machine's shared data root, and its own data stands in `data_folder` under it |
| `service_port` | integer | The port the service answers on |
| `listen_host` | string | What the service binds, `127.0.0.1` where none is named |
| `public_url` | string | The address people reach the application at; required where a web app stands |
| `[web]` | table | The web half: `pages_port`, the loopback port its page server answers on, and `dev_port`, the port a person's dev server takes |
| `[console]` | table | The console half, its fields below |
| `service_env` | table | Extra `Environment` lines for the service unit, key to value; `~/` reads as the home |
| `pages_env` | table | Extra `Environment` lines for the page server unit, likewise |
| `[[input]]` | table | A value only a person has, written into the install declaration whole: `name`, `file`, `what`, `secret`, `optional`, `default` |
| `[[token]]` | table | A value the install generates: `name`, `file` under the data root, and where random bytes stand in for a person's answer, `bytes` and `encoding` |
| `[[settings]]` | table | A settings file the install writes: `file` under the data root and `text` whole, with `{{port.*}}`, `{{token.*}}`, `{{value.*}}` and `{{input.*}}` placeholders the install fills |
| `[[line]]` | table | One line the install keeps in a file under the data root: `file`, `key`, `value` |
| `[tool]` | table | The application's hosted tool, its fields below: its name takes it out of the tool host on removal, and where a console half stands, it is placed and registered at every release |
| `base_libraries` | array | The base libraries the crate takes by a path leading outside this repository, beyond the skeleton this repository stands on; carried into the testbed's `base_libraries` check |
| `shared_versions` | string | The repository whose root holds the shared versions the manifests and the lock hold to; its name brings the `shared-versions` sweep and the `[check.shared_versions]` table into the testbed reading |
| `korean_ledger` | path | The ledger of the Korean left in code files; its name brings the `korean` sweep and the `korean_ledger` line |
| `personal_data` | boolean | Whether the testbed reading carries the `personal-data` sweep with no address allowed; absent is false |
| `personal_data_allowed` | array | The addresses the personal-data rule allows; its rows bring the `personal-data` sweep and the `personal_data_allowed` line |
| `[[check_rule]]` | table | A line rule of the application's own: `id`, `files`, `line`, `why` and, where paths are left out, `except`, as the testbed's `[[check.rule]]` reads them; its rows bring the `rules` sweep and one `[[check.rule]]` table each into the testbed reading |
| `test_setup` | array | Lines the suite runs on a fresh tree before any unit, carried whole into the testbed's `[test] setup` |
| `port_name` | string | The name the install declaration registers the service port under, where it is not `<name>.server` |
| `namespace` | string | The namespace the application's objects stand in at the account service, in the small alphabet; it names the key the `identity` step makes, `name` where none |
| `data_folder` | string | The folder under the data root holding this application's own data, where the data root is the machine's shared one: removal takes that folder and never the root |
| `holder` | string | The key the service's brain holder set is held by, its `held_by`, in the small alphabet; it holds the one `[[memory]]` row and the `[[prompt]]` pieces, and the generator writes the set into `deploy/brain-holder.toml`, declared with the brain's `holder declare` once the service is up at every deployment and withdrawn with `holder withdraw` on removal |
| `extension` | string | The store manifest that stands the service as a built-in extension, `bmo-extension.toml`, the one name it holds beside this manifest (「The store manifest」 below) |
| `checkout` | path | Where the repository's checkout stands on the machine; removal takes that line out of the machine's checkout register |
| `[[skill]]` | table | A skill of the service's, `name` and `dir` (「The holder line and the skills」 below) |
| `[[memory]]` | table | The service's holder line, `key`, `type`, `text`, `situations`, `matters`, `always` and `importance` (「The holder line and the skills」 below) |
| `[[prompt]]` | table | A piece of the service's prompt text, `key`, `line`, `part`, `file` and, where given, `order`, `when` and `roles` (「Pieces of prompt text」 below) |
| `[artifact]` | table | The release a person's machine runs, packed whole on the building machine (bmo-testbed's `docs/artifacts.md`): `keep`, the release's folders and files kept beside the binaries, and `runtimes`, the runtimes it carries (「An artifact」 below) |
| `settle` | string | The words of the application's own binary that bring the deployed settings an earlier install wrote to what the release reads, such as keys a later release reads that the install's settings text gained since; run from the release as a before-flip deploy step at every deployment, its failure stopping the flip. None where none is named |
| `[attach]` | table | What the service tells the account service it offers (`docs/attach.md`): `name`, a table by language with `en`; `icon`; and `[[attach.links]]`, each a `kind`, its `name` by language, its `icon` and `tab` |
| `running_work` | string | What running work does when the service is replaced: `run-to-end`, `graceful-resume` or `stop`; `run-to-end` where none is named (「Running work」 below) |

### `[console]`

| Key | Type | Meaning |
|---|---|---|
| `project` | string | The folder holding the bundle's sources, its manifest and its lock, outside any package workspace |
| `install` | string | The command that lays the bundle's locked packages |
| `bundle` | string | The command that builds the bundle; `bun run bundle` where none is named |
| `built` | string | `deploy` builds the bundle inside the release before the flip; `build` builds it during the build and writes it into the release being built. `deploy` where none is named |
| `release_out` | string | For `built = "build"`: the environment variable naming where in the release the bundle goes |
| `check_script` | string | The project's check script, where the testbed's declaration names it |
| `typecheck` | boolean | The bundle is typechecked as a static step too |
| `reach` | boolean | The service answers `console-reach` and the deployment probes the console face once the service is up |
| `publish` | boolean | The screen is an app on the delegation chain: the deployment publishes the release's `deploy/app.toml` once the service answers ready |

### `[tool]`

| Key | Type | Meaning |
|---|---|---|
| `name` | string | The tool's registered name, what the tool host and the removal find it by |
| `dir` | string | The folder holding its `tool.toml`, manual and schemas, e.g. `tools/calendar`; where a console half stands, its contents are placed and registered at every release |
| `binary` | string | The executable placed for it; the service's own binary where none is named |
| `service` | string | The label it registers under; the tool name where none is named |
| `capability` | string | The capability its entries ask; `room.tools` where none is named |
| `env` | boolean | The deployment runs the service's `tool-env` verb before the flip, so the tool and the other units read the service's address and token |

## The generated files

Running `bmo-app-declare bmo-app.toml` in the application's checkout writes, beside the
manifest; every file says at its head what manifest it was generated from.

| File | What it holds |
|---|---|
| `testbed.toml` | The testbed's declaration for the application: its languages and projects, the static checks, the build's binaries and steps, the deploy roots, unit glob, health verb, console probe, and the family's deploy and build steps |
| `install.toml` | The install declaration: the programs it needs, its ports, the manifest's inputs, tokens, settings and lines, its skills, its restart line |
| `deploy/brain-holder.toml` | The holder set, where a `holder` stands: its key, its one row and its prompt pieces, as the brain's `holder declare` reads it |
| `deploy/<name>.service` | The service's user unit, marked as the one the deployment stops, restarts and waits on |
| `deploy/<name>-pages.service` | The page server's unit, marked to be restarted just before it, where a web app stands |
| `scripts/remove.sh` | The application's removal, the way `docs/removal.md` states it |
| `web/scripts/check.sh` | The web app's check, where a web app stands |
| `web/app-defaults.mjs` | The Nuxt defaults read by the app's own config, where a web app stands (`docs/web.md`) |

What each family adds to those readings stands in the documents that own the reads:
`docs/service.md` for the unit and the binary's shape, `docs/install.md` for the install
declaration, `docs/web.md` for the web scaffold, and here for the testbed's steps:

- **Every family** carries the `cargo-profile` sweep, since each builds a Cargo workspace.
- A **web half** carries the site build and its placement into the release, and its project
  stands at `web/`.
- A **console half** carries the `layout` and `dependencies` sweeps, `cargo` and `bun` as its
  languages, the bundle's folder as its one project, the bundle's build (`built = "deploy"` as a before-flip deploy step, `build` as
  a build-time pair that names the release's place through `release_out`), the optional
  typecheck step, the reach probe, the publication of the release's app declaration, and the
  tool's env, placement and registration steps.
- The **service alone** tests as Cargo only, with no project line and no steps but the settle step
  below where it names one, and the identity step every family carries.
- Any family naming `settle` carries it as the first before-flip deploy step, `settle-settings`,
  which runs the application's binary with those words from the release: the install writes a
  settings file only where none stands, so this step is how a deployment brings an existing
  install's settings to what the release reads.
- Every family carries the before-flip deploy step `identity`, which makes the key the service calls the account
  service under, `env/identity/<namespace>.token` of the data root, by a script of its own that makes the same key as the testbed's `identity` verb (so a deployment never waits on the
  testbed's release having the verb); a key that stands is left as it is, so the step is the same at every deployment.

`bmo-app-declare --check bmo-app.toml` writes nothing and exits nonzero naming every reading
the manifest no longer stands for; a job that edits a manifest regenerates and commits in the
same change, and the change check catches one left behind.

## What it offers

- **A service that states `[attach]` plugs in with no code of its own:** its service unit names the
  release's manifest in `BMO_ATTACH_MANIFEST`, the skeleton's serving loop states the attachment at
  the address it serves as it starts (`docs/service.md`, 「What attaches」), and the removal script
  withdraws it. A link's `kind` is in the small alphabet and named once, each `name` holds `en` and
  no empty word, and no icon is empty. An artifact release keeps `bmo-app.toml`. The table takes every
  part of an attachment (`docs/attach.md`).

## What it asks of the account service

- **`bmo-app-declare relations <namespace>`** declares the repository's `relations.toml` (another file
  by `--file`) under the key of `<namespace>`, asking again while the account service does not answer;
  a machine that names no account service declares nothing. A deployment step runs it by the path the
  SDK's deployment lays it at, `~/.local/share/bmo-app/deploy/bin/bmo-app-declare`.
- **`bmo-app-declare slot <slot> --namespace <namespace>`** prints the address of the first service by
  name that fills the slot, and ends with 3, printing nothing, where none does.

## An artifact

- **An application that ships an artifact is built whole on the building machine,** since the
  machine that runs it builds nothing: the testbed reading carries the `[artifact]` table as the
  manifest names it; every program the install declaration needs is marked as needed to build
  alone; a console bundle built at deployment is built and copied into the release by a build
  step instead; and where the artifact carries Bun, the page server runs the Bun the release
  carries, the account's own where it carries none.

## The holder line and the skills

- **A service tells every agent when to reach for it in one line,** its holder line: the one
  `[[memory]]` row its `holder` holds in every agent's brain. Its `key` is the holder's own,
  `<holder>.<word>`; its `type` is `tip`, a guide to follow, or `check`, a thing to verify each
  time; its `text` is what to do, one English sentence; `importance` stands where the
  brain's default does not fit. When it is needed is said by the brain's nodes:
  `situations`, broad frames, and `matters`, what it is about, each a list of English words,
  and `always = true` for a row that must stand before every turn. A manifest naming a holder
  names exactly one row, and a row with no holder, a key of another holder's, none of the
  three, or an empty word or sentence is refused.
- **How its tools are used is the service's skills',** never its holder line. A `[[skill]]`
  names a skill by `name`, in the small alphabet, and `dir`, a `skills/<name>` folder of the
  repository holding the skill's `SKILL.md`. The release carries the folder into the
  deploy tree, where the agency's tool brief reads it and hands it to a session with the first
  call of any of the service's tools. A skill whose file does not stand in the checkout is
  refused when the readings are checked or written.
- **The line is declared at deployment and withdrawn at removal:** the generator writes the set
  into `deploy/brain-holder.toml`, the deployment's holder step declares it once the service is
  up, and the removal script withdraws it before the service goes (`docs/removal.md`). The
  install declaration carries the skills, so the install knows what the service brings.

## Pieces of prompt text

- **What agents are told in their prompts about a service is the service's own,** standing only
  where the service does: one `[[prompt]]` table a piece, held by the manifest's `holder` and
  declared and withdrawn with its line. The generator writes each table into the holder set as
  the manifest states it; where a piece stands and what bounds it are the brain's
  (bmo-brain's `docs/boundary-api.md`, 「Pieces of prompt text」).
- A piece's `key` is the holder's own, `<holder>.<word>`, named once. `line` is `chat` or
  `worker`; `part`, in the small alphabet, is the place in that line's prompt; `order` places it
  among the pieces of one place; `when` (`talk-apart`, `talk-working`, `talk-beside`) and `roles`
  hold it to those moments and roles, every one where none is named.
- `file` holds the piece's words. It is read from the folder of the holder set, `deploy/`, so
  `guidance/x.md` is the repository's `deploy/guidance/x.md`; a path leading out of that folder
  is refused, and so is a file that is blank or does not stand, when the readings are checked or
  written.

## The store manifest

- **A service that stands in the store as a built-in extension says so with one file:** it names
  `extension = "bmo-extension.toml"`, and that manifest stands beside `bmo-app.toml` at the
  repository's root, written to the tool host's `docs/catalogue.md` (「Built-in extensions」):
  the extension's name, its publisher, its words, the icon it is shown by and what it
  contributes. The generator writes none of it; the file is the application's own, the way
  `deploy/app.toml` is. A manifest naming an extension whose file does not stand beside it is
  refused when the readings are checked or written.
- **It is declared at deployment and withdrawn at removal,** the holder line's road: the
  deployment's extension step runs the tool host's `extension declare` on the file once the
  service answers ready, and the removal script runs `extension withdraw` on it before the
  service goes. Both pass on a machine with no tool host, so a service deploys where the store
  does not stand. The deployment's step passes the same way where the live tool host carries no
  `extension` noun — a host older than this contract — leaving the built-in undeclared with a
  line saying so rather than failing the deploy: a service brought up before a tool host that
  carries the noun is never rolled back for the store's sake, and the store lists it once a host
  that carries the noun stands and the service deploys again. Where no extension is named, neither
  step is generated.
- **What the manifest gives is the extension's identity:** its `name` is the app key the store's
  switch, the console's screen gate and the tool host's withholding all ask on the delegation
  chain, so switching the built-in off and switching the service's screen off are one setting.
  The deployment names the declaring service with its own `name`.

## Running work

- **A service declares what its running work does when it is replaced,** one of three branches,
  and the generated unit and the skeleton's serving loop both keep it:
  - `run-to-end`, the default: what runs finishes as it started; the stop waits for the service
    to end on its own however long that takes, and is never escalated to a kill.
  - `graceful-resume`: for work that cannot run on past a replacement; the service ends what it
    holds at a checkpoint its next start takes up, within a bound the unit's stop gives it.
  - `stop`: for work that is unsafe to carry on; the service ends at once.
- **A change verb says its branch too:** the skeleton's change answer carries `runningWork` with
  the same words (`docs/service.md`, 「Running work」).
