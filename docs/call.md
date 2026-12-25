# One call of the tool host's protocol: `bmo-app-call`

What a placed program reads and writes for one call. The protocol is the tool host's own and is stated by
it (bmo-pocket's `docs/authoring.md`); this crate reads and writes it and defines none of it. A program
that takes no more than this carries no HTTP client and no road to a service, which `bmo-app-tool`
(`docs/tool.md`) does.

- **What is handed** on standard input is the protocol version, what is asked and the session's record,
  read as the program's own type. A request that does not read, or one of another protocol, is refused; a
  program that words its own refusal tells the two apart.
- **What is asked** is a call of an entry, a listing or a read of resources, or a kind this crate only
  names as another.
- **The answer** is the protocol's tool result: text and picture pieces, whether it is a refusal, and the
  structured value where the tool has one, written only then. A call that could not be answered at all is
  a refusal opening `ERROR:`; arguments that do not fit a tool's input are such a failure, or the
  invalid-arguments error where the host is to say so.
- **The sockets** a call is handed are its call-back socket and each shared helper's. One thing is asked
  on a line and answered on a line; a socket that answers nothing is an error. They are a Unix platform's.
