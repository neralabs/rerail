---
"@neralabs/rerail-pack-django": patch
---

Now ships the rules of the retired Django REST framework pack (`drf`), under the same rule ids, so each rule's settings and history carry over. They stay silent in a project that does not use DRF. `rerail packs update` removes the `drf` pack.
