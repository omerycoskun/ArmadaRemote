# ArmadaRemote — Kendi Sunucumuza Taşıma Kılavuzu (Self-Host)

> **Not (2 Aralık 2026):** Bu belge taslak bir kurulum kılavuzudur ve henüz gerçek bir sunucuda denenmemiştir. Güncel ve çalışan exe'lerin koduna göre yapılmış değerlendirme `docs/SUNUCU-GEREKSINIMLERI.md` dosyasındadır; çeliştiği yerde o belge esas alınmalıdır.


Bu klasör, ArmadaRemote'u **hiçbir üçüncü taraf (HopToDesk / Cloudflare / yurt dışı)
sunucuya bağımlı olmadan**, tamamen kendi kontrolünüzdeki bir sunucuda çalıştırmak için
gereken **her şeyi** içerir: sinyal sunucusu, TURN relay, API, reverse proxy, güvenlik
duvarı, yedekleme, izleme ve istemci derleme betikleri.

> **Özet mimari:** ArmadaRemote istemcisi açılışta bir **API** adresinden sunucu listesini
> (sinyal + TURN) çeker → **Sinyal (rendezvous) sunucusu** üzerinden iki taraf birbirini
> bulur → mümkünse **doğrudan (P2P)**, değilse **TURN relay** üzerinden bağlanır.
> Ekran/girdi verisi asla sinyal sunucusundan geçmez; uçtan uca akar.

---

## 0. Neye ihtiyaç var? (bileşenler)

| Bileşen | Yazılım | Bu klasörde | Zorunlu mu |
|---|---|---|---|
| Sunucu keşif API'si | statik `api.json` (nginx) | `api/api.json` | **Evet** |
| Sinyal (rendezvous) | Node.js — `server.js` (HopSignal-uyumlu, MIT) | `signal-server/` | **Evet** |
| TURN / STUN relay | coturn | `coturn/turnserver.conf` | **Evet** (P2P olmayan bağlantılar için) |
| TLS + reverse proxy | nginx + Let's Encrypt | `nginx/armadaremote.conf` | **Evet** (güvenlik) |
| Güvenlik duvarı | ufw | `firewall/ufw-setup.sh` | **Evet** |
| Servis yönetimi | systemd | `systemd/` | Evet (Linux) |
| Yedek / izleme | bash + cron | `scripts/` | Önerilir |
| Konteyner seçeneği | Docker Compose | `docker/` | Alternatif |
| İstemci derleme | env + cargo | `build/` | **Evet** |

**Önemli:** ArmadaRemote'un merkezi bir **veritabanı yoktur**. Sinyal sunucusu durumu
yalnızca bellekte tutar (kalıcı veri yok). Bu, kurulumu ve yedeklemeyi büyük ölçüde
basitleştirir — yedeklenecek olan yapılandırma + sertifikalardır.

---

## 1. Sunucu ön koşulları (ofis fiziksel sunucu)

**Donanım (yeterli):** 2 çekirdek CPU, 4 GB RAM, 40 GB SSD. TURN relay bant genişliği
tüketir; eşzamanlı relay oturumu başına ~1–4 Mbit hesaplayın (çoğu bağlantı P2P olur ve
relay kullanmaz). 20 eşzamanlı destek oturumu için 4 çekirdek / 8 GB rahat eder.

**İşletim sistemi:** **Ubuntu Server 24.04 LTS** önerilir (coturn + nginx + certbot
native ve stabildir). Windows'ta da çalışır ama coturn/otomasyon Linux'ta daha sağlamdır.

**Ağ (kritik — ofis senaryosu):**
- Sunucuya **sabit iç IP** verin (DHCP rezervasyonu veya statik).
- Modem/router'da **port yönlendirme (NAT)**: dış → sunucu iç IP:
  `80/tcp, 443/tcp, 3478/tcp, 5349/tcp, 49152-65535/tcp` (istemci aktarmada yalnızca TCP kullanır)
