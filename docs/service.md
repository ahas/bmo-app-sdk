# The service skeleton: `bmo-app-service`

- **A library every BMO service's binary stands on,** system services and applications alike,
  for the parts of a service that are the same in all of them: the JSON envelope every API
  answer travels in, the refusal and the notice, the delegation chain's reach, the five-verb
  frame and its patch, the branch running work takes, the serving loop that stops by it, the
  health verb's checks and the reading of a call's credential. The service writes what its routes answer and whose its rows are;
  the shape of an answer, a refusal, a change, a stop and a readiness read is here.
- **Each device is a default the service keeps unless its own policy says otherwise,** and it
  supplies the extension point that policy fills; the skeleton names no service.

## The envelope

- `answer` takes a result and returns its response: a success is the value's own JSON with a
  200; a failure is a 500 with a body holding one `error` string.
- `not_found` is the JSON 404 every router's fallback returns, in that same body shape.
- A failure that is not a server fault is a refusal with its own status (「Refusals and notices」).

## Refusals and notices

- **A refusal says who may and what to do next.** `refusal` answers a `Refusal` with the status the handler
  names: `code` and `error`, `whoMay`, who may do what was refused, and `next`,
  the step the caller takes instead, each left out where the application has none to say. What the caller may
  not do is refused this way, never left out of the API or answered as not found.
- **`Refused` is a refusal with its status,** what a handler returns and what every device here refuses with:
  `forbidden` is `403` `forbidden`, `bad_request` is `400` `bad-request`, and `nobody` is `403` `nobody-may`
  with `whoMay` `nobody`, for what no caller may do, such as changing a record the system keeps. A service whose
  error type carries more codes turns a `Refused` into its own and answers it in this same body.
- **A notice carries the fact and the step it calls for.** A `Notice` is the fact of what changed, `next`, the
  step its reader takes now, and `why` where the fact alone does not say; its `text` is the three as one text,
  the next step on a line opening `Next:`. The application hands that text to whatever carries the notice.

## The credential

- **A call's bearer** is the text after `Bearer ` in `Authorization`, trimmed; a header's text is taken
  trimmed, and a blank one is none.
- **`credential` names what a call came in under,** tried in this order: the service token, the console's
  credential, else a unit's own key, which the account service answers for. A token the service holds
  empty matches nothing. A call with no bearer, or an empty one, has no credential, and the service
  answers it 401 in its own words.

## The delegation chain

