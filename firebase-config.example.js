// Copy to firebase-config.js (gitignored) OR inject via GitHub Actions Secret FIREBASE_WEB_CONFIG_JSON
// NEVER commit real API keys into a public GitHub repository.
window.FLAVOUR_FIREBASE_CONFIG = {
  apiKey: "REPLACE_WITH_RESTRICTED_WEB_API_KEY",
  authDomain: "flavour-logs.firebaseapp.com",
  projectId: "flavour-logs",
  storageBucket: "flavour-logs.firebasestorage.app",
  messagingSenderId: "000000000000",
  appId: "1:000000000000:web:replace_me"
};
