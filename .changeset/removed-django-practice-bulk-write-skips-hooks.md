---
"@neralabs/rerail-pack-django": patch
---

`django-practice-bulk-write-skips-hooks`: no longer shipped. On apps it was not built on, 21 of 30 matches were real: it also reported writes that already do the hook's work and models whose hooks only act on creation.
