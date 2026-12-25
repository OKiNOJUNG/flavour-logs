// Flavour Logs PWA Service Worker v2.8.0 — Offline-first App Shell (Strict Firebase API Bypass)
const CACHE_NAME = 'flavour-logs-pwa-v2.8.0';
const CORE_ASSETS = [
  './index.html',
  './manifest.webmanifest',
  './archify-diagram.html',
  './vendor/gsap.min.js',
  './rust-core/pkg/flavour_core_bg.wasm'
];

self.addEventListener('install', (event) => {
  event.waitUntil(
    caches.open(CACHE_NAME)
      .then((cache) => Promise.allSettled(CORE_ASSETS.map((u) => cache.add(u))))
      .then(() => self.skipWaiting())
  );
});

self.addEventListener('activate', (event) => {
  event.waitUntil(
    caches.keys()
      .then((keys) => Promise.all(keys.filter((k) => k !== CACHE_NAME).map((k) => caches.delete(k))))
      .then(() => self.clients.claim())
  );
});

self.addEventListener('fetch', (event) => {
  const req = event.request;
  if (req.method !== 'GET') return;

  const url = new URL(req.url);
  // CRITICAL: Never cache Firebase Auth, Firestore APIs, or runtime firebase-config.js
  if (
    url.pathname.endsWith('/firebase-config.js') ||
    /(googleapis\.com|firebaseio\.com|firebaseapp\.com|securetoken\.google\.com|identitytoolkit\.googleapis\.com)$/i.test(url.hostname)
  ) {
    return;
  }

  // Network-first for HTML documents
  if (req.mode === 'navigate' || req.destination === 'document') {
    event.respondWith(
      fetch(req)
        .then((res) => {
          if (res && res.status === 200) {
            const clone = res.clone();
            caches.open(CACHE_NAME).then((cache) => cache.put(req, clone));
          }
          return res;
        })
        .catch(() => caches.match(req).then((r) => r || caches.match('./index.html')))
    );
    return;
  }

  // Stale-while-revalidate for static assets (WASM, icons, fonts, CDN libs)
  event.respondWith(
    caches.match(req).then((cached) => {
      const networkFetch = fetch(req)
        .then((res) => {
          if (res && res.status === 200) {
            const clone = res.clone();
            caches.open(CACHE_NAME).then((cache) => cache.put(req, clone));
          }
          return res;
        })
        .catch(() => cached);
      return cached || networkFetch;
    })
  );
});
