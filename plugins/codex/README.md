# Rerail for Codex

[Rerail](https://github.com/neralabs/rerail) checks the code your coding agent writes against your repository's rules while it works, and steers it back in the same session when it breaks one.

This plugin installs Rerail. It holds one skill, `install`, and no hooks, MCP server, scripts or binaries.

## Install

In Codex (the CLI or the desktop app), in the repository you want Rerail in, ask Codex to install Rerail; the plugin also offers its `install` skill as its setup step. You need Node.js 24 or later and Git. The skill runs Rerail's own installer, pinned to one version. In PowerShell on Windows (Windows PowerShell or PowerShell 7), it runs:

```powershell
npx.cmd --yes @neralabs/rerail@0.2.7 setup --relay --powershell
```

In a POSIX shell, including Git Bash on Windows, it runs:

```sh
npx --yes @neralabs/rerail@0.2.7 setup --relay
```

Set-up asks you each of its questions in the session and changes nothing in a repository before you say yes. Afterwards, Codex asks you once to trust the hooks set-up wrote, with `/hooks`. In ChatGPT chat the skill can't run a terminal, so it gives you the command to run yourself.

[Installing Rerail](https://github.com/neralabs/rerail/blob/main/docs/installation.md) lists what set-up writes and how to update or remove Rerail, [Privacy](https://github.com/neralabs/rerail/blob/main/docs/privacy.md) every network request, and [Troubleshooting](https://github.com/neralabs/rerail/blob/main/docs/troubleshooting.md) what to do when set-up fails. Removing this plugin does not uninstall Rerail; `rerail install --remove` does.

## License

Apache-2.0. Source, issues and security reports: [neralabs/rerail](https://github.com/neralabs/rerail).
