# Security Policy

- Never commit `.env`, provider API keys, GitHub/Vercel tokens, or cookies.
  `.env.example` documents names only.
- Client code must never receive provider keys. AI calls go through the Rust
  server and `RF_AI_API_KEY` stays in the server environment.
- Relay URLs are HMAC-SHA256 signed. The relay blocks private/loopback/link-local/
  metadata IPs, credentials in URLs, non-HTTP schemes, non-audio content types and
  redirects; TLS verification is always on.
- Report vulnerabilities privately to the repository owner before public disclosure.
- Tokens pasted into chat/logs should be revoked immediately and replaced with
  fine-grained credentials.
