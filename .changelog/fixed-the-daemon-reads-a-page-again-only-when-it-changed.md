Recording a hook event no longer clears the daemon's database cache. Its checks, dashboard and status line can reuse pages still in memory instead of reading them again from `rerail.sqlite`.
