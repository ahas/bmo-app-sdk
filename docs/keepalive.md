# The keepalive schedule's rule: `bmo-app-keepalive`

When a kept prompt-cache prefix is due a ping, and in what order a pass pings. Everything is judged from
what the caller hands in, the time included: the crate reads no clock, store or policy and has no
dependency of any kind. Who keeps the records and switches, and who sends the pings, is the caller's.

## When a target is due

- **Its touch** is the latest of its last use and last warmed answer, and of its last failed attempt
  where its clocks say a failure touches.
- **It is due** once it has stood idle at least its stretch while its prefix is still there: below the
  lifetime less the margin, where a lifetime is declared. A target never touched is due wherever anything
  is left of its lifetime.
- **An idle override** of a pass stands in for the stretch of the targets that honour it.
- **When it is next due** is judged with no override; none where its prefix is gone by then.

## A pass

- **A target goes** only where it is on, not paused and due.
- **Order** is by rank, then consumer, then target name.
- **A group goes together,** where its first target stands in that order: of its due targets the oldest
  touch first, one never touched oldest of all, up to the group's limit. A group's name is its consumer's
  own.

## Beside them

- **A switch** is the subject's where thrown, else the registration's default, else the policy's.
- **A reason** is cut to a length counted in the UTF-16 units a script counts.
