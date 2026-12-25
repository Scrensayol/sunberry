// The browser's side of sealed.rs. Written out because browsers keep their own crypto to
// https pages and localhost, and this page is mostly opened at http://<some machine>:3000.
"use strict";
const Sealed = (() => {
  const K = new Uint32Array(64), START = new Uint32Array(8);
  // the first bits after the point of the square and cube roots of the first primes, in whole
  // numbers: browsers don't have to agree on the last digits of Math.cbrt
  const root = (n, power) => {
    const target = BigInt(n) << BigInt(32 * power);
    let low = 0n, high = 1n << 40n;
    while (high - low > 1n) { const mid = (low + high) >> 1n; if (mid ** BigInt(power) <= target) low = mid; else high = mid; }
    return Number(low & 0xffffffffn);
  };
  for (let n = 2, found = 0; found < 64; n++) {
    let prime = true;
    for (let d = 2; d * d <= n; d++) if (n % d === 0) { prime = false; break; }
    if (!prime) continue;
    if (found < 8) START[found] = root(n, 2);
    K[found++] = root(n, 3);
  }

  function sha256(bytes) {
    const h = START.slice(), w = new Uint32Array(64), length = bytes.length;
    const padded = new Uint8Array(((length + 72) >>> 6) << 6), view = new DataView(padded.buffer);
    padded.set(bytes); padded[length] = 0x80;
    view.setUint32(padded.length - 8, Math.floor(length / 536870912)); view.setUint32(padded.length - 4, length << 3);
    for (let at = 0; at < padded.length; at += 64) {
      for (let i = 0; i < 16; i++) w[i] = view.getUint32(at + i * 4);
      for (let i = 16; i < 64; i++) {
        const x = w[i - 15], y = w[i - 2];
        w[i] = w[i - 16] + w[i - 7] + ((x >>> 7 | x << 25) ^ (x >>> 18 | x << 14) ^ x >>> 3) + ((y >>> 17 | y << 15) ^ (y >>> 19 | y << 13) ^ y >>> 10);
      }
      let [a, b, c, d, e, f, g, j] = h;
      for (let i = 0; i < 64; i++) {
        const t = j + ((e >>> 6 | e << 26) ^ (e >>> 11 | e << 21) ^ (e >>> 25 | e << 7)) + (e & f ^ ~e & g) + K[i] + w[i] | 0;
        const u = ((a >>> 2 | a << 30) ^ (a >>> 13 | a << 19) ^ (a >>> 22 | a << 10)) + (a & b ^ a & c ^ b & c) | 0;
        j = g; g = f; f = e; e = d + t | 0; d = c; c = b; b = a; a = t + u | 0;
      }
      h[0] += a; h[1] += b; h[2] += c; h[3] += d; h[4] += e; h[5] += f; h[6] += g; h[7] += j;
    }
    const out = new Uint8Array(32), o = new DataView(out.buffer);
    h.forEach((x, i) => o.setUint32(i * 4, x));
    return out;
  }

  function join(...parts) {
    const out = new Uint8Array(parts.reduce((n, p) => n + p.length, 0));
    let at = 0;
    for (const p of parts) { out.set(p, at); at += p.length; }
    return out;
  }

  function hmac(key, ...parts) {
    const block = new Uint8Array(64);
    block.set(key.length > 64 ? sha256(key) : key);
    return sha256(join(block.map((b) => b ^ 0x5c), sha256(join(block.map((b) => b ^ 0x36), ...parts))));
  }

  // encrypts and decrypts, in place; a key is only used for one message, so the nonce is zero
  function chacha(key, data) {
    const s = new Uint32Array(16), k = new DataView(key.buffer, key.byteOffset), x = new Uint32Array(16), block = new Uint8Array(64), out = new DataView(block.buffer);
    s.set([0x61707865, 0x3320646e, 0x79622d32, 0x6b206574]);
    for (let i = 0; i < 8; i++) s[4 + i] = k.getUint32(i * 4, true);
    const quarter = (a, b, c, d) => {
      let t;
      x[a] += x[b]; t = x[d] ^ x[a]; x[d] = t << 16 | t >>> 16;
      x[c] += x[d]; t = x[b] ^ x[c]; x[b] = t << 12 | t >>> 20;
      x[a] += x[b]; t = x[d] ^ x[a]; x[d] = t << 8 | t >>> 24;
      x[c] += x[d]; t = x[b] ^ x[c]; x[b] = t << 7 | t >>> 25;
    };
    for (let at = 0; at < data.length; at += 64, s[12]++) {
      x.set(s);
      for (let i = 0; i < 10; i++) {
        quarter(0, 4, 8, 12); quarter(1, 5, 9, 13); quarter(2, 6, 10, 14); quarter(3, 7, 11, 15);
        quarter(0, 5, 10, 15); quarter(1, 6, 11, 12); quarter(2, 7, 8, 13); quarter(3, 4, 9, 14);
      }
      for (let i = 0; i < 16; i++) out.setUint32(i * 4, x[i] + s[i], true);
      const n = Math.min(64, data.length - at);
      for (let i = 0; i < n; i++) data[at + i] ^= block[i];
    }
    return data;
  }

  const utf8 = new TextEncoder();
  const derive = (key, way, what, ...salts) => hmac(key, utf8.encode("sunberry 1 " + way + " " + what), ...salts);

  function base64(bytes) {
    let text = "";
    for (let at = 0; at < bytes.length; at += 24576) text += String.fromCharCode.apply(null, bytes.subarray(at, at + 24576));
    return btoa(text);
  }
  const unbase64 = (text) => Uint8Array.from(atob(text.trim()), (c) => c.charCodeAt(0));

  // which key a message is under
  const id = (key) => sha256(join(utf8.encode("sunberry 1 key"), key)).slice(0, 8);

  // Agrees on a key for this session, the browser's side of session.rs. "apiKey" is the one to sign in with, or null
  function agree(publicKey, apiKey) {
    const { cipherText, sharedSecret } = MlKem.encapsulate(publicKey), which = apiKey ? id(apiKey) : new Uint8Array(8);
    const said = sha256(join(publicKey, cipherText, which));
    const key = hmac(apiKey || new Uint8Array(32), utf8.encode("sunberry 1 session"), sharedSecret, said);
    return { key, head: join(sha256(publicKey).slice(0, 8), cipherText, which) };
  }
  function enter(agreed, text) {
    const sent = request(agreed.key, text);
    return { salt: sent.salt, body: base64(join(agreed.head, unbase64(sent.body))) };
  }

  // "sb1_..." as made by "sunberry key", or null
  function parse(text) {
    text = text.trim();
    if (!/^sb1_[\w-]{43}$/.test(text)) return null;
    return unbase64(text.slice(4).replace(/-/g, "+").replace(/_/g, "/") + "=");
  }

  function request(key, text) {
    const head = new Uint8Array(33), view = new DataView(head.buffer), time = Math.floor(Date.now() / 1000);
    head[0] = 1; head.set(id(key), 1); view.setUint32(9, time >>> 0, true); view.setUint32(13, Math.floor(time / 4294967296), true);
    const salt = crypto.getRandomValues(new Uint8Array(16));
    head.set(salt, 17);
    const message = join(head, chacha(derive(key, "request", "encrypt", salt), Uint8Array.from(text)));
    return { salt, body: base64(join(message, hmac(derive(key, "request", "sign", salt), message))) };
  }

  // null when it isn't the server's answer to this request
  function open(key, asked, body) {
    let sealed;
    try { sealed = unbase64(body); } catch { return null; }
    if (sealed.length < 49 || sealed[0] !== 1) return null;
    const end = sealed.length - 32, salt = sealed.subarray(1, 17), message = sealed.subarray(0, end);
    const tag = hmac(derive(key, "answer", "sign", asked, salt), message);
    let different = 0;
    for (let i = 0; i < 32; i++) different |= tag[i] ^ sealed[end + i];
    return different ? null : chacha(derive(key, "answer", "encrypt", asked, salt), sealed.slice(17, end));
  }

  return { parse, request, open, agree, enter, base64, unbase64, join, sha256, hmac };
})();
if (typeof module !== "undefined") module.exports = Sealed;
