---
"@neralabs/rerail-pack-next": minor
---

Needs Rerail 0.2.3 or newer: its App Router rules written in .rerail give dimensions, and redirect-in-try resolves imports through the tsconfig's `paths`, which older Rerail does not read.

Adds rules for redirects swallowed by catch blocks and revalidation paths that name no page. Rules below the measurement bar, auth checks and middleware placement among them, stay outside the published pack.
