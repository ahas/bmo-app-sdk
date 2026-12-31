# The road between units: `bmo-app-transport`

- **The base library that chooses what a call travels, never what it says.** A unit's API is the
  one it documents: its routes, its JSON envelope, its bearer token and its HTTP stay exactly as
  they are here. What this crate decides is the road under the request. Within one machine a call
  between units goes by a Unix socket; between machines it goes by TCP. Nothing a unit answers
  changes with the road.
- **Every unit keeps answering both roads.** The serving loop here binds the socket beside the TCP
  address the unit was given and serves the same router on both, so a caller that has no socket
  road (another machine, another user, a pinned process) is answered the same way.
- **The socket is a Unix platform's road.** A build target whose platform has no Unix sockets has
  no socket road at all: the crate builds there with the socket parts absent, the unit answers the
  address it was given over TCP alone, and every call of every client travels TCP. The machine's
  socket settings decide nothing, and no API, route, answer or refusal of a unit changes with the
  target it was built for.
- **Beside the road it carries the one opening of a path a caller names.** A unit that reads or
  writes a file of this machine for whoever calls it opens that path through this crate, and
  nowhere else: what the caller may reach is handed to the opening, which never works it out for
  itself. 「What a caller may open on this machine」 states it. The opening rests on the kernel's
  own resolution beneath a held folder, so it stands where that kernel does and a build target
  whose kernel lacks it builds the crate without it.

## Where the socket stands

- **The folder** is `$BMO_SOCKET_DIR` where a deployment names one, else the machine's runtime
  folder (`$XDG_RUNTIME_DIR`) under `bmo/`, the folder the tool host's control socket already
  stands in, else `/tmp/bmo`. A folder this crate makes belongs to the user who runs it, mode
  `0700`. A process with no such folder reachable to it answers on TCP alone.
- **The name** is the TCP port it stands beside, `7841.sock`. A port is what both ends of a call
  already hold without naming each other: the unit from the address it was told to bind, the
  caller from the address it was given to call. So no unit names another, no list of units stands
  anywhere, and a unit added later needs no entry beside its own port.
- **One port, one socket**, whichever interface that port answers on. A unit serving several
  ports (an API, a quota route, a gateway) has a socket for each.

## Who may reach it

- **A socket is entered through its folder and its file permission, and that is the access control
  of a same-machine call.** A loopback TCP port is open to every process on the machine, whatever
  user runs it; a socket in a folder only the units' user enters is reached by that user and by
  nobody else. The token still decides whose call it is; the permission decides who may ask.
- **The mode is `0600` by default,** the mode the machine's other control sockets stand in, and
  `$BMO_SOCKET_MODE` widens it (an octal mode) for a deployment whose units run under several users
  sharing a group.
- **The folder is the deployment's own.** Where a deployment sets a folder several users write to,
  whoever can write there can answer for a port; the default folder is not such a place.

## Standing up, and standing down

- **A stale file is taken away and the port is bound again.** Before binding, the path is asked
  whether anything answers on it. Nothing answering means the file is what a killed process left:
  it is removed and the socket is bound. Something answering means another process holds the name:
  it is left where it stands, the fact is said once on standard error, and the unit answers on TCP
  beside it. A socket that cannot be bound is never a reason a service does not stand.
- **The file is removed when the serving loop ends,** so a replacement finds no body's socket under
  its name and a caller finds no dead path. Where a process was killed before it could say so, the
  next start clears the path as above.

## Taking the road

- **`client(url)` and `apply(builder, url)`** build a client for one unit's address: where the URL
  names a loopback address and a socket stands answering beside that port on this machine, every
  call of that client travels the socket; every other URL travels TCP. The URL, its scheme, its
  host and its port are sent as they were, so the unit at the other end cannot tell which road a
  call came by, and its routes, its refusals and its logs say nothing of it.
- **No certificate is read for an address that asks for none.** On an `http://` address whose host
  is `localhost` or an address that is not the internet's, the client is built without the
  machine's certificates. An `https://` address, a named `http://` host and an internet address
  keep them, so their checks stand, a redirect's included.
- **The road is chosen when the client is built,** and a client is cheap to build. A caller that
  stands before the unit it calls, or that cannot enter its folder, takes TCP and keeps it until
  the client is built again; a caller built per call, per session or per request needs nothing for
  a unit's replacement to reach it by the socket.
- **`$BMO_TRANSPORT` is the deployment's switch.** With nothing set, or `socket`, a same-machine
  call takes the socket where one stands. Set to `tcp`, the process answers no socket and calls
  over TCP only: the way a machine is turned back to the old road with no rebuild.
