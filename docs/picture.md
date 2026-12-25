# Pictures: `bmo-app-picture`

A picture read and redrawn without a system library.

- **The type of bytes** is read off their first bytes: JPEG, PNG, GIF, WebP, AVIF and ICO, else none.
- **Decoding reads** JPEG, PNG, WebP, GIF, TIFF, AVIF and, with the `svg` feature, SVG, and nothing
  else; upright where asked. An SVG is drawn at its own size with the machine's fonts.
- **Transparency** is any pixel less than opaque.
- **Redrawing** lays a picture on white, keeps a size inside a square without enlarging it, and writes
  JPEG at a quality of 1 to 100.
- **The `svg` feature is on by default;** a service that reads no SVG leaves it off.
