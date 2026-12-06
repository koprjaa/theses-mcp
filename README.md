# theses-mcp

Search Czech university theses and retrieve document links for MCP clients.

[![CI](https://github.com/koprjaa/theses-mcp/actions/workflows/ci.yml/badge.svg)](https://github.com/koprjaa/theses-mcp/actions/workflows/ci.yml)
[![License: AGPL-3.0](https://img.shields.io/badge/license-AGPL--3.0-blue.svg)](LICENSE)

## What it does

- Searches thesis metadata and full texts on theses.cz.
- Reads titles, abstracts, keywords, and defense information.
- Finds thesis files, attachments, and reviewer reports on theses.cz or school repositories.
- Supports your own authenticated sessions through `login`, `use_cookie`, and `whoami`.

## Install

Install a current stable Rust toolchain, then:

```bash
cargo install --git https://github.com/koprjaa/theses-mcp
```

This puts `theses-mcp` in `~/.cargo/bin`. Add this entry to your MCP client's `mcpServers` configuration:

```json
{
  "theses": {
    "command": "theses-mcp"
  }
}
```

No environment variables are required for public access.

## Use

Ask your MCP client to call these tools:

```text
search(query="midjourney AND autorství", limit=10)
detail(id_or_url="pl09jx")
fulltext(id_or_url="7lfo74")
```

Use a record's code or URL for `detail` and `fulltext`. Search accepts `AND`, `OR`, and quoted phrases. Your client exposes the remaining tool parameters.

`fulltext` returns file links, not extracted text. Check its `files` and `note` fields for availability. Some repositories require login or show a CAPTCHA.

Call `login` with the repository host to sign in with your own account. It opens a Chromium-family browser (Chrome, Edge, Brave, Vivaldi, Opera or Chromium) with its own profile in `~/.theses-mcp/browser` and reads back only the cookies of that host. On Windows it uses your default browser if that is a Chromium build; on macOS and Linux it uses the first Chromium-family browser it finds. With `attach=true` it uses a browser already running with `--remote-debugging-port`. Firefox and Safari can't be driven, so copy a cookie from their developer tools and pass it to `use_cookie`.

Sessions persist in `~/.theses-mcp/cookies.json`; delete that file to forget them. Files saved by the earlier Python version still work.

## License

[AGPL-3.0-or-later](LICENSE)
