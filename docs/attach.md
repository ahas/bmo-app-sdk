# What attaches

A service plugs into a BMO host by telling the account service what it is and what others may link to
it. Nothing on the account service names it beforehand. Its screens and their panels are stated apart,
in its console bundle's manifest, which a console reads at the address the service's install writes into
the console's settings. This is the contract's one text; the client of it is the crate `bmo-app-attach`
(`crates/attach`), which a service takes with or without the skeleton, and a service on the skeleton
only writes `[attach]` in its manifest (`docs/manifest.md`).

## Who calls

Every call carries the server's bearer token and the unit's own key in `Caller-Key`
(`env/identity/<namespace>.token` of the data root). The key's namespace is the name the account service
files everything under; no body names it. A machine names its account service in `env/web.env` of the
data root, `WEB_ADDRESS` and `WEB_TOKEN`, so a service needs no setting of its own.

A service holds a key only where it is trusted: a registered key reads every owner record and, through
`service:*`, whatever a unit opens to every registered service.

## The attachment

- `PUT /attachments` states the caller's attachment whole, replacing what it stated before:
  `address`, `name` (by language, `en` always), `icon` and `links`, each link a `kind`, its `name` by
  language, its `icon` and `tab`, false unless the kind asks for a tab of its own.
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

## Reading what is linked

A service that states `links` answers `/links/find`, `/links/resolve` and `/links/read` at its address,
the person read for named in `Owner-Key`. The caller holds `viewer` on `<namespace>/link-read:root`,
which each such service gives `service:*` in its `relations.toml`; the check asks the key alone, never
whether the person holds that relation too. What the person may see stays the answering service's to
judge.

## Absent, unreachable, refused

A service with no attachment is **absent** (not installed) and is not called. One attached that does not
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

A console bundle offers pieces of its screen to other screens through `panels` in its manifest
(`bmo-ui`'s `docs/console-bundles.md`).

## Removal

An application's removal script withdraws its attachment once its units are down (`docs/removal.md`).
