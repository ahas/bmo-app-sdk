# The harness plugin's server: `bmo-app-mcp`

The MCP server a service's harness plugin starts, on standard input and output, over the service's own
tool list.

- **A service's tool** says its name, what it does, its input and output types and the call it makes;
  the server holds the list, lists it and dispatches to it.
- **Each listed schema stands on its own** with the definitions it uses and no other (`docs/openapi.md`,
  「Schemas」). The input and the output are each written under the contract the service names.
- **A call that comes back** is the tool's structured result. One that fails is a tool error whose text
  is the failure's content, with no structured content, which would be read against the output schema.
- **A tool that is not listed** is refused as invalid parameters, in the service's own sentence.
- **The failure of a thin tool** is its arguments not being the tool's shape, told as `bad-request`, or
  what the service's client came to: the status with the code and error the service answered, else the
  sentence saying why nothing answered. A service whose client is `bmo-app-client` takes this reading of
  its call error with the `client` feature.