- **Sabit genel IP** (ISP'den statik IP) **şiddetle önerilir**. Yoksa **DDNS** kullanın
  (ör. bir dinamik DNS servisi), fakat statik IP en sağlamıdır.
- Kesintisiz güç (UPS) ve yedek internet, 7/24 erişim için önemlidir.

---

## 2. Domain & DNS (SSL için gerekli)

> Soru işaretliydi: **evet, bir alan adı kullanmanız güçlü tavsiyedir.** Mevcut
> `armada...` alan adınız varsa alt alan adları yeterli; yoksa uygun bir alan adı alın.

3 alt alan adını sunucunuzun **genel IP'sine** yönlendirin (A kaydı):

```
api.KENDI-DOMAININIZ.com       A   <genel_ip>
signal.KENDI-DOMAININIZ.com    A   <genel_ip>
turn.KENDI-DOMAININIZ.com      A   <genel_ip>
```

**Domain istemiyorsanız (yalnızca IP):** mümkündür ama SSL için self-signed sertifika
gerekir ve istemcide `allow-insecure-signal-tls=Y` ayarı açılmalıdır (güvenlik açısından
önerilmez — MITM riskini geri getirir). Domain + Let's Encrypt yolunu tercih edin.

---

## 3. Kurulum (adım adım — Linux, native)

```bash
# 3.1 Paketler
sudo apt update && sudo apt install -y nginx coturn certbot python3-certbot-nginx nodejs npm ufw curl

# 3.2 Gizli anahtar üret (TURN parolası) ve not al
bash selfhost/scripts/generate-secrets.sh

# 3.3 Sinyal sunucusu
sudo mkdir -p /opt/armada-signal
sudo cp selfhost/signal-server/server.js selfhost/signal-server/package.json /opt/armada-signal/
cd /opt/armada-signal && sudo npm install --omit=dev && cd -
sudo useradd -r -s /usr/sbin/nologin armada 2>/dev/null || true
sudo chown -R armada:armada /opt/armada-signal
sudo cp selfhost/systemd/armada-signal.service /etc/systemd/system/
sudo systemctl daemon-reload && sudo systemctl enable --now armada-signal

# 3.4 api.json (domain + TURN parolasını doldurun!)
sudo mkdir -p /var/www/armada-api
sudo cp selfhost/api/api.json /var/www/armada-api/api.json
sudo nano /var/www/armada-api/api.json     # host ve password alanlarını düzenleyin

# 3.5 nginx (domain'leri düzenleyin) + TLS sertifikaları
sudo cp selfhost/nginx/armadaremote.conf /etc/nginx/sites-available/armadaremote
sudo nano /etc/nginx/sites-available/armadaremote   # KENDI-DOMAININIZ.com -> gerçek domain
sudo ln -sf /etc/nginx/sites-available/armadaremote /etc/nginx/sites-enabled/
sudo mkdir -p /var/www/certbot
sudo certbot --nginx -d api.KENDI-DOMAININIZ.com -d signal.KENDI-DOMAININIZ.com
sudo certbot certonly --standalone -d turn.KENDI-DOMAININIZ.com   # coturn için
sudo nginx -t && sudo systemctl reload nginx

# 3.6 coturn (parola + domain + external-ip doldurun)
sudo cp selfhost/coturn/turnserver.conf /etc/turnserver.conf
sudo nano /etc/turnserver.conf              # user=, realm=, external-ip=, cert yolları
sudo sed -i 's/#TURNSERVER_ENABLED/TURNSERVER_ENABLED/' /etc/default/coturn 2>/dev/null || \
  echo 'TURNSERVER_ENABLED=1' | sudo tee -a /etc/default/coturn
sudo mkdir -p /var/log/turnserver && sudo systemctl enable --now coturn

# 3.7 Firewall
sudo bash selfhost/firewall/ufw-setup.sh

# 3.8 İzleme + yedek (cron)
sudo cp -r selfhost/scripts /opt/armada-scripts
( sudo crontab -l 2>/dev/null; \
  echo '*/2 * * * * /opt/armada-scripts/healthcheck.sh >> /var/log/armada-health.log 2>&1'; \
  echo '0 3 * * * /opt/armada-scripts/backup.sh >> /var/log/armada-backup.log 2>&1' ) | sudo crontab -
```

**Docker alternatifi:** `cd selfhost/docker && cp ../.env.example .env && nano .env && docker compose up -d`
(coturn host ağında çalışır; sertifikaları `docker/letsencrypt` altına koyun.)

---

## 4. İstemciyi kendi sunucunuza göre derleme

İstemci artık tüm adresleri **derleme anında** ortam değişkenlerinden alır. İki yol:

**A) Önerilen — API adresini exe'ye göm:** Aynı komut penceresinde
`set ARMADA_API_URL=https://api.<alan-adı>/` tanımlayıp `scripts\build-portable.bat` çalıştırın.
`build-selfhost.bat` şu an Destek/Müşteri exe'lerini üretmiyor ve TURN parolasını exe'ye gömüyor (K9).
Güncelleme ve panel adresleri HopToDesk'te kalır; ayrıntı `docs/SUNUCU-GEREKSINIMLERI.md` Bölüm 3.

