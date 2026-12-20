import { fileURLToPath } from 'node:url';
import { version } from '../../../scripts/lib/versions.mjs';

export const sourceClient = version('client', fileURLToPath(new URL('../../../', import.meta.url)));

export function availableClient(releases) {
  const verified = releases.filter(release =>
    /^termyra-client-v\d+\.\d+\.\d+$/.test(release.tag_name) &&
    !release.draft && !release.prerelease && release.published_at &&
    ['sh', 'ps1'].every(ext => release.assets.some(asset =>
      asset.name === 'termyra-client-installer.' + ext && asset.state === 'uploaded' && asset.size > 0
    ))
  );
  const match = verified.find(r => r.tag_name === 'termyra-client-v' + sourceClient)
    ?? verified.sort((a, b) => b.published_at.localeCompare(a.published_at))[0];
  return match?.tag_name.slice('termyra-client-v'.length);
}
