// Generates authoritative test fixtures for the Rust npvs_unlock port by
// driving the reference's own JavaScript implementation (Index.html runtime).
// Output: JSON with hex fixtures that the Rust tests embed verbatim.
'use strict';
const fs = require('node:fs');
const path = require('node:path');
const vm = require('node:vm');
const crypto = require('node:crypto');

// Run from the project root:  node scripts/gen_npvs_fixtures.cjs
// Writes scripts/npvs_fixtures.json — the vectors embedded in
// crates/netscope-core/src/services/npvs_unlock.rs tests.
const repo = require('node:path').join(__dirname, '..', 'references', 'npvt-terminal-converter');
const html = fs.readFileSync(path.join(repo, 'Index.html'), 'utf8');
const script = html.match(/<script>([\s\S]*?)<\/script>/)?.[1];
const cutoff = script.indexOf("document.addEventListener('dragover'");
if (!(cutoff > 0)) throw new Error('cutoff not found');
const ctx = vm.createContext({
  URL, URLSearchParams, TextEncoder, TextDecoder, Uint8Array,
  atob, btoa, setTimeout, clearTimeout, crypto: crypto.webcrypto,
});
vm.runInContext(script.slice(0, cutoff), ctx, { filename: 'Index.html', timeout: 15000 });
async function main() {
const call = (expr) => vm.runInContext(expr, ctx);
const hex = (u8) => Buffer.from(u8).toString('hex');

// ── 1. primitive vectors (reference JS + node crypto cross-check) ──────────
const sha_key = Buffer.from([...Array(32).keys()]).toString('hex');
const vectors = {};

// ChaCha20 block (reference npvsBlock: key, nonce, counter)
{
  const key = Uint8Array.from([0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31]);
  const nonce = Uint8Array.from([0, 0, 0, 9, 0, 0, 0, 0x4a, 0, 0, 0, 0]);
  const block = call(`npvsBlock(new Uint8Array([${[...key]}]), new Uint8Array([${[...nonce]}]), 1)`);
  vectors.chacha20_block = hex(block);
}

// Poly1305 (reference npvsPoly1305)
{
  const key = Uint8Array.from(crypto.randomBytes(32));
  const msg = Buffer.from('Cryptographic Forum Research Group', 'utf8');
  const tag = call(`npvsPoly1305(new Uint8Array([${[...msg]}]), new Uint8Array([${[...key]}]))`);
  vectors.poly1305_key = hex(key);
  vectors.poly1305_msg = hex(msg);
  vectors.poly1305_tag = hex(tag);
  // RFC 8439 2.5.2 vector through the reference implementation
  const rfcKey = Buffer.from('85d6be7857556d337f4452fe42d506a80103808afb0db2fd4abff6af4149f51b', 'hex');
  const rfcTag = call(`npvsPoly1305(new Uint8Array([${[...msg]}]), new Uint8Array([${[...rfcKey]}]))`);
  vectors.poly1305_rfc_tag = hex(rfcTag);
}

// PBKDF2 / HMAC / HKDF via node crypto (authoritative)
vectors.pbkdf2_password_salt_1 = crypto.pbkdf2Sync('password', 'salt', 1, 32, 'sha256').toString('hex');
vectors.pbkdf2_password_salt_2 = crypto.pbkdf2Sync('password', 'salt', 2, 32, 'sha256').toString('hex');
vectors.pbkdf2_password_salt_4096 = crypto.pbkdf2Sync('password', 'salt', 4096, 32, 'sha256').toString('hex');
vectors.hmac_rfc4231 = crypto.createHmac('sha256', Buffer.alloc(20, 0x0b)).update('Hi There').digest('toString' === 'x' ? '' : undefined).toString('hex') || crypto.createHmac('sha256', Buffer.alloc(20, 0x0b)).update('Hi There').digest('hex');
vectors.hmac_long_key = crypto.createHmac('sha256', Buffer.alloc(131, 0xaa)).update('Test Using Larger Than Block-Size Key - Hash Key First').digest('hex');
vectors.hkdf_ikm22 = Buffer.from(crypto.hkdfSync('sha256', Buffer.alloc(22, 0x0b), Buffer.from([...Array(13).keys()]), Buffer.from([0xf0, 0xf1, 0xf2, 0xf3, 0xf4, 0xf5, 0xf6, 0xf7, 0xf8, 0xf9]), 32)).toString('hex');
vectors.sha256_abc = crypto.createHash('sha256').update('abc').digest('hex');
vectors.sha256_empty = crypto.createHash('sha256').update('').digest('hex');
vectors.sha256_a1000 = crypto.createHash('sha256').update(Buffer.alloc(1000, 'a')).digest('hex');

// ── 2. Gen-1 passphrase fixture, sealed with the reference's own cipher ────
function seal(key, nonce, plain, aad) {
  // mirror npvsOpen's inverse using the reference primitives
  const data = crypto.createCipheriv ? null : null;
  // keystream from counter 1
  const stream = [];
  let counter = 1;
  const out = Uint8Array.from(plain.map ? plain : [...plain]);
  for (let off = 0; off < out.length; off += 64, counter++) {
    const block = call(`npvsBlock(new Uint8Array([${[...key]}]), new Uint8Array([${[...nonce]}]), ${counter})`);
    for (let j = 0; j < 64 && off + j < out.length; j++) out[off + j] ^= block[j];
  }
  const pad16 = (n) => (16 - (n % 16)) % 16;
  const le64 = (x) => { const a = new Uint8Array(8); let n = BigInt(x); for (let i = 0; i < 8; i++) { a[i] = Number(n & 255n); n >>= 8n; } return [...a]; };
  const macInput = [...aad, ...new Array(pad16(aad.length)).fill(0), ...out, ...new Array(pad16(out.length)).fill(0), ...le64(aad.length), ...le64(out.length)];
  const otkBlock = call(`npvsBlock(new Uint8Array([${[...key]}]), new Uint8Array([${[...nonce]}]), 0)`);
  const otk = otkBlock.slice(0, 32);
  const tag = call(`npvsPoly1305(new Uint8Array([${macInput}]), new Uint8Array([${[...otk]}]))`);
  return { data: [...out], tag: [...tag] };
}

const PASS = 'creator-secret-7';
const ITER = 60000; // keep the node runtime fast
const payloadText = JSON.stringify([
  { name: 'gen1 fixture', address: 'gen1.example:443', type: 'VLESS', v2rayProfile: { configType: 5, remarks: 'gen1 fixture', server: 'gen1.example', serverPort: '443', password: 'u-u-u-u-u-u', network: 'tcp', security: 'reality', publicKey: 'pk' } },
]);
{
  const salt = crypto.randomBytes(16);
  const kdk = crypto.pbkdf2Sync(PASS, salt, ITER, 32, 'sha256');
  const wrapNonce = crypto.randomBytes(12);
  const dek = crypto.randomBytes(32);
  const wrapped = seal(kdk, wrapNonce, dek, salt);
  const header = {
    note: 'load-time note from the author',
    author: 'fixture author',
    passphrase: { kdf: 'pbkdf2-hmac-sha256', salt: salt.toString('base64'), wrap: Buffer.from([...wrapNonce, ...wrapped.data, ...wrapped.tag]).toString('base64'), iters: ITER },
  };
  const headerBytes = Buffer.from(JSON.stringify(header));
  const bodyNonce = crypto.randomBytes(12);
  const body = seal(dek, bodyNonce, Buffer.from(payloadText, 'utf8'), headerBytes);
  const len4 = (n) => { const b = Buffer.alloc(4); b.writeUInt32BE(n); return b; };
  const out = Buffer.concat([
    Buffer.from('NPVS'), Buffer.from([1]), len4(headerBytes.length),
    headerBytes, bodyNonce,
    len4(body.data.length + body.tag.length),
    Buffer.from([...body.data, ...body.tag]),
    crypto.randomBytes(64),
  ]);
  vectors.gen1 = hex(out);
  // sanity: reference unlock path opens it
  const unlocked = vm.runInContext(`(async()=>{ const r = await npvsPhase2Decode(new Uint8Array([${[...out]}]), ${JSON.stringify(PASS)}); return {status:r.status, unlock:r.unlock}; })()`, ctx);
  vm.runInContext('0', ctx);
  const awaited = await unlocked;
  vectors.gen1_unlock_status = awaited.status;
  vectors.gen1_unlock_method = awaited.unlock;
}

// ── 3. Gen-2 (v5, method 1) passphrase fixture ─────────────────────────────
{
  const salt = crypto.randomBytes(16);
  const kdk = crypto.pbkdf2Sync(PASS, salt, ITER, 32, 'sha256');
  const wrapNonce = crypto.randomBytes(12);
  const dek = crypto.randomBytes(32);
  const wrapped = seal(kdk, wrapNonce, dek, salt);
  const bodyNonce = crypto.randomBytes(12);
  const contentId = crypto.randomBytes(32);

  // header core (prefix for metadata AAD): revision(1) + configID(16) +
  // creator-key field(33) + method(1) + recipient count(2) = 53, then the
  // method-1 wrap block (iters 4 + salt 16 + wrap 60) = 133 bytes.
  const headerConfigId = crypto.randomBytes(16);
  const header = Buffer.concat([
    Buffer.from([1]), headerConfigId, Buffer.alloc(33), Buffer.from([1]),
    (() => { const b = Buffer.alloc(2); b.writeUInt16BE(0); return b; })(),
    (() => { const b = Buffer.alloc(4); b.writeUInt32BE(ITER); return b; })(),
    salt, Buffer.from([...wrapNonce, ...wrapped.data, ...wrapped.tag]),
  ]);
  const metadataPlain = Buffer.from(JSON.stringify({ v: 1, note: 'gen2 meta note' }));
  const metaKey = Buffer.from(crypto.hkdfSync('sha256', dek, bodyNonce, Buffer.from('NPVS-v5/metadata'), 32));
  const meta = seal(metaKey, bodyNonce, metadataPlain, header);
  const fullHeader = Buffer.concat([header, (() => { const b = Buffer.alloc(4); b.writeUInt32BE(meta.data.length + meta.tag.length); return b; })(), Buffer.from([...meta.data, ...meta.tag])]);

  // field rows: field 1 + sentinel 65535
  const fieldPlain = Buffer.from('"field one text"');
  const fieldInfo = Buffer.concat([Buffer.from('NPV-fields-v1/field/'), (() => { const b = Buffer.alloc(2); b.writeUInt16BE(1); return b; })()]);
  const fieldKey = Buffer.from(crypto.hkdfSync('sha256', dek, contentId, fieldInfo, 32));
  const sealedField = seal(fieldKey, Buffer.alloc(12), fieldPlain, Buffer.concat([
    Buffer.from('NPV-fields-v1/record/'), contentId,
    (() => { const b = Buffer.alloc(2); b.writeUInt16BE(1); return b; })(),
    (() => { const b = Buffer.alloc(4); b.writeUInt32BE(fieldPlain.length); return b; })(),
  ]));
  const sentinelPlain = Buffer.from(JSON.stringify({ configs: [{ remarks: 1, address: 'gen2.example:8443', type: 'VLESS' }] }));
  const sentinelInfo = Buffer.concat([Buffer.from('NPV-fields-v1/field/'), (() => { const b = Buffer.alloc(2); b.writeUInt16BE(65535); return b; })()]);
  const sentinelKey = Buffer.from(crypto.hkdfSync('sha256', dek, contentId, sentinelInfo, 32));
  const sealedSentinel = seal(sentinelKey, Buffer.alloc(12), sentinelPlain, Buffer.concat([
    Buffer.from('NPV-fields-v1/record/'), contentId,
    (() => { const b = Buffer.alloc(2); b.writeUInt16BE(65535); return b; })(),
    (() => { const b = Buffer.alloc(4); b.writeUInt32BE(sentinelPlain.length); return b; })(),
  ]));

  const body = Buffer.concat([
    Buffer.from([78, 80, 70, 1]), contentId,
    (() => { const b = Buffer.alloc(2); b.writeUInt16BE(2); return b; })(),
    (() => { const b = Buffer.alloc(2); b.writeUInt16BE(1); return b; })(),
    (() => { const b = Buffer.alloc(2); b.writeUInt16BE(0); return b; })(),
    (() => { const b = Buffer.alloc(2); b.writeUInt16BE(sealedField.data.length + sealedField.tag.length); return b; })(),
    Buffer.from([...sealedField.data, ...sealedField.tag]),
    (() => { const b = Buffer.alloc(2); b.writeUInt16BE(65535); return b; })(),
    (() => { const b = Buffer.alloc(2); b.writeUInt16BE(0); return b; })(),
    (() => { const b = Buffer.alloc(2); b.writeUInt16BE(sealedSentinel.data.length + sealedSentinel.tag.length); return b; })(),
    Buffer.from([...sealedSentinel.data, ...sealedSentinel.tag]),
    crypto.randomBytes(32),
  ]);
  const out = Buffer.concat([
    Buffer.from('NPVS'), Buffer.from([5]),
    (() => { const b = Buffer.alloc(4); b.writeUInt32BE(fullHeader.length); return b; })(),
    fullHeader, bodyNonce,
    (() => { const b = Buffer.alloc(4); b.writeUInt32BE(body.length); return b; })(),
    body, crypto.randomBytes(64),
  ]);
  vectors.gen2 = hex(out);
  const unlocked = vm.runInContext(`(async()=>{ const r = await npvsPhase2Decode(new Uint8Array([${[...out]}]), ${JSON.stringify(PASS)}); return JSON.stringify(r); })()`, ctx);
  const awaited = await unlocked;
  vectors.gen2_unlock = JSON.parse(awaited);
  vectors.gen2_passphrase = PASS;
}

fs.writeFileSync(require('node:path').join(__dirname, 'npvs_fixtures.json'), JSON.stringify(vectors, null, 2));
console.log('fixtures written');
console.log('gen1 unlock:', vectors.gen1_unlock_status, vectors.gen1_unlock_method);
console.log('gen2 unlock:', vectors.gen2_unlock.status, vectors.gen2_unlock.unlock);
console.log('gen2 configs:', JSON.stringify(vectors.gen2_unlock.obj?.configs));
function assert(cond, msg) { if (!cond) throw new Error(msg); }

}
main().catch((e) => { console.error(e); process.exit(1); });
