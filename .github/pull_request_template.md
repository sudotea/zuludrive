## What

## Why

## Testing

## Checklist

- [ ] Targets the `main` branch
- [ ] No code comments and no emojis in code or docs
- [ ] Clear, readable names; files stay short and organized
- [ ] Commit messages are a single short subject line
- [ ] `bun run check` passes
- [ ] `cargo test` passes in `server`
- [ ] `bun run gen:api` run if the API changed
- [ ] README and `docs/pages` updated if behaviour changed
- [ ] `mkdocs build --strict --config-file docs/mkdocs.yml` passes if the docs changed
