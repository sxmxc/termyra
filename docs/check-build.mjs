// A terminated Pagefind child can let Astro exit successfully before its
// remaining hooks run. Check the actual publish directory in local and CI builds.
import { statSync } from 'node:fs';

for (const file of ['pagefind/pagefind.js', 'pagefind/pagefind-entry.json', 'sitemap-index.xml', 'sitemap-0.xml']) {
  const output = new URL('./dist/' + file, import.meta.url);
  const info = statSync(output, { throwIfNoEntry: false });
  if (!info?.isFile() || !info.size) {
    throw new Error(`Incomplete site, missing ${file}. Check the Pagefind binary with npm exec -- pagefind --version in docs.`);
  }
}
