# The plumbing under a published client: `bmo-app-client`

What a service's published client is made of, under its own methods, one for each route.

- **The error shape** is `code` and `error`, the code being the service's own type.
- **A call that did not come back with its route's answer** was answered in the error shape, was
  answered something unreadable (a success that is not the route's body, or a failure that is not the
  error shape), or did not arrive.
- **Each segment of a path is escaped as one.**
- **The one retry:** where the client holds a fallback token, a call answered 401 or 403 is made once
  more under it, and that answer stands. A service says it once a process, in its own line, or not at all.
- **The HTTP client is the service's,** built over the road of `docs/transport.md`.
