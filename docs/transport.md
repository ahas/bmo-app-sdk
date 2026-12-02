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