**B) Alternatif — yerel api.json dağıt:** `selfhost/api/api.json` dosyasını
`%APPDATA%\ArmadaRemote-Destek\config\api.json` ve `%APPDATA%\ArmadaRemote-Musteri\config\api.json`
konumlarına kopyalayın; istemci onu uzak API'den önce okur. Yeniden derleme gerekmez, ancak
**iki taraf da** aynı sunucuyu kullanmalıdır; bu yüzden pilot için uygundur.

> Canlı geçiş için A önerilir. `ARMADA_TURN_SERVER` kullanmayın; TURN bilgisi `api.json` içindedir.

---

## 5. Doğrulama (kurulum sonrası test)

```bash
# Sinyal sunucusu ayakta mı
curl https://signal.KENDI-DOMAININIZ.com/healthz     # {"status":"ok",...}
# api.json okunuyor mu
curl https://api.KENDI-DOMAININIZ.com/api.json
# TURN portu açık mı
nc -vz turn.KENDI-DOMAININIZ.com 3478
```

Sonra iki test makinesinde ArmadaRemote'u açıp bir bağlantı kurun. Sunucu logları:
`journalctl -u armada-signal -f` ve `tail -f /var/log/turnserver/turn.log`.

---

## 6. Kaldırılan / değiştirilen dış bağımlılıklar

| Eski (üçüncü taraf) | Yeni (kendi sunucumuz) |
|---|---|
| `api.hoptodesk.com` | `api.<domain>` (nginx + api.json) |
| Sinyal: HopToDesk WSS | `signal.<domain>` (kendi Node sunucumuz) |
| TURN: gömülü `[ESKI-RELAY-IP]` (ifşa parola) | `turn.<domain>` (kendi coturn) |
| `dashboard.hoptodesk.com` | `dashboard.<domain>` (kullanılıyorsa) |
| `download/www.hoptodesk.com` (güncelleme) | `download.<domain>` |
| Cloudflare Worker (opsiyon) | Kullanılmıyor — kendi sunucumuz |

---

## 7. Güvenlik notları (önemli)

1. **İfşa olan eski TURN parolası** (`turn_client.rs` içinde düz metindi) yeni sunucuda
   **asla** kullanılmamalı — `generate-secrets.sh` ile yeni parola üretin.
2. İstemcide **TLS doğrulaması artık açık** (varsayılan). Bu yüzden sinyal sunucunuzda
   **geçerli sertifika** (Let's Encrypt) şart. Aksi halde `allow-insecure-signal-tls=Y`
   gerekir (önerilmez).
3. SSH'ı yalnızca ofis IP'nizden açın; parola yerine anahtar kullanın; `fail2ban` kurun.
4. api.json ve turnserver.conf parolaları **gizli**; versiyon kontrolüne koymayın.
5. Otomatik güvenlik güncellemeleri: `sudo apt install unattended-upgrades`.

Ayrıntılı bulgular ve mimari için kök dizindeki **`RAPOR-ArmadaRemote.md`** dosyasına bakın.