- **A call to another machine always travels TCP,** because a socket stands on one machine only and
  the address of a unit elsewhere has no socket beside it here. A node, another machine's worker or
  an outside client needs nothing new.

## What stays on TCP

- **The health verb and the deployment** ask the address the unit documents, over TCP, as before:
  what is being declared ready is the documented address, and a page server or a proxy in front of
  it reaches that address, not a socket.
- **A unit whose server is not Rust** answers on TCP until it binds the path itself. The path and
  the port are the whole contract, so a Node, Bun or Python server joins by binding the same path
  with the same permission and by taking the road in its own client; nothing in a Rust unit changes
  when it does.
- **A router that asks, on each call, for the address the call came from** is answered on the
  address only. A Unix socket carries no peer address of that kind, so a serving loop handed such a
  router answers its one road; a unit that wants both roads reads who a call is made by from what
  the call itself carries, its token and the person it acts for, as every unit's routes already do.
- **The bytes stay HTTP.** A faster encoding of the same calls is a separate decision, weighed
  against what the socket leaves unexplained, and nothing here asks for it.

## What a caller may open on this machine

- **One opening serves every unit.** `Ground` opens a path a caller names for reading
  (`open_read`), for writing (`open_write`) and for the folders a written file needs
  (`create_dir_all`), and hands back what it opened; it moves a file into a place the caller names
  (`rename`), which is how a unit puts a file it wrote whole into its place, and takes a file away
  (`remove_file`). A unit that opens a caller-named path of this
  machine another way, or that judges a name resolved beforehand and opens what that name gave
  after, leaves the rule unheld; a unit added later takes this opening. Which folders are whose
  ground stands in the platform's account isolation document (`docs/account-isolation.md` of
  bmo-agency, 「A hosted entry's path」); this crate holds the opening shut to what it is handed.
- **What the caller may reach is handed in, never worked out here.** `Ground::WholeMachine` is a
  caller that keeps the machine whole: it opens any path as the machine's own user does, links and
  all, as before. `Ground::Own(folders)` is a caller that reaches the handed folders and nothing
  else. Those folders are the unit's own answer about whoever calls, never a field of the call:
  nothing here names an account, a unit, a role or an entry, and none decides for another.
- **A path is judged by where it stands under a folder, not by its spelling.** An absolute path is
  opened beneath the ground folder it stands under, the longest one where several would do, and the
  walk from that folder's handle is what decides. A name given as a path of no folder is opened
  beneath the ground where the ground is one folder, which is how a unit serves a name its caller
  gives for a folder the unit itself keeps, a checkpoint by its file name or a saved secret by
  its name; where the ground holds several folders such a name is refused, since which folder it
  names is nobody's to guess. A path that stands under no folder of the ground is refused before it
  is looked at.
- **A path outside is refused in one sentence that tells nothing of the file.** One refusal,
  `PermissionDenied` with a single message, answers a path under no folder of the ground, a path
  that climbs with `..`, a path that runs through a symlink or a magic link, a path that would cross
  to another device, and a ground folder that does not stand, whether the file stands there or not.
  A path inside the ground is answered by what the machine says of it, so a file missing inside the
  caller's own folders is still not found.
- **The opening, not the name, holds the rule.** The ground folder is opened and held, and the rest
  of the path is walked from that handle with the kernel's own resolution that keeps every step
  beneath it and follows nothing outward (`openat2` with `RESOLVE_BENEATH`, links, magic links and
  device crossings refused), and what is opened there is what is read, written or made. A name is
  never resolved first and opened after, so a link laid between a folder's top and its file leads
  nowhere, and nothing outside can be named into the ground between the look and the open. A written
  file is made beneath the folder the same way and never through a link, and `create_dir_all` makes
  folders no further than the ground reaches. A move and a removal hold the folder each last name
  stands in, walked beneath the ground the same way, and act on that last name within the held
  folder: a link standing at the name is moved or taken away as the link it is and never followed,
  so a file is put nowhere the ground does not reach, and nothing outside is taken away. A ground
  folder itself is no file to move or take away.
- **A kernel that answers no such opening is refused, not worked around.** Where the opening call is
  missing the end is an unsupported error; the plain open is never taken in its place, since what it
  leaves open is the whole reason for this one.

## Which addresses are the internet's

A unit that calls an address someone else names asks here whether it is one of the internet's: not this
machine's loopback, not a private, link-local, shared or unspecified network, nor a multicast or
broadcast address, an IPv4 address written as IPv6 judged as the IPv4 one. Who may name which address is
the unit's own rule.
