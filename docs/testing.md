# What services' tests share: `bmo-app-testing`

Taken as a development dependency alone.

- **The two road checks** (`docs/transport.md`): a service hands in a stand-in router that says which
  road answered it, and the call its own code makes; one check expects the socket beside the port, the
  other the address where no socket stands.
- **The stand-in account service:** it knows keys and the units they belong to, keeps the relations
  declared to it, answers who may do what off them, records each question, and can be told to answer a
  status to every question asked under a caller's own key. A test may name further subjects a caller
  holds beside its own.
- **A held port,** as below.
- **A test run alone:** one that sets what stands for the whole process starts its own binary again on
  that one test, and the starting process fails unless it ran and passed there.
- **The deployment's `platform-mode` step,** run as a deployment runs it, out of the declaration a service
  hands in: it writes `console` where the data root holds no word for the mode and keeps a written one, as
  the service's own reading takes it.

## A port nobody answers

A held port is bound and never listened on, on the loopback the test names, IPv4 or IPv6, and stays held
until the test process ends. A connection to it is refused at once, and no bind that asks for any free port
is given its number. It serves three cases:

- an address that only refuses;
- a number a test or its child process opens later;
- an address a stopped server leaves behind: the server is opened on the held address, which refuses again
  once it is closed.

Opening it takes a bind with SO_REUSEADDR.

## Scratch databases

Behind the feature `postgres`, which stands on the driver alone, so a harness of any store takes it.

- **The server** is the one `BMO_TEST_POSTGRES` names, else the testbed's own test server; neither standing
  fails the test.
- **A harness names its prefixes,** its former ones beside them, and the migration that makes its template.
  The template is made once a process; a test takes a copy of it, or a blank database, by name, and drops it
  when done.
- **A preparation of the template that fails** fails only the test that ran it: the next test drops what was
  left and makes it anew. After a set number of failures no further try is made and a copy fails at once. A
  failure from the preparation always says the first failure's reason.
- **A drop goes on a thread and runtime of its own,** so a guard can drop from inside a test. It ends this
  role's own sessions first and forces no other role's. A harness may bound its wait, past which the drop
  goes on behind the test.
- **A database somebody is on** can be neither dropped nor copied, so both read who is there. A server
  process, an autovacuum worker among them, and a session of this role that the drop has ended leave by
  themselves and are waited for, up to a limit meant only for one that never does. Another role's session,
  and this role's own session on a template being copied, fail the call after a few tries. The failure names
  each holder's process, kind, state and wait, as far as the server shows them to this role.
- **The sweep** comes before a process's first database, or behind it where the harness says so, and drops
  what dead processes of that harness left: this role's databases, under its prefixes, whose process no
  longer runs and that no client's session is on.
