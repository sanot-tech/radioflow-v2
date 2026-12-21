/* 🧊 CUBE: home-route | 📅 2026-12-21 | 🎯 pure path → page descriptor for the explorer and 404 */
import { cleanStationName, shortenCountryName } from './cube-format.js';

export function parseRoute(path) {
  if (path === '/favorites') return { kind: 'favorites' };
  if (path.startsWith('/genre/top-vote')) return { kind: 'home', mode: 'top', title: 'Top voted stations', sub: 'Most loved stations from the live catalogue.' };
  if (path.startsWith('/genre/trending')) return { kind: 'home', mode: 'trending', title: 'Trending now', sub: 'Stations with the hottest click trend right now.' };
  if (path.startsWith('/genre/')) {
    const name = decodeURIComponent(path.slice('/genre/'.length));
    return { kind: 'home', mode: 'default', tag: name, title: `Genre: ${cleanStationName(name)}`, sub: 'Filtered by genre tag. Search inside or clear the filter.' };
  }
  if (path.startsWith('/country/')) {
    const name = decodeURIComponent(path.slice('/country/'.length));
    return { kind: 'home', mode: 'default', country: name, title: `Country: ${shortenCountryName(name)}`, sub: 'Stations broadcasting from this country.' };
  }
  if (path === '/' || path === '/guide') return { kind: 'home', mode: 'default', title: 'Explore radio', sub: 'Live stations from around the world. Every filter, favorite and sound tweak stays in your browser.' };
  return { kind: 'notfound' };
}
