# A harness's record read: `bmo-app-record`

The part of reading a run's record that every reader makes alike. Which lines a record leaves, and what a
reader keeps of them, is the reader's own.

- **A value keeps its order.** An object's keys stand as they were written, a name written twice keeping
  its first place and its last value, and the value is written back as JavaScript's `JSON.stringify`
  writes it, so two readers of one record read the same text.
- **A tool's answer as text:** its parts joined by lines, a block's `text` where it has one, anything else
  as written.
- **How a call ended** is read off the answer's error mark, else off the structured result beside it:
  `failed`, `succeeded`, `running`, or `unverified` where neither says.
- **A thread's rollout:** which line is one of its response items, and what a tool call among them was
  handed.
