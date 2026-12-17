# portfolio

The Leptos and Axum photography site behind daveyhughes.com. The README says what it
does; `docs/development.md` covers setup, the directory layout, testing and how changes
reach `main`.

## Commands

- `cargo leptos watch`: build and serve with live reload (addresses in `Cargo.toml`)
- `cargo leptos build`: build the project and check for errors
- `cargo leptos test`: unit tests under both the `ssr` and `hydrate` feature sets
- `cargo ci`: fmt, clippy and those tests, as CI's `rust` and `hydrate` jobs run them, and
  the commit-message script's tests (CI's `scripts` job; skipped without `node`);
  `cargo ci --release` adds the release build, fixture generation and bundle-size budget

When `cargo ci` and `cargo leptos test` disagree, trust `cargo ci` (why: "Testing" in
`docs/development.md`).

The Playwright end-to-end suite needs a fixture gallery and a release server. Run it with
the recipe under "Testing" in `docs/development.md`, not either shortcut below:
- `cargo leptos end-to-end` reports failure even when every test passes (cargo-leptos
  0.3.7 panics on teardown).
- Without `IMAGE_CACHE_DIR`, the server prunes `public/cache` of every entry the fixtures
  don't account for.

## CI and pull requests

- `.forgejo/workflows/ci.yml` runs `rust`, `hydrate`, `release-checks` and `scripts` on
  every PR; those four and `pr-title / check` are required on `main`. `advisories`
  (cargo-deny) has a `paths:` filter on PRs, so it isn't required. To accept an
  advisory, follow the comment at the top of `.forgejo/workflows/advisories.yml`.
- Rebase onto `main` before merging: branch protection blocks a branch that is behind it.
- Title a PR `type(scope): summary` (scope optional), as in `git log` (`feat`, `fix`,
  `build`, `ci`, `docs`, `test`, `refactor`; the scope is the area, such as `images` or
  `open-source`). The `pr-title` check fails a title too long for the squash subject.
- The description becomes the squashed commit's body on `main`, so keep it short: what
  changes and why, and the decisions worth keeping. Review notes go in PR comments.
- A push to `main` builds and pushes the Docker image (`ci / docker`), so treat a merge
  as a release.

## Conventions

- Fix clippy findings rather than silence them. A suppression is
  `#[expect(lint, reason = "...")]`, never `#[allow]`; `[lints.clippy]` in `Cargo.toml`
  holds only crate-wide exceptions, each with its reason.
- A code comment may point at a section of a doc in `docs/`.
- Rendered HTML is cached in memory by URL for a short time (`build_html_cache` in
  `src/main.rs`). When checking a change with `curl`, add a unique query string.

## README and docs

- `README.md` is the project page for someone arriving at the repository: what the site
  does, how it's built, a list of the docs, and the license. Detail goes in `docs/`.
- `docs/` holds `content.md` (photos and the TOML files), `deployment.md`,
  `development.md` and `contributing.md`. Each links back to the README near the top,
  and the README's "Docs" list has a line for each. `end2end/README.md` and
  `scripts/perf/README.md` cover their own directories.
- Images for the README and docs aren't committed: the site serves them under
  `/readme/portfolio/` and they're linked by absolute URL (see "README images" in
  `docs/content.md`).
- A change that alters behaviour, a command, an environment variable or the layout updates
  the README or doc that describes it in the same PR. A new `src/` module gets a line
  in the layout tree in `docs/development.md`. A new doc goes in
  `docs/` with a line in the README's list, never in a new top-level file.
- Write docs as plain prose: no badges or sales copy, and every claim backed by the code.
- Ask the maintainer before changing `docs/contributing.md` or `LICENSE.md`.
