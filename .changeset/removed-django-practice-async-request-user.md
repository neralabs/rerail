---
"@neralabs/rerail-pack-django": patch
---

`django-practice-async-request-user`: no longer shipped. On apps it was not built on it reported FastAPI and Starlette handlers, whose `request.user` is already loaded, as Django views.
