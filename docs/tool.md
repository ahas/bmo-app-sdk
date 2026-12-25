# A service's tool program: `bmo-app-tool`

The plumbing of the program a service gives the tool host: a process per call, the call read on
standard input and the answer written on standard output. The protocol is the tool host's own and is
stated by it (bmo-pocket's `docs/authoring.md`); this crate reads and writes it and defines none of it.
A service takes one of the two forms.

## The route tool

A program apart from its service, each entry one call of a route.

- **A call of another protocol, or one that does not read, is refused** before anything is asked.
- **The data root** is the one the session's record hands in as `BMO_DATA_DIR`; a record that hands
  none is refused.
- **The service's address** stands in the service's env file under the data root. **The bearer** is the
  agency identity key of `env/identity/agency.token` where that file stands, else the service token of
  the env file; an empty or unreadable key file is refused.
- **The one retry:** where the bearer is the key and the env file names another token, a call answered
  401 or 403 is made once more with that token. No other answer is asked again.
- **A session naming no holder acts for no one,** and arguments that are no object are refused; an
  argument that is null is left out.
- **A path's `{names}` are filled from the arguments,** in one of two forms: into the path's text as
  they stand, or each as one percent-encoded segment whatever it holds.
- **A read sends the other arguments as the query,** any other method as the JSON body. A refusal of
  the service is told in its sentence, with who may, the next step and its code where it named them.

## The entry tool

The service's own binary answering as the tool, each entry registered beside its own answer.

- **A call** is protocol 1 and of kind `call`, and hands the session's record.
- **What an entry answers** is lines a person reads and the value a program reads; no lines is said as
  nothing standing there.
- **A refusal** is a tool error holding the sentence; a call the program could not answer at all is one
  opening `ERROR:`.
- **The registry is the service's,** as are what an entry is called with and who it acts for. The crate
  finds the entry of a full name, `<namespace>/<name>`, and names every name registered twice.