- **An application asks the delegation chain through `Chain`,** the base library `bmo-chain` the skeleton hands
  on (bmo-chat's `docs/chain.md`): its kinds declared under its own name, a kind resolved for a person or a unit,
  a link read or written in a caller's name. The application says which resources are an organisation's or a
  person's and which kinds guard them; the chain says who may.
- **What the chain does not allow is refused.** `allows` answers true only where the chain resolves the flag true
  for the subject: an undeclared kind, a subject the chain does not hold, a service not named or not answering,
  and a flag left unsaid with no default each answer false, the superadministrator's call among them.
- **The chain's own data stays the account service's:** the organisation's tree, each person's units and every
  link's delegation. The skeleton reads it as each call is judged and keeps nothing past the call.

### The reach over a service's rows

- **A call acts for a unit or for one person,** `Acting`; which one, the service reads off the account service's
  answer to the key the call carries (`Acting::of_caller`, which asks `POST /callers/check` for the relation the
  service names on the object it names, naming the person the call acts for where it does), never off a token
  every unit shares. A unit the account service holds the rows for reaches every row; a person's call reaches what
  the rules below give it and nothing else, so a person the chain says nothing of, the superadministrator
  included, reaches only their own. A key the account service does not hold the call for acts for no one.
- **Whose a row is stands in its two owner columns,** `Owner`: where the account column is set the row is that
  person's own, whatever the unit column says; else, where the unit column is set, it is that unit's; else it is
  the platform's. A row may also name the people it is designated to, as a shared machine names those who use
  it: a designation reaches a read and a use, never a change.
- **A unit's rows are its heads',** and the heads of every unit above it: `Reach` asks the chain for the unit's
  link of the kind the service guards its units' rows with, and the person reaches the unit where the chain answers
  that link to them as one who writes it now, its entry's `writable` true: a lock a unit above set on the link
  withholds it, so a head's reach is delegated down the tree and taken back by a lock. An answer of the entry
  alone, without `writable`, is no head check. Each unit is asked once per reach. This is the one head check of
  every service on the skeleton; a service asks it for a person and a unit by their account and unit ids, whole
  numbers, converting at its own edge an id it carries as text. An account service that does not
  answer allows nothing, `503` `access-unchecked`; one that is not named allows no person anything.
- **A list is narrowed by its owner parameters,** `Narrowing`: `ownerAccount`, one's own account and no other
  person's; `unit`, one unit the caller heads or stands above; `unitSubtree=true` beside it, that unit and every
  unit below it as the account service answers its subtree. The two axes never stand together, and with neither
  the list holds every row the caller reaches. `keep` takes a list's rows down to those the caller reads.
- **A refusal of a row says whose it is to change:** the person whose own it is, the heads of its unit and of the
  units above it, or the platform, and the next step, to ask one of them or act on a row of one's own.

## The verb frame

- **Every noun answers five verbs under one path:** `list` and `add` at `/<nouns>`, and `show`, `set` and `remove`
  at `/<nouns>/{key}`, by `GET`, `POST`, `GET`, `PATCH` and `DELETE`. A service declares a noun, its singular and
  plural, its key, its fields and what each verb does, and `routes` stands the five routes.
- **A row is named by its key in the path,** never by its display name, so a renamed row keeps every reference.
- **A verb the noun does not allow is refused, never missing:** a verb the service leaves to the frame answers
  `nobody-may`, saying nobody may do it and what to read instead. A noun whose rows are records closes or keeps a
  row on `remove` and keeps its history.
- **A change is a patch.** Each field of a change is a `Patch`: left out, it keeps what stands; `null`, it clears
  it; a value, it sets it; clearing a field that always holds a value is refused naming it. A list field is a
  `ListPatch`, the members to `add` and to `remove`, never the list whole, so a change never drops a member it
  did not name. A body or a query out of the noun's shape is a `400` refusal in the same body.
- **A change says its branch:** `set` answers the row as it stands with `runningWork` beside it (「Running work」).

## What attaches

- Where `BMO_ATTACH_MANIFEST` names a manifest with an `[attach]` table, `serve_as` and
  `serve_as_until` state the attachment beside serving (`docs/attach.md`): the listener's address, a
  listener on every address stated as the loopback's, the account service of `env/web.env` and the
  namespace's key, both of `BMO_DATA_DIR` or the machine's data root. The call is made again while the
  account service does not answer and ends with the service; a refusal, a missing key or a manifest
  that does not read is said once in the journal, and the service serves all the same. A machine that
  names no account service states nothing.

## Running work

- **Every change that meets running work takes one of three branches,** `RunningWork`: run to the end, the
  default, what runs finishing as it started and the change holding from the next run; graceful resume, only
  where the work cannot go on, ending at a checkpoint the next run takes up; stop, only on an explicit order to
  stop or where going on is unsafe. The words are `run-to-end`, `graceful-resume` and `stop`.
- **A change's answer names its branch:** `Changed` is the row with `runningWork` beside it, and a noun of the
  verb frame says its branch once, run to the end where it names none.
- **The service's own replacement keeps its manifest's branch** (`docs/manifest.md`, 「Running work」):
  `serve_as` serves until the stop signal, then waits for every answer under way where the work runs to its end,
  for at most 25 seconds before it ends where the work resumes, and not at all where it stops. The service reads
  its manifest's branch through the `manifest!` macro, which reads the `bmo-app.toml` at its crate's root.

## The serving loop

- `serve_as` answers on a bound listener with a router until the stop signal, then ends what it holds by the
  branch it is handed (「Running work」).
- **The loop answers the machine's socket beside the address it was given, as well as that
  address** (docs/transport.md): the same router on both roads, the socket bound where a socket
  folder is reachable to the process and taken away when the loop ends. Where no socket stands, the
  machine is pinned to TCP, or the target's platform has no Unix sockets, the loop answers the
  address it was given and nothing else, and a socket it cannot bind is said once and never keeps
  the service from standing.
- `serve_as_until` is the same loop ended by a stop the caller hands in, for an application that
  closes its own event streams the moment the stop begins and before the last answers leave;
  `serve_as` hands in `shutdown_signal` itself.
- `shutdown_signal` ends on an interrupt, and on the stop signal the service manager sends where
  the platform has signals, so a deployment's restart is a stop, not a kill. Where that stop signal
  cannot be listened for, the service fails as it starts serving and says so.

## The health checks

- `health_check` answers ok once the given address answers it 2xx.
- `site_check` also asks the root page of that address's site, so a service that answers
  health but cannot hand a page on through its page server fails, which is what the
  deployment waits to learn. The generated units and the install's health read use the
  application's own health verb, and an application with a web half reads it off
  `site_check`.
- A request of a check that stands without answer for five seconds is a failed check, not a
  wait: the deployment asks again.

## The binary's shape

These are the conventions the units generated from a manifest hand to the binary; an
application follows them or names its own in its manifest's `service_env`.

- The binary is named for the application and answers two verbs at least: `serve`, and
  `health` with a `--url` flag defaulting to the loopback health address and reading the
  `<PREFIX>_HEALTH_URL` environment.
- Its settings are flags that each read an environment variable under the manifest's capitals
  `env_prefix`: listen `<PREFIX>_LISTEN`, data `<PREFIX>_DATA_DIR`; a web
  application's `serve` takes `<PREFIX>_SITE_DIR`, `<PREFIX>_PAGES_URL` and
  `<PREFIX>_PUBLIC_URL` too, which is what the generated units set.
- The health address of an application with a web half is `http://127.0.0.1:<service>/api/health`;
  the API nest is `/api` and the health route `/api/health`.
- The page server answers on the loopback only; the public port is the service's alone.

## The shape of a console application's unit

- **The unit sets no setting of its own:** a console application reads its settings from
  files (the release's `settings.toml` and the deployed settings the data root links beside
  it), so its generated unit carries only the extra lines its manifest names, and
  `BMO_ATTACH_MANIFEST` where it attaches.
- **It does not start without its deployed settings:** the unit is conditioned on the file
  the manifest's first `[[settings]]` names under the data root.
- **Its stop keeps the manifest's branch,** as every family's unit does: where running work
  runs to its end, the unit waits on the service's own end however long its open event streams
  and in-hand requests take, and never escalates the stop to a kill; where it resumes, the stop
  is bounded at 30 seconds; where it stops, at 5.
- **Its health verb is its own,** reading the settings for the address and the credential,
  and answering ready only on what the service itself checks; the deployment's health line
  runs that verb.

## Versions

- The crate's version is a placeholder that never moves; consumers read the committed
  checkout where the path they name leads, as every path dependency into this base works.
