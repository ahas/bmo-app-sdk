# The API document's pieces: `bmo-app-openapi`

The parts of an OpenAPI 3.1 document and of a tool's schema that are alike in every service. Each
service writes its own routes, its codes and how a route's operation is put together.

## Schemas

- **One generator for tool schemas and documents:** JSON Schema 2020-12 with no meta-schema, under the
  contract asked for (a type as a caller sends it, or as the service answers it), its definitions at the
  path asked for.
- **A schema stands on its own** as an object at its root, with the definitions beside it under `$defs`:
  a root that is a `$ref` is wrapped in `allOf`, and one that is no object becomes a bare object. A
  schema written with a generator of its own carries only the definitions it uses.

## Route parts

- **A body's content,** a path parameter and the joining of parameter lists.
- **Query parameters** come one for each field of the query's type, in three forms a service's document
  keeps one of: with `required` read off the type and the description repeated beside the schema; every
  one optional; or the description moved out of the schema and a nullable type narrowed, since a query
  parameter is sent or left out and never sent as null. That last form also stands alone, over a query
  object's schema already written, and narrows a nullable reference as it does a nullable type.
- **An error answer** is the error shape described by its codes' meanings: one line a code, taken from
  the service's table, or, for a harness plugin's document, a bulleted list where several codes share a
  status.
- **A plugin route's inputs** (parameters, body, whether it can fail, what it refuses) are declared by
  the methods the crate gives any route that holds them.
