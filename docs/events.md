# The event window: `bmo-app-events`

The events a service publishes, kept in memory since its start and handed to every open stream. The
crate holds the window and the live readers; the kinds, who an event reaches, the page's limit and the
rule of resuming are the service's.

- **At most the last 1000 events are kept,** numbered upward from the start's moment in milliseconds
  times 1000, so a number of an earlier run stands before the window.
- **An event** is its number `id`, its `kind`, the moment `at` in epoch milliseconds and its `data`,
  already rendered by the service, which decides what becomes of data that does not render.
- **Beside each event a service keeps what it judges readers by,** which never leaves in the event.
- **A number is gone** where it stands before this run or before the oldest event still kept.
- **Following** answers the kept events after a number, then each one published from then on, in order
  and none twice; with no number it answers those published from now. A number that is gone follows
  nothing. A reader that falls behind the live channel passes over what it missed and goes on.
- **A part of the service may subscribe** to each event published from then on, beside the streams.
- **Stopping ends the streams:** a service closes each open stream on `stopped`.
- **A server-sent event** carries the kind as its name, the number as its id and the whole event as its
  data.
