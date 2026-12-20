---
title: Maintaining the documentation
---
Use a current Node 24 LTS patch or Node 26 and npm. The locked Astro release requires Node 22.23.4 or newer. From the repository root run the following commands.

```sh
npm --prefix docs ci
just docs
```

Open [the local site](http://localhost:4321/termyra/) or use the address printed if that port is busy. Markdown reloads during development. Restart after editing external JSON. Stop foreground servers with Ctrl+C. If Astro reports a background server, use `npm --prefix docs run dev -- stop` or `npm --prefix docs run preview -- stop`. To test Pagefind, build and preview the production output.

```sh
just docs-build
npm --prefix docs run preview
```

## What gets published

Write ordinary pages in `docs/src/content/docs`. The guides listed in `docs/src/lib/guides.mjs` and imported by the guide route retain their repository paths. This keeps operator Markdown readable in server archives. Update both lists and the workflow inputs if adding an external guide. Only publish reviewed assets in `docs/public`. Keep design originals, test evidence and internal notes outside both directories. Repository files are still public.

The reference route reads the current creation manifest and play release during the build. A signature and each numbered skill have permanent class-relative URLs, so renaming an ability preserves links. Extend the relevant presentation module under `docs/src/lib` for new data shapes. Keep engine explanations, including conditions, in sync with Rust. Check an affected page and search result in preview. Commit the lockfile with dependency changes. Leave `docs/node_modules`, `docs/.astro` and `docs/dist` to npm and Astro.

## Publication

GitHub Actions publishes the documentation to GitHub Pages. Pull requests only build. Local previews use the client Cargo manifest through the shared version helper, without network checks. Pages checks stable native releases for both installers and prefers the source version, then the most recently published verified pair. Without a verified pair it links to Releases. Successful client tag builds refresh Pages from main automatically. The [project site](https://sxmxc.github.io/termyra/) follows main independently of application releases.

For a future custom domain, verify ownership with GitHub, set the Pages custom domain to `docs.termyra.voidmoose.net` and point its DNS CNAME to `sxmxc.github.io`. Set Astro’s site to `https://docs.termyra.voidmoose.net` and base to the empty string in the configuration so guide links start at the root. Update public links, rebuild, verify search and direct links, then enforce HTTPS when the certificate is ready.
