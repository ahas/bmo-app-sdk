# What attaches

A service plugs into a BMO host by telling the account service what it is, what others may link to,
what it needs of others and what it fills. Nothing on the account service names it beforehand. Its
screens and their panels are stated apart, in its console bundle's manifest, which a console reads at
the address a setting of the console's names or the service's attachment states. This is the contract's
one text; the client of it is the crate `bmo-app-attach`
(`crates/attach`), which a service takes with or without the skeleton, and a service on the skeleton
only writes `[attach]` in its manifest (`docs/manifest.md`).

## Who calls

Every call carries the server's bearer token and the unit's own key in `Caller-Key`
(`env/identity/<namespace>.token` of the data root). The key's namespace is the name the account service
files everything under; no body names it. A machine names its account service in `env/web.env` of the
data root, `WEB_ADDRESS` and `WEB_TOKEN`, so a service needs no setting of its own.

A service that is not trusted must not be given a key. A registered key reads every owner record, holds
whatever is opened to every service or to any that asks, and is told apart from no other by what it
states; a console sends its own key to the address a service attaches.

## The attachment

- `PUT /attachments` states the caller's attachment whole, replacing what it stated before:
  `address`, `name` (by language, `en` always), `icon` and `links`, each link a `kind`, its `name` by
  language, its `icon` and `tab`, false unless the kind asks for a tab of its own. It may also state the
  parts under 「What an attachment states besides」.
- `address` is where the service answers: an absolute `http` or `https` address with no user
  information, query or fragment. An `http` address stands only on this machine or a private network
  (`localhost` or a loopback, private, unique-local, link-local or shared-space address). A caller of it
  follows no redirect, since it sends its own key there.
- `DELETE /attachments` withdraws the caller's own. `DELETE /attachments/{namespace}` on the server's
  token withdraws another's, for the removal of a service; a call that names a key withdraws only its
  own namespace's.
- `GET /attachments` answers `attachments`, each the body above with `service`, the namespace.
- A service states its attachment each time it starts, asking again while the account service does not
  answer; a refusal is not asked again.

## What the client gives a service that states its own

- **The address of a listener** is `http://` and the address it listens on, the loopback's `127.0.0.1`
  where it listens on every address; `announce_listening` states an attachment there, asking again as
  above.
- **The words of an attachment** may stand in one TOML file a language, `name` and a `[words]` table of
  sentences by key; the pack reader puts them into the attachment's `name` and `words`, and refuses a
  file holding anything else.

## What an attachment states besides

Each part may be left out; a service with none of them attaches as before.

- `fills`: the slots the service fills, each `slot` (`<owner>/<name>`) and `settings`, what that slot's
  user is told besides.
- `section`: the console section that opens the service's screen: `id`, `default` (`read` or `none`, what
  a person holds until an administrator says otherwise), `writes` (whether a changing call asks to write
  the section) and `open` (the paths that do not ask it).
- `removal`: the path called as an account or a unit is deleted for good.
- `words`: the fixed sentences the service shows people, by key and then language, `en` always.

## Slots

A slot is a feature a user of it names and any service may fill: `common/<name>` for one services share,
and `agency/…`, `receiver/…` or `web/…` for one the platform names for itself. The user knows the slot's
name and its routes, never who fills it; `docs/slots.md` lists every slot with its routes.

- A service that fills a slot states it under `fills`; `bmo-app-attach`'s `Slots` answers who does,
  the first by name or all of them.
- The list is read again once it is a minute old; while the account service does not answer, the last
  list read stands.
- **A slot nothing fills** is not called: no log, no retry, and that feature alone is absent. A filler
  that does not answer is **unreachable**, handled as any unreachable service.
- A call is made under the caller's own key and no other credential.
- A service that waits and asks again reads the slot anew each time and ends where it is empty.

## Rights a service asks

A service states what it needs of another in its `relations.toml`, a `[[relation]]` with `subject`
`service:<itself>`, the `relation` and the `object`: another's object, or a slot's facet,
`<slot>:<facet>`. It sends the file with its own declaration (`bmo-chat`'s `docs/chain.md`, 「The
relations a unit designs」). A request gives nothing until the object's owner opens it with the same
relation:

- `subject = "service:?"` on its own object opens that object to every service that asks;
- `subject = "<slot>:<facet>"` opens its own object to every service that asks for that facet;
- `subject = "approved:<slot>:<facet>"` does so once an administrator allows the asking service.

An object ending `:?` takes the asking service's name, so each reaches its own alone. A right that names a
person's act, `act_for`, is bounded by what that person may do. The account service lists every request,
whether it is open and when it first came, and an administrator may take one back.

A repository with no server sends its file from a deployment step: `bmo-app-declare relations
<namespace>`, run in the repository. A script that needs a filler's address runs `bmo-app-declare slot
<slot> --namespace <namespace>`, which prints it, or prints nothing and ends with 3 where nothing fills
the slot.

## Reading what is linked

A service that states `links` answers `/links/find`, `/links/resolve` and `/links/read` at its address,
the person read for named in `Owner-Key`. The caller holds `viewer` on `<namespace>/link-read:root`,
which each such service gives `service:*` in its `relations.toml`; the check asks the key alone, never
whether the person holds that relation too. What the person may see stays the answering service's to
judge.

## Absent, unreachable, refused

A service with no attachment is **absent** (not installed) and is not called; one removed is no longer
listed, and its requests go with its attachment's removal on the server's token. One attached that does not
answer is **unreachable**. One that answers a 4xx **refused**.

## Owner records

A unit that holds things together, such as a project, states each as an owner record that others follow.

- `PUT /owners/{label}` states one whole: `name`, `room` (a chat id as text, or null), `archived` and
  `people`, each an `account` and its `access`, one of `read`, `edit`, `manage` and `owner`, each
  including the ones before it. The label is `<namespace>:<id>` of the caller's namespace; another's is
  refused.
- `DELETE /owners/{label}` marks it deleted, a label never stated included, so a follower that holds
  things under it still hears. A deleted label stays deleted: a later `PUT` is refused `410`.
- Every change raises the record's `revision`, a number that only grows across all records; the same
  content again raises none.
- `GET /owners/{label}?account={id}` answers the record with that account's `access`, null where it has
  none, and `404` for a label never stated. No answer carries the list of people.
- `GET /owners?after={revision}` answers `owners`, the records changed after that revision in revision
  order, at most 200, each as it stands now: `owner`, `name`, `room`, `archived`, `deleted` and
  `revision`. With none it holds the answer until one is stated or a minute passes.

## Following

A follower keeps the last revision it applied in its own store, asks from there and applies each record
in order. A record states what stands, so applying one twice changes nothing. A record that fails to
apply stops the follow at the revision before it: the follower asks again after 5 seconds, doubling to
10 minutes, and says each reason once. No order is kept between followers.

## Panels

A console bundle offers pieces of its screen to other screens through `panels` in its manifest, each at
a named place with a role of its own (`bmo-ui`'s `docs/console-bundles.md`).

## Removal

An application's removal script withdraws its attachment once its units are down (`docs/removal.md`).
