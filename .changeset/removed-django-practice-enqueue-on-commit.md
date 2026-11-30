---
"@neralabs/rerail-pack-django": patch
---

`django-practice-enqueue-on-commit`: no longer shipped. On apps it was not built on, it reported tasks queued inside a transaction on purpose, so a failure to queue rolls the write back.
