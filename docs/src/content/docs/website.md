---
title: Maintaining the documentation
---

Use stable Rust with Cargo and a linker, Node 24 LTS (current patch) or Node 26 and npm. From the workspace root run

```sh
npm --prefix docs ci
just docs
```

Open [the local site](http://localhost:4321/termyra/) or the address Astro prints. Markdown reloads during development. Restart after changing Rust or game content. Stop foreground servers with Ctrl+C. For a background server use `npm --prefix docs run dev -- stop` or `npm --prefix docs run preview -- stop`.

Build the full site and preview the Pagefind index with

```sh
just docs-build
npm --prefix docs run preview
```

Both just recipes run the same npm scripts used by Astro. No installation of the game, database, Docker or browser automation is needed. Run `just check` for repository links and the offline guides. Verify changed pages, search, links and anchors under the Pages base path in production preview.

## Write a guide

Write Markdown with a frontmatter title in [the public collection](https://github.com/sxmxc/termyra/tree/main/docs/src/content/docs). Use links such as `/termyra/first-adventure/`. Interface and playing articles use Starlight sidebar order. Other sections use [the sidebar configuration](https://github.com/sxmxc/termyra/blob/main/docs/astro.config.mjs). The home and installer pages use Astro for release information. Only reviewed public assets belong in [public](https://github.com/sxmxc/termyra/tree/main/docs/public). Keep engineering notes, design documents, raw dialogue and internal evidence outside the site and search index.

The [hosting articles](https://github.com/sxmxc/termyra/tree/main/docs/src/content/docs/hosting) also ship as plain Markdown. Give each file a lowercase, hyphenated name and just two frontmatter lines, title followed by slug matching the filename without its extension. Use ordinary Markdown and link to other hosting articles or external sites. [Server packaging](https://github.com/sxmxc/termyra/blob/main/scripts/lib/operator-docs.mjs) turns titles into headings and site links into local filenames, preserving deployment.md and pki.md. See the [operator index](/termyra/self-hosting/).

## Add a Game Wiki article

Use one page per subject in [characters](/termyra/characters/), [world](/termyra/world/) or [quests](/termyra/quests/). Check the dialogue, including conditional replies, against [narrative design](https://github.com/sxmxc/termyra/blob/main/docs/design/narrative/README.md) and playable routes. Attribute uncertain accounts. Distinguish a place mentioned by a traveller from a place a player can visit.

Link the article from its subject index and from related people, places or objects. Link back in context. Keep existing slugs and useful headings stable. Reserve sidebar entries for browsing. Check links from the [wiki home](/termyra/reference/) through to individual pages.

Keep ordinary geography, appearance, culture, work, relationships and public history readable. Check the site against the [atlas](https://github.com/sxmxc/termyra/blob/main/docs/design/narrative/atlas.md), the [campaign routes](https://github.com/sxmxc/termyra/blob/main/docs/design/narrative/routes.md) and existing art. Explain what a visitor sees and which approaches connect. Keep writer directions out of the article.

Use a neutral title and one labelled disclosure for an article devoted to a major discovery. In a longer walkthrough, group solutions, hidden identities, betrayals, deaths, consequential choices and endings by stage. Check filenames, metadata, search excerpts, incoming links and sidebar labels for leaks. Leave blank lines around the inner Markdown.

```html
<details data-pagefind-ignore>
<summary>Spoilers — An Empty Chair, supper</summary>

Describe this stage here.

</details>
```

In production preview check that each section starts closed and opens by keyboard, click and touch. Search for a distinctive hidden phrase and a visible one. Check previews and the table of contents in both themes.

### Article layout

Keep the lead readable on its own. For a subject with useful public facts, put one labelled definition list before it. Use ordinary HTML links inside the block. The [shared stylesheet](https://github.com/sxmxc/termyra/blob/main/docs/src/styles/custom.css) floats the box only when the article has room. Tables and disclosures start below it.

```html
<aside class="infobox" aria-labelledby="subject">
  <strong id="subject">Edric Vale</strong>
  <dl>
    <dt>Occupation</dt><dd>Innkeeper</dd>
    <dt>Location</dt><dd><a href="/termyra/world/tin-bell/">The Tin Bell</a></dd>
  </dl>
</aside>
```

- Keep biography in prose. Quote verified dialogue in a `<blockquote>` with a `<footer>` for the speaker and occasion.
- Use numbered steps for sequences and narrow tables for alternatives. Right-align quantities with `---:`. Keep the whole table inside the disclosure when choices reveal outcomes.
- Write keys as `<kbd>Enter</kbd>` and typed commands as code. Use Starlight caution or danger asides for lasting consequences. In offline hosting articles use a Markdown quote starting with a bold warning instead.

## Update the reference

Author [game data](/termyra/authoring/) once. Run `npm --prefix docs run reference` to regenerate only the reference. The [Rust example](https://github.com/sxmxc/termyra/blob/main/crates/content/examples/reference/main.rs) loads the creation and play catalogues, resolves recommended characters, and uses the same progression, mastery and trade calculations as the game. Catalogue entries automatically get pages. Add contextual links when a new entry belongs in a story. For a new kind, select public fields explicitly in the example, link its index and check representative values against the game. Keep general explanations in [rules](/termyra/reference/rules/).

The generator owns only docs/src/content/docs/generated. It replaces marked files there, rejects unexpected files and supplies stable reference slugs in frontmatter. Keep generated Markdown, docs/node_modules, docs/.astro and docs/dist out of Git.

For editorial context on an individual entry, mirror its public path after `reference/` under [notes](https://github.com/sxmxc/termyra/tree/main/docs/notes) with a Markdown file and no frontmatter. For example, [travel-lute.md](https://github.com/sxmxc/termyra/blob/main/docs/notes/equipment/travel-lute.md) appears above the catalogue properties at `/termyra/reference/equipment/travel-lute/`. Leave prices, requirements, effects and loot relationships to Rust. Regenerate after changing notes and review the combined page.

## Replace an illustration

1. Follow the [connected journey prerequisites](/termyra/development/testing/). Use `just verify review` for artifacts/review/journey or `just verify people` for artifacts/review/people. Use disposable services, accounts and characters only. Keep the full galleries local.
2. For a missing state, use a private temporary checkout and pause the connected journey in [characters.py](https://github.com/sxmxc/termyra/blob/main/tests/e2e/system/characters.py) or [people.py](https://github.com/sxmxc/termyra/blob/main/tests/e2e/system/people.py) at that step. Capture the browser with Playwright’s page screenshot at 1280 × 720 or use the native PTY capture and [terminal HTML](https://github.com/sxmxc/termyra/blob/main/tests/support/gallery.py). Keep the default dark palette, consistent monospace text and a readable terminal size. Let the harness clean up.
3. Crop account headers, test names, diagnostics and unrelated panels. Reject frames with private text or campaign revelations. For diagrams add a dark margin, numbered cyan circles and fine leaders ending beside the relevant control. Flatten the overlay with the original pixels into a lossless WebP under docs/public/screens. Reuse one image where the clients agree.
4. Link the image to itself with descriptive alt text. Add an italic caption and an ordinary numbered list as in the [Tavern guide](/termyra/interface/tavern/). Inspect the rendered page in both themes at desktop and phone widths. Open the full image and match every number to the legend. Commit only the selected assets and articles.

## Dependencies

Commit package-lock.json with dependency updates. Run `npm --prefix docs ls --all`, `npm --prefix docs audit` and the full build after a clean install. SVGO 4.1.0 requests css-select 6 (domutils 3) and css-what 7. Its scoped overrides pair css-select 7 with css-what 8 so npm resolves patched domutils 4. Remove the pins when SVGO supports the patched tree directly. Check SVG style selection as well as the site build when updating them.

## Check links and search

1. Run `just check` to check repository links, anchors, recipe names and the offline operator links. A generated destination needs a full build.
2. Run `just docs-build` and preview the site under `/termyra/`. Start at the home page, follow the sidebar and then a link inside the article. Check the destination heading. Try a narrow viewport and keyboard navigation.
3. Search for a phrase a reader would use. Open the first few matches and check whether their excerpts lead to the answer. If an incidental mention outranks the guide, make the title and opening more specific.
4. Test hidden material separately. Search for a distinctive phrase from a closed disclosure. It should be absent even if the surrounding page is easy to find.

## Check the output

Wait for `just docs-build` to finish before copying docs/dist. The last step checks Pagefind and both sitemap files. If Astro stops during indexing, run `npm --prefix docs exec -- pagefind --version` on the build host. A native binary can terminate before Astro reports an error. Use a compatible build host or point `PAGEFIND_BINARY_PATH` at a compatible executable for the locked version. Rebuild and test a search before distributing the result.

## Publication

GitHub Actions publishes the documentation to GitHub Pages. The Pages workflow runs on matching pushes to main, manual dispatch and qualifying client releases. Build locally before submitting a pull request. Local previews use the client Cargo manifest through the shared version helper, without network checks. Pages checks stable native releases for both installers and prefers the source version, then the most recently published verified pair. Without a verified pair it links to Releases. Successful client tag builds refresh Pages from main automatically. The [project site](/termyra/) follows main independently of application releases. Each server archive retains the operator instructions from its own revision.
