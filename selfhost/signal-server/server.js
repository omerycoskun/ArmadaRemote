#!/usr/bin/env node
/*
 * ArmadaRemote — Kendi (self-host) Sinyal Sunucusu
 * ------------------------------------------------
 * HopToDesk "HopSignal" (MIT) protokolu ile UYUMLU, Cloudflare'e BAGIMLI OLMAYAN,
 * tek surecte calisan WebSocket sinyal (rendezvous) sunucusu.
 *
 * Gorevi: Iki ArmadaRemote istemcisinin birbirini ID uzerinden bulup, P2P/relay
 * baglanti kurmak icin gereken kucuk JSON mesajlarini (SDP/aday/anahtar) iletmek.
 * Ekran goruntusu / girdi verisi BURADAN GECMEZ — o veri P2P veya TURN uzerinden akar.
 *
 * Protokol (istemci kaynak kodu ile birebir):
 *   - Istemci baglanirken:  wss://<host>/?user=<kendi_id>
 *   - Her mesaj JSON'dur ve "protocol" alani icerir:
 *       "one-to-one"  -> mesaji "endpoint" alanindaki hedef ID'ye ilet
 *       "one-to-self" -> mesaji gonderene geri yolla (saglik kontrolu/healthcheck)
 *   - Healthcheck:  {"protocol":"one-to-self","data":"healthcheck"}  (geri yankilanir)
 *
 * TLS: Bu surec DUZ ws dinler (127.0.0.1). Disari acilan wss'i nginx sonlandirir
 *      (bkz. selfhost/nginx/armadaremote.conf). Boylece Let's Encrypt yenilemesi standarttir.
 *
 * Calistirma:  SIGNAL_HOST=127.0.0.1 SIGNAL_PORT=21118 node server.js
 * Bagimlilik:  npm i ws
 */

'use strict';

const http = require('http');
const { URL } = require('url');
const { WebSocketServer, WebSocket } = require('ws');

const HOST = process.env.SIGNAL_HOST || '127.0.0.1';
const PORT = parseInt(process.env.SIGNAL_PORT || '21118', 10);
// Ayni anda tek bir process. Nginx arkasindan geldigi icin 127.0.0.1 yeterli.

// userId -> ws  (ayni ID yeniden baglanirsa son baglanti gecerli olur)
const clients = new Map();

let totalConnections = 0;

// Basit saglik ucu (nginx /healthz veya monitoring icin)
const server = http.createServer((req, res) => {
  if (req.url === '/healthz') {
    res.writeHead(200, { 'Content-Type': 'application/json' });
    res.end(JSON.stringify({ status: 'ok', clients: clients.size, uptime: process.uptime() }));
    return;
  }
  res.writeHead(426, { 'Content-Type': 'text/plain' });
  res.end('Upgrade Required — ArmadaRemote signal server (WebSocket only)');
});

const wss = new WebSocketServer({ server, maxPayload: 1 << 20 }); // 1 MB tavan (DoS onlemi)

function log(...a) {
  console.log(new Date().toISOString(), ...a);
}

wss.on('connection', (ws, req) => {
  let user;
  try {
    const u = new URL(req.url, 'http://localhost');
    user = (u.searchParams.get('user') || '').trim();
  } catch (_) {
    ws.close();
    return;
  }
  if (!user || user.length > 64) {
    ws.close();
    return;
  }

  // Ayni ID zaten bagliysa eskisini kapat (tekil oturum)
  const existing = clients.get(user);
  if (existing && existing !== ws && existing.readyState === WebSocket.OPEN) {
    try { existing.close(); } catch (_) {}
  }
  ws.userId = user;
  ws.isAlive = true;
  clients.set(user, ws);
  totalConnections++;
  log(`[+] connect user=${user} online=${clients.size}`);

  ws.on('pong', () => { ws.isAlive = true; });

  ws.on('message', (data) => {
    let text;
    try { text = data.toString(); } catch (_) { return; }
    let msg;
    try { msg = JSON.parse(text); } catch (_) { return; } // bozuk JSON'u yut

    const protocol = msg.protocol;
    if (protocol === 'one-to-one') {
      const endpoint = msg.endpoint;
      if (typeof endpoint !== 'string') return;
      const target = clients.get(endpoint);
      if (target && target.readyState === WebSocket.OPEN) {
        target.send(text);
      }
      // hedef cevrimdisi ise sessizce dusur (istemci timeout ile relay'e gecer)
    } else if (protocol === 'one-to-self') {
      // healthcheck ve benzeri: gonderene aynen geri yolla
      if (ws.readyState === WebSocket.OPEN) ws.send(text);
    }
    // "one-to-all" desteklenmez (HopSignal ile ayni davranis)
  });

  ws.on('close', () => {
    if (clients.get(user) === ws) clients.delete(user);
    log(`[-] close   user=${user} online=${clients.size}`);
  });

  ws.on('error', (e) => {
    log(`[!] error   user=${user} ${e && e.message}`);
  });
});

// Olu baglantilari temizle (30 sn'de bir ping)
const interval = setInterval(() => {
  wss.clients.forEach((ws) => {
    if (ws.isAlive === false) { try { ws.terminate(); } catch (_) {} return; }
    ws.isAlive = false;
    try { ws.ping(); } catch (_) {}
  });
}, 30000);

wss.on('close', () => clearInterval(interval));

server.listen(PORT, HOST, () => {
  log(`ArmadaRemote signal server dinliyor: ws://${HOST}:${PORT}  (nginx arkasindan wss)`);
});

function shutdown() {
  log('Kapatiliyor...');
  clearInterval(interval);
  wss.close();
  server.close(() => process.exit(0));
  setTimeout(() => process.exit(0), 3000).unref();
}
process.on('SIGTERM', shutdown);
process.on('SIGINT', shutdown);
