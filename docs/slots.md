# Slots

A slot is a feature its user names and any service may fill (`docs/attach.md`, 「Slots」). A service that
fills one answers the routes below as written; one built from this document alone can take the filler's
place. A caller reads who fills a slot with `Slots` and calls the address under its own key.

## The slots

| Slot | What it is | Facets a request names, each with the object the filler opens |
|---|---|---|
| `common/documents` | Filed documents | `document` (`viewer`, `editor` on `<filler>/document:*`), `person` (`act_for` on `<filler>/user:*`), `unit` (`act_for` on `<filler>/unit:*`) |
| `common/decisions` | Forms and documents awaiting decisions | `person` (`act_for` on `<filler>/user:*`), `screen` (`viewer`, `editor` on `<filler>/screen:*`), `document` (`viewer`), `event` (`viewer` on `<filler>/stream:events`) |
| `common/absences` | Attendance months | `unit` (`viewer` on `<filler>/unit:*`) |
| `common/works` | Works on a board | `person` (`act_for` on `<filler>/user:*`), `screen` (`editor` on `<filler>/screen:*`) |
| `common/agenda` | Calendars | `source` (`editor` on `<filler>/source:?`, the asking service's name), `person` (`act_for` on `<filler>/user:*`), `screen` (`editor` on `<filler>/screen:*`) |
| `common/research` | Research runs | `person` (`act_for` on `<filler>/user:*`), `screen` (`editor` on `<filler>/screen:*`) |
| `common/work-board` | The board page a work is opened at, named by the fill's `settings.link` | none |
| `common/branches` | A research run's branches | `open` (`editor` on `<filler>/branch:*`) |
| `common/looks` | Looking at files | `look` (`editor` on `<filler>/look:*`), `upload` (`editor` on `<filler>/upload:*`) |
| `common/person-tokens` | Access tokens of a person's account | `token` (`editor` on `<filler>/page-token:all`) and `person` (`act_for` on `<filler>/user:*`), both allowed by an administrator |
| `agency/machines` | Machines and what runs on them | `list` (`viewer`, `editor` on `<filler>/list:nodes`), `login` (`viewer` on `<filler>/node:*`); `run` (`editor` on `<filler>/node:*`) and `person` (`act_for` on `<filler>/user:*`), both allowed by an administrator |
| `agency/cards` | Graphics cards on demand | `demand`, `placement` (`viewer`, `editor`), `cluster` (`viewer`) |
| `agency/card-declarations` | A service's own card declarations, named by the fill's `settings.root`, read by whoever fills `agency/cards` | none |
| `receiver/speech` | Listening and speaking | `briefings`, `events`, `voices` (`viewer`), `syntheses` (`editor`), each on `<filler>/route:<facet>`, `events` on `<filler>/route:live-talks` too |
| `receiver/touch` | Keeping a conversation's cache warm | none |
| `receiver/road` | A conversation road, named by the fill's `settings.key` | none |
| `receiver/room-holder` | How many records name a room, asked before it is given another number; several services fill it together and each is asked | none: the filler opens the route to `service:receiver` |
| `receiver/hearing` | Hearing a recording, a tool's entry | none: a tool states the slot in `tool.toml` |
| `web/mail` | Sending the console's confirmation mail | none |
| `common/page`, `common/web-read`, `common/web-search`, `common/search-engines`, `web/raster`, `web/link-preview` | Entries the tool host calls for its caller | none: a tool states the slot in `tool.toml` |
| `common/office` | The office page a person's browser opens through the console | none |
| `common/office-files` | File facts and content behind a token per file | none |
| `common/index-closes` | Index closing values, a tool | none |

The filler opens a facet with one `relations.toml` line per relation, its `subject` the facet
(`common/agenda:source`), or `approved:<facet>` for one an administrator allows; the caller asks with
`service:<itself>` on the object `<slot>:<facet>`.

## Routes and fields

Every route takes `Authorization: Bearer` with the caller's key unless it says otherwise. `Owner-Key` names
the person a call is made for and `Owner-Unit` the unit; `?` marks a field that may be absent. A list
answers `{items, more}`.

### common/documents

Document routes take `Owner-Key` or `Owner-Unit`, not both. A Document is `id`, `kind`, `title`, `scope?`,
`actorName`, `owner?`, `ownerUnit?`, `labels` (string map), `description?`, `attachmentCount`, `hasPicture`,
`createdAt`, `changedAt` (epoch ms) and `permission?` (`read`, where the reader reads alone).

| Route | Request | Answer |
|---|---|---|
| `POST /documents` | `kind`, `title`, `actorName`, `labels`, `body?`, `html?`, `scope?`, `description?` | 201 Document |
| `GET /documents` | query `kind?`, `scope?`, `label?` (`key:value` or `key`), `q?`, `picture?`, `before?`, `after?`, `limit?` | Documents |
| `GET /documents/{id}` | | Document |
| `PATCH /documents/{id}` | `labels` (replaces them all), `title?`, `body?`, `html?` | Document |
| `GET /documents/{id}/content` | query `scheme?` (`light`, `dark`, `system`), `download?`, `language?`, `width?` | the bytes |
| `GET /documents/{id}/attachments` | query `after?`, `limit?` | Attachments: `id`, `documentId`, `name`, `mediaType`, `kind`, `byteCount`, `role?`, `createdAt` |
| `POST /documents/{id}/attachments` | `name`, `mediaType`, `content` (base64), `role?` | 201 Attachment |
| `PUT /documents/{id}/attachments/{attachmentId}` | `content` (base64), `mediaType?`, `role?` | Attachment |
| `POST /documents/{id}/units` | `units` (1 to 200 ids) | `{items, more}` of `id`, `documentId`, `unit`, `sharedAt` |
| `POST /documents/{id}/members` | `users` (1 to 200 keys), `permission` (`read`) | `{items, more}` of `id`, `documentId`, `user`, `permission`, `sharedAt` |
| `GET /shares` | query `documentId?`, `after?`, `limit?` | `{items, more}` of `token`, `documentId`, `url`, `createdAt`, `expiresAt?`, `password` |
| `POST /shares` | `documentId`, `expiresAt?` (epoch ms), `password?` (4 to 128) | 201 share, 200 the live one |

### common/decisions

`Owner-Key` names the person, the drafter on a new document. A Document is `id`, `companyId`, `formId`,
`formKey`, `matter`, `drafter`, `draftedBy`, `unitId`, `title`, `amount`, `period` (`first`, `last`),
`recipients`, `handlingUnitId`, `subject` (`projectId`, `title`), `attachments` (`archiveId`), `state`,
`phase`, `handling` (`unitId`, `arrivedAt`, `handler`, `takenAt`), `deliveries` (`unitId`, `deliveredAt`),
`number`, `archiveId`, `rounds`, `acts`, `createdAt`, `changedAt`, `submittedAt`, `completedAt`, `link`
(the console path the document is opened at); one read
alone also carries `body`, `proposal` and each round whole (`number`, `phase`, `unitId`, `drafter`, `state`,
`steps`, `copies`, `lineReason`, `rejection`, `submittedAt`, `endedAt`).

| Route | Request | Answer |
|---|---|---|
| `GET /forms` | query `company?`, `live?` | Forms: `id`, `companyId`, `key`, `name?`, `default`, `fields` (`amount`, `period`, `recipients`, `handlingUnit`), `twoPhase`, `handlingUnitId`, `numbering`, `prefix`, `filed`, `live`, `createdAt`, `changedAt` |
| `GET /documents` | query `box?`, `unit?`, `formKey?`, `state?`, `phase?`, `subjectProjectId?`, `completedAfter?`, `completedBefore?`, `q?`, `after?`, `limit?` | Documents, without `body` and `proposal` |
| `POST /documents` | `formKey`, `title`, `id?`, `unitId?`, `matter?`, `body?`, `amount?`, `period?`, `recipients?`, `handlingUnitId?`, `subject?`, `attachments?`, `line?` (`kind`, `user`), `copies?` (`kind`, `user` or `unitId`), `lineReason?` | 201 Document, 200 for the drafter's existing `id` |
| `GET /documents/{id}` | | Document |
| `PATCH /documents/{id}` | one kind per call: the draft fields of `POST`, or `state` (`running`, `withdrawn`, `draft`), or `handler` with `line?`, `copies?`, `lineReason?` | Document |
| `GET /events?kinds=document.changed` | query `after?` or `Last-Event-ID`, `limit?` with `Accept: application/json` | a stream, or a page; each event `documentId`, `companyId`, `formKey`, `state`, `phase`, `subjectProjectId?`; 410 `gone` before the kept window |

### common/absences

| Route | Request | Answer |
|---|---|---|
| `GET /units/{unitId}/months/{YYYY-MM}` | `Owner-Key` or `Holder-Name` | `unit` (`id`, `name`, `picture`), `month`, `people`: each `person`, `unitId`, `state`, `submittedAt`, `days`, `missing`, `flexWeeks`, `allowance`, `overtime`, `minutes`, `leave`, `hours` |
| `GET /people/{person}/months/{YYYY-MM}` | `Owner-Key` or `Holder-Name` | `person`, `companyId`, `month`, `state`, `submittedAt`, `pattern`, `days`, `missing`, `flexWeeks`, `allowance`, `overtime`, `minutes`, `leave`, `acts` |

### common/works

Every route takes `Owner-Key`. A Work is answered with the caller's `rights`.

| Route | Request | Answer |
|---|---|---|
| `GET /works` | query `unit?`, `below?`, `parent?`, `top?`, `state?`, `assignee?`, `after?`, `limit?` | Works |
| `POST /works` | `title`, `kind?`, `summary?`, `unit?`, `parent?`, `assignee?`, `aliases?`, `criteria?`, `target?`, `value?`, `weight?`, `start?`, `due?`, `plan?`, `repeat?`, `valueClass?`, `unspecified?`, `priority?`, `labels?`, `points?`, `code?`, `indicator?`, `requestedBy?`, `delays?`, `conditions?` (`approvers`, `inspections`, `approvals`), `children?`, `source?` | 201 Work |
| `GET /works/{id}` | | Work with `children` |
| `PATCH /works/{id}` | any of `title`, `summary`, `aliases`, `criteria`, `kind`, `target`, `weight`, `start`, `due`, `plan`, `repeat`, `valueClass`, `unspecified`, `disputed`, `priority`, `labels`, `points`, `code`, `indicator`, `requestedBy`, `delays`, `conditions`, `keepOpen`, `parent`, `state` (`live`, `done`, `cancelled`) | Work; 409 `conditions-unmet` |
| `GET /works/{id}/tree` | | TreeWorks: a Work with `depth` and `rights` |
| `POST /works/{id}/draft` | `accept`, `reason?` | Work |
| `POST /works/{id}/split` | `children`, each as `POST /works` takes one | the bundle; 409 `split-changes-progress` |
| `GET /works/{id}/conditions` | | `holds`, `missing`, `approvals` (`form`, `document` with `id`, `title`, `completedAt`, `link`) |
| `POST /works/{id}/conditions` | `criteriaMet?`, `approve?` or `reject?` (a line) | Work |
| `GET /works/{id}/changes`, `/entries`, `/assignments`, `/relations`, `/record`, `/rooms`, `/comments`, `/carriers` | query `limit?` | a list, newest first; `/record` 403 for one who does not write |
| `POST /works/{id}/entries` | `text`, `date?`, `activity?`, `flow?`, `value?`, `done?`, `minutes?`, `overtime?`, `evidence?` (`service`, `ref`, `link`), `phrase?` | 201 Entry; 409 `conditions-unmet`; 422 `not-an-activity` |
| `POST /works/{id}/assignments` | `assignee` | 201 Assignment |
| `POST /works/{id}/rooms` | `title` | 201 RoomLink |
| `DELETE /works/{id}/rooms/{room}` | | 204 |
| `POST /works/{id}/comments` | `text` | 201 Comment |
| `POST /works/{id}/carriers` | `item`, or `title`, `brief`, `queueName`, `assigneeName`, `priority` | 201 Carrier, 200 where the item already carries |
| `POST /works/{id}/carriers/{item}/end` | `reason` | Carrier |

### common/agenda

A service writes the source named after itself.

| Route | Request | Answer |
|---|---|---|
| `PUT /sources/{own name}` | `name`, `color?` | 201 or 200: `id`, `name`, `color`, `hidden`, `createdAt` |
| `PUT /sources/{own name}/schedules` | `items`, each `itemId` and the fields of one schedule | `written`, `unchanged`, `removed` |
| `PUT /sources/{own name}/schedules/{itemId}` | `title`, `start`, `end` (local ISO), `link?` (none or empty where the schedule opens nothing), `allDay?`, `assignee?`, `company?`, `private?` | 201 or 200: `sourceId`, `itemId`, `realm`, `company`, `title`, `start`, `end`, `allDay`, `link` (empty where none was written), `assignee`, `private`, `own`, `createdAt`, `changedAt` |
| `DELETE /sources/{own name}/schedules/{itemId}` | | 204, also where none stands |
| `POST /{realm}/events` | query `account?`, `holderName?`, `company?`; `calendarId`, `title`, `start`, `end`, `id?`, `description?`, `allDay?`, `alarm?`, `repeat?` | 201: `id`, `realm`, `company`, `calendarId`, `title`, `description`, `start`, `end`, `allDay`, `alarm`, `repeat`, `occurrence`, `creator`, `setBy`, `createdAt`, `changedAt`, `told` |

### common/research

Exactly one of `Owner-Key` and `Owner-Unit`.

| Route | Request | Answer |
|---|---|---|
| `POST /research-runs` | `key` (`search`, `references`), `query`, `language?`, `asker?`, `options?`, `roomId?`, `provider?`, `model?`, `askedBy?`, `preset?`, `include?` | 202: `runId`, `key`, `query`, `asker`, `askedBy`, `roomId`, `provider`, `model`, `state`, `outcome`, `startedAt`, `finishedAt`, `documentId`, `link`, `error`, `branches`, `turns`, `narrations`, `pending` |
| `GET /research-runs/{runId}` | | the same run |

### common/work-board

No route. The fill's `settings.link` is a console path or an `http` or `https` address in which `{work}` stands
for a work's id, as `common/works` answers it.

### common/search-engines

A tool taking no argument. Its structured content is `engines`, each `name`, `category?`, `state`, `reason?`,
`observed_at?` and `suspended_until?` (both epoch ms).

### common/branches

The address is the run record's `branchesAt`; no owner header.

| Route | Request | Answer |
|---|---|---|
| `POST /branches` | `run`, `angle` | once the branch ends: `index`, `state` (`completed`, `failed`), `notes`, `reason?`; 409 `branch-refused`, 404, 400 |

### common/looks

| Route | Request | Answer |
|---|---|---|
| `POST /uploads` | the raw bytes with `Content-Type` and `Content-Length`, at most 20 MiB, 2 GiB for video | 201: `id`, `mediaType`, `bytes`, `sha256`, `createdAt`; 413, 422 |
| `POST /looks` | query `waitMs?`; `mode` (`see`, `watch`, `read`), `question`, `sources` (1 to 16: `kind` `upload` with `uploadId`, `url` with `url`, `path` with `path`), `options?`, `labels?`, `agent?` | 201: `id`, `mode`, `state`, `question`, `sources`, `options`, `backend` (`name`, `model`), `chain`, `answer` (`text`, `format`, `truncated`), `speech`, `frames`, `pages`, `usage`, `error`, `labels`, `subject`, `createdAt`, `startedAt`, `endedAt` |
| `GET /looks/{id}` | | the same look |

### common/person-tokens

| Route | Request | Answer |
|---|---|---|
| `POST /page-tokens` | `account` (number), `scopes` (at least one, as the provider names them) | `token`, `scopes`, `expiresAt`, `node`; 404 `not-found` or `unavailable`, 503 `not-ready` |

### common/office

| Route | Request | Answer |
|---|---|---|
| `GET /office/formats` | no key of a person | `edit`, `view`: file extensions |
| `POST /office/hosted` | `source` (the file's WOPI address), `name`, `language?` | `action` (the engine page to post the host's token to), `edits` |

### common/office-files

No bearer: `access_token`, a token for one file, stands in the query.

| Route | Request | Answer |
|---|---|---|
| `GET /wopi/files/{fileId}` | | `BaseFileName`, `Size`, `OwnerId`, `UserId`, `UserFriendlyName?`, `UserCanWrite`, `UserCanNotWriteRelative`, `LastModifiedTime`, `PostMessageOrigin?` |
| `GET /wopi/files/{fileId}/contents` | | the bytes |
| `POST /wopi/files/{fileId}/contents` | the bytes, with `Content-Length` and `X-COOL-WOPI-Timestamp` equal to `LastModifiedTime` | `LastModifiedTime`; 409 `{"COOLStatusCode": 1010}`, 403 |

### agency/machines

A Node is `name`, `label`, `kind` (`ssh`, `hub`), `hubId?`, `agentName?`, `machine?`, `address`,
`credential?`, `ownership` (`shared`, `personal`), `account?`, `monitored`, `role?`, `callers`, `state`
(`connected`, `disconnected`, `auth`, `hostkey`, `unreachable`, `error`, `unknown`), `tone`, `detail?`,
`checkedAt?`, `connectedAt?`, `up`, `thisMachine`. The routes of a run and a file take the caller's own key
and refuse a service token.

| Route | Request | Answer |
|---|---|---|
| `GET /nodes` | query `after?`, `limit?` | Nodes |
| `POST /nodes` | `name`, `label?`, `role?`, then `host`, `user`, `port?`, `keyPath?`, `shell?`, or `hubAddress`, `agentName` | 201 Node |
| `GET /nodes/{name}` | | Node |
| `PATCH /nodes/{name}` | any of `label`, `role`, `ownership`, `account`, `host`, `user`, `port`, `keyPath`, `shell`; null clears `keyPath`, `role`, `account` | Node with `runningWork?` (`run-to-end`, `graceful-resume`, `stop`) |
| `GET /nodes/{name}/target` | | `nodeName`, `kind`, `role?`, `shell` (`posix`, `powershell`), then `host`, `port`, `user`, `keyPath?`, `sshOptions`, `sshArgs`, or `hubId`, `hubAddress`, `hubTokenFile`, `agentName`, `hubVariables?` (`key`, `credential`, `port`, `streamPorts`: the names of the variables in the hub's settings) |
| `POST /nodes/{name}/runs` | `account`, `command`, `shell?` (`powershell`, `wsl`, `linux`), `cwd?`, `env?`, `distro?` | `node`, `shell`, `exitCode?`, `signal?`, `stdout`, `stderr` (each the last 64 KiB), `stdoutCut`, `stderrCut` |
| `GET /nodes/{name}/file` | query `account`, `path` | the bytes, with `Content-Length` |
| `POST /nodes/{name}/file` | query `account`, `path`, `total`, `checksum` (sha256 hex); the bytes | `node`, `path`, `total`, `checksum` |

### agency/cards

A Demand is `id`, `serviceName`, `count`, `rank`, `pool?` (`key`, `cards`), `cards` (`nodeName`, `address?`,
`keyFile?`, `contextTokens?`), `state` (`waiting`, `granted`, `partly`, `lent`), `taken?`, `outranked`,
`reason?` (`code`, `text`), `waitedMs`, `leaseMs?`, `within?`, `workKey?`, `ref?`. A Placement is `id`,
`kind` (`place`, `remove`), `serviceName`, `nodeName`, `state` (`queued`, `running`, `done`, `failed`),
`lines`, `failure?`, `createdAt`, `endedAt?`.

| Route | Request | Answer |
|---|---|---|
| `GET /demands` | | Demands in the order asked |
| `POST /demands` | `serviceName`, `count?`, `within?`, `workKey?`, `ref?`, `rank?`, `pool?`, `leaseMs?`, `waitMs?` | 201 Demand granted, 202 waiting with `Retry-After` |
| `GET /demands/{id}` | query `waitMs?`, `watch?` | Demand |
| `DELETE /demands/{id}` | | 204 |
| `POST /placements` | `kind`, `serviceName`, `nodeName` | 201 Placement |
| `GET /placements/{id}` | | Placement; 404 once dropped |
| `GET /cluster` | | `master` (`version`, `startedAt`, `rulesFile`, `rulesLoadedAt?`, `rulesError?`, `readEveryMs`), `groups`, `nodes` (`name`, `role?`, `desktop`, `link`, `version?`, `rules?`, `occupants`, `cards`), `declared`, `tiers`, `services`, `placement?`, `demands`, `events` (`at`, `nodeName?`, `code`, `text`) |

### agency/card-declarations

No route. The fill's `settings.root` is an absolute directory on the machine of whoever fills `agency/cards`,
holding card declarations in that filler's own form. Only the declaration of the service named like the
filling one is read from it.

### receiver/room-holder

`room` is the chat id. The filler opens the route with `viewer` for `service:receiver` on its own object.

| Route | Request | Answer |
|---|---|---|
| `GET /room-holdings/{room}` | no key of a person | `rows`: how many of the filler's records name the room |

### receiver/hearing

A tool. It takes `path`, the absolute path of a saved voice file on the machine of the caller. Its structured
content is `transcript` (empty where the file held no speech), `language`, `device` (`cuda`, `cpu`) and
`duration?` (seconds, or null).

### receiver/speech

A Synthesis is `id`, `voiceName`, `text`, `spoken?`, `emotion`, `key?`, `askedBy?`, `state` (`waiting`,
`speaking`, `done`, `failed`, `stopped`), `wait?` (`on`, `node?`, `demandId?`, `since`), `waitingOn?`,
`failure?`, `durationMs?`, `soundAt?`, `timings?`, `createdAt`.

| Route | Request | Answer |
|---|---|---|
| `GET /events` | query `after?` or `Last-Event-ID`, `kinds?`, `limit?` with `Accept: application/json` | a stream or a page; each `id`, `kind`, `at`, `data`. Briefing kinds: `briefing.created`, `.sounding`, `.ended`, `.changed` carry the briefing, `briefings.stopped` carries `chatId?`, `kind?`, `briefingIds`. Live talk kinds: `briefing.heard` carries `briefing`, `phase` (`playing`, `paused`, `ended`), `placeMs`, `placedAt`; `live-talk.opened` and `.closed` carry `talk`, `account?`, `agents` |
| `GET /live-talks` | | `at`, `talks` (each `talk`, `account?`, `agents`), `lines` (the last `briefing.heard` of each line not ended); on the `events` facet |
| `GET /voices` | query `after?`, `limit?` | `name`, `language`, `checkpoint`, `engine`, `served`, `emotions`, `changedAt`, by name |
| `POST /syntheses` | `voiceName`, `text`, `spoken?`, `language?`, `emotion?`, `style?`, `seed?`, `key?`, `askedBy?` | 201 Synthesis, 200 the one `key` names |
| `GET /syntheses/{id}` | | Synthesis |
| `GET /syntheses/{id}/sound` | `Range?` once `done` | `audio/ogg`, growing while it is made |
