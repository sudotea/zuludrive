# Development

## Setup

You need Rust (stable) and [Bun](https://bun.sh).

```sh
bun install
```

Run the server and the web app in two terminals:

```sh
cd server && cargo run -- serve
```

```sh
bun run dev
```

The Vite dev server on port 5173 sends `/api` to `localhost:8080`.

## Checks

```sh
bun run check
cd server && cargo test
```

After changing the API, run `bun run gen:api`. It regenerates `src/lib/api/generated` from the server, and a server test fails when those files are out of date.

## Database changes

Every schema change needs a migration in both `server/migrations/sqlite` and `server/migrations/postgres`. Queries use numbered parameters (`$1`, `$2`) and SQL that works on both databases.

## Code rules

- No code comments and no emojis in code or docs
- Clear, readable names; files stay short and organized
- Commit messages are a single short subject line

Pull requests are checked for comments and emojis by the code rules workflow.

## Continuous integration

| Workflow | When | What |
| --- | --- | --- |
| `ci.yml` | Pushes to `main` and pull requests | Type checks and builds the web app; checks, tests and lints the server; starts the server on PostgreSQL |
| `code-rules.yml` | Pull requests | Rejects code comments and emojis in changed lines |
| `docs.yml` | Pushes to `main` and pull requests that change the docs | Builds this site and publishes it to GitHub Pages |
| `docker-publish.yml` | Pushes to `main`, tags and releases | Builds the image for amd64 and arm64 and publishes it to the GitHub container registry |
| `release.yml` | Tags starting with `v` | Builds Linux server packages for x86_64 and aarch64 and drafts a release |

## Documentation

The site is built with MkDocs and the Material theme:

```sh
pip install -r docs/requirements.txt
bun run docs
```

`bun run docs:build` builds the site into `site/` and fails on broken links.
