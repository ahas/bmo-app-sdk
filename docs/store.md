# A service's database: `bmo-app-store`

The way a service reaches its PostgreSQL database. A service's tables, its statements and its
migrations are its own.

- **One way to bind and run a statement:** every number at the widest of its kind, since the driver
  prepares a text with the types its first values had and refuses another width later.
- **A plan the schema outlived** is met when a table moved under a prepared statement. The work runs once
  more, on a connection opened after the move; every connection opened before it is closed as it is next
  handed out. Any other error is answered as it stands, and where the second run fails too the first error
  is the answer.
- **A pool** holds at most the connections it is told and sets no idle or lifetime limit of its own; a
  service sets those on it. It connects at once, or at its first statement.
- **The fault** a store answers is a type of the store's own, written by the crate's macro, since only the
  words naming the database differ.
- **Adoption** takes an install whose record of migrations names exactly those of the last release
  before 1.0.0 and rewrites it to name the baseline alone, touching no other table and no row. A record
  naming only part of them is refused with the last it holds; any other record, and none, is left to the
  migrator. Reading the record under its lock stands apart, for a service that folds more than that.
