# What services' tests share: `bmo-app-testing`

Taken as a development dependency alone.

- **The two road checks** (`docs/transport.md`): a service hands in a stand-in router that says which
  road answered it, and the call its own code makes; one check expects the socket beside the port, the
  other the address where no socket stands.
- **The stand-in account service:** it knows keys and the units they belong to, keeps the relations
  declared to it, answers who may do what off them, records each question, and can be told to answer a
  status to every question asked under a caller's own key. A test may name further subjects a caller
  holds beside its own.
