/* 🧊 CUBE: home-route | 📅 2026-12-21 | 🎯 pure path → page descriptor with classic RadioFlow titles */
import { cleanStationName, shortenCountryName } from './cube-format.js';

export function parseRoute(path) {
  if (path === '/favorites') return { kind: 'favorites' };
  if (path.startsWith('/genre/top-vote')) return { kind: 'home', mode: 'top', title: 'Top Stations' };
  if (path.startsWith('/genre/trending')) return { kind: 'home', mode: 'trending', title: 'Trending' };
  if (path.startsWith('/genre/')) {
    const name = decodeURIComponent(path.slice('/genre/'.length));
    return { kind: 'home', mode: 'default', tag: name, title: cleanStationName(name) };
  }
  if (path.startsWith('/country/')) {
    const name = decodeURIComponent(path.slice('/country/'.length));
    return { kind: 'home', mode: 'default', country: name, title: shortenCountryName(name) };
  }
  if (path === '/' || path === '/guide') return { kind: 'home', mode: 'default', title: 'All Stations' };
  return { kind: 'notfound' };
}
