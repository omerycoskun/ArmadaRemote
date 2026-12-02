# ArmadaRemote: Teknik Durum ve Sunucu Gereksinimleri

Tarih: 2 Aralık 2026. Kapsam: kullanımdaki Destek ve Müşteri exe'leri (sürüm 1.46.1) ve bu repodaki kod.

## 1. Kullanımdaki sürüm

| Dosya | Boyut | SHA-256 (ilk 16 karakter) |
|---|---|---|
| ArmadaRemote-Destek.exe | 19.457.536 bayt | a4574fb545ac219b |
| ArmadaRemote-Musteri.exe | 19.457.536 bayt | f58bb6c7b31bd611 |
| İçerideki ArmadaRemote.exe (iki exe'de aynı) | 47.804.928 bayt | 1d05f323d50745ed |
| İçerideki sciter.dll (iki exe'de aynı) | 8.296.448 bayt | 4d97528e157c55ef |

- Bu repodaki `main` dalının kodu, bu exe'lerin derlendiği koddur.
- Destek ve Müşteri exe'leri küçük birer başlatıcıdır. Sıkıştırılmış paketten ana programı ve arayüz motorunu açıp çalıştırırlar.
- İki exe'deki program aynıdır. Rol exe adından belirlenir: "destek" bağlanan, "musteri" bağlanılan taraftır.
- Program açılışta yönetici izni (UAC) ister.

## 2. Bugünkü bağlantı yapısı

Destek bilgisayarındaki kayıtlara göre (31 Ağustos – 2 Aralık 2026):

| Adım | Kullanılan sunucu | Kayıtlarda görülen |
|---|---|---|
| Sunucu listesi (API) | `https://api.hoptodesk.com/` | Her açılışta yüklendi |
| Sinyal | `ws://signal.hoptodesk.com:80` | 32 bağlantının 32'si **şifrelemesiz** adresten |
| Doğrudan bağlantı | — | Farklı ağlardaki 3 denemenin hiçbiri kurulamadı |
| Aktarma (TURN) | `turn-eu.hoptodesk.com:443` (11), `turn.hoptodesk.com:443` (1) | 12 oturumun 12'si kuruldu |
| Oturum şifrelemesi | Uçtan uca | 12 oturumda "Connection is secured: true" |

- Destek oturumlarının tamamı HopToDesk'in aktarma sunucularından geçiyor.
- Bu dönemde kendi sunucumuz kullanılmadı.
- Veritabanı yoktur.
- Görüntü, klavye ve fare verisi sinyal sunucusundan geçmez.

## 3. Uygulamanın teknolojileri

| Alan | Kullanılan |
|---|---|
| Dil ve arayüz | Rust 2021, Sciter (TIScript). `flutter/` klasörü Windows derlemesinde kullanılmaz |
| Görüntü | DXGI ekran yakalama; VP8 (varsayılan), VP9; ekran kartıyla H.264/H.265 (NVIDIA NVENC, Intel QSV, AMD AMF; FFmpeg) |
| Ses | Opus |
| Ağ ve protokol | Tokio, WebSocket sinyal, TLS, TCP üzerinden TURN/STUN, Protobuf, UPnP |
| Güvenlik | Uçtan uca oturum şifrelemesi, ID + parola, iki adımlı doğrulama (Telegram dahil), Windows DPAPI ile parola saklama |
| Diğer | Dosya aktarımı, pano paylaşımı, port yönlendirme |

## 4. Uygulamanın sunucularla çalışma şekli

- **Sunucu listesinin kaynağı, öncelik sırasıyla:**
  1. Yerel `api.json`: `%APPDATA%\ArmadaRemote-Destek\config\api.json` veya `%APPDATA%\ArmadaRemote-Musteri\config\api.json`
  2. Ayarlar → "Choose Network" → "Custom Network Settings" ile girilen adres (`custom-api-url`)
  3. Derleme sırasında verilen `ARMADA_API_URL`
  4. `https://api.hoptodesk.com/`
- **`api.json` alanları:** `rendezvousssl` ve `rendezvous` (`host`, `port`) ile `turnservers` listesi (`protocol`: `turn` veya `turn-tls`, `host`, `port`, `username`, `password`). Port değerleri metin olarak yazılır.
- **Sinyal adresi seçimi:** İstemci `rendezvousssl` (`wss://`) ve `rendezvous` (`ws://`) adreslerini dener, gecikmesi düşük olanı ayar dosyasına kaydeder (`rendezvous_server`). Kayıtlarda seçilen adres her seferinde şifrelemesiz olanıdır.
- **Sinyal protokolü:** `?user=<ID>` parametresiyle bağlanılır; mesaj türleri `one-to-one` ve `one-to-self`'tir. `wss://` bağlantısında sunucu sertifikası doğrulanır.
- **Karşı tarafı bulma:** İki taraf yalnızca aynı sinyal sunucusuna bağlıyken birbirini bulur.
- **Aktarma:**
  - İstemci yalnızca TCP ile aktarma ister (RFC 6062).
  - İlk denemede listedeki ilk sunucu tek başına kullanılır. Bu sunucuda aktarma açılamazsa diğer sunucular denenmez.
  - `ARMADA_TURN_SERVER` veya `custom-turn-server` tanımlıysa bu sunucu listenin başına eklenir.
- **Güncelleme:**
  - Güncelleme penceresi bu sürümde açılmaz (`requires_update`, paket adı denetimi).
  - `--remoteupdate` parametresiyle başlatıldığında, sunucu listesindeki sürüm daha yeniyse `www.hoptodesk.com/update-windows64` adresindeki dosya indirilir ve yönetici yetkisiyle çalıştırılır.
  - İndirilen dosyanın imzası doğrulanmaz. Bu parametreyi ağdan tetikleyen kod bulunmadı.
- **Exe'ye gömülü dış adresler:** `api.hoptodesk.com`, `dashboard.hoptodesk.com`, `www.hoptodesk.com/update-windows64` ve `api.telegram.org` (isteğe bağlı iki adımlı doğrulama).

## 5. Kendi sunucu paketi (`selfhost/`)

| Bileşen | Yazılım | Paketteki dosya |
|---|---|---|
| Sunucu listesi (API) | nginx ile statik `api.json` | `api/api.json`, `nginx/armadaremote.conf` |
| Sinyal | Node.js + ws | `signal-server/server.js` |
| Aktarma | coturn | `coturn/turnserver.conf` |
| TLS | nginx + Let's Encrypt (certbot) | `nginx/armadaremote.conf` |
| Servis ve işletim | systemd, ufw, cron betikleri | `systemd/`, `firewall/`, `scripts/` |
| Alternatif kurulum | Docker Compose | `docker/` |

- Paket gerçek bir sunucuya kurulmadı.
- Sinyal sunucusu Node.js 24.17 ve ws 8.23.1 ile yerelde çalıştırıldı; mesaj iletimi ve sağlık kontrolü çalıştı. Diğer bileşenler yalnızca okunarak incelendi.
- Paketteki `api.json` yalnızca `rendezvousssl` (şifreli sinyal) içerir. TURN için 3478 (`turn`) ve 5349 (`turn-tls`) portlarını aynı sunucuda tanımlar.

## 6. Sunucu gereksinimleri

### İşletim sistemi ve donanım

- **İşletim sistemi:** Kurulum dosyaları **Ubuntu Server 24.04 LTS** (64 bit) için yazılmıştır. Bu sürümün standart güvenlik desteği Mayıs 2029'a kadar sürer.
- **Donanım:** Ekran kartı gerekmez. Aktarma sunucusu görüntüyü işlemez, yalnızca iletir.
- **Kapasite:** Doğrudan bağlantı kurulamadığı için sunucu her destek oturumunu taşır.

| Kaynak | Pilot için hesaplanan | Canlı kullanım için hesaplanan |
|---|---|---|
| İşlemci | 2 vCPU | 4 vCPU |
| Bellek | 4 GB | 8 GB |
| Disk | 40 GB SSD | 60–80 GB SSD |
| Ağ kartı | 1 Gbps | 1 Gbps |
| İnternet | 20 Mbps simetrik | Eşzamanlı oturum sayısına bağlı |
| IP | Sabit genel IPv4 | Sabit genel IPv4 |

Hesap, aktarmalı oturum başına 1–5 Mbps varsayımına dayanır ve yük testiyle ölçülmemiştir. Sunucu veriyi hem alır hem gönderir: 10 oturum, indirme ve yükleme yönlerinin her birinde 10–50 Mbps eder.

| Sunucu türü | Gerekenler |
|---|---|
| Ofiste fiziksel sunucu | Ubuntu kurulu makine, UPS, sabit genel IP, modemde port yönlendirme |
| Ofiste sanal sunucu | Hyper-V, Proxmox VE veya VMware ESXi üzerinde Ubuntu; köprü (bridged/external) ağ, sabit iç IP, otomatik başlatma, UPS, port yönlendirme |
| Veri merkezinde sanal sunucu (VPS) | Sabit genel IPv4; sağlayıcının güvenlik duvarında aynı portlar |

**Ofiste kurulursa:**

- CGNAT arkasındaki bir internet hattına dışarıdan bağlantı kurulamaz.
- NAT arkasındaki coturn için `external-ip=GENEL_IP/IC_IP` ayarı gerekir.
- Destek bilgisayarları sunucuya genel IP üzerinden erişir; bu, modemde NAT geri döngüsü (hairpin) gerektirir.

### Sunucu yazılımları

| Yazılım | Sürüm bilgisi | Görevi |
|---|---|---|
| coturn | Ubuntu 24.04 deposunda 4.6.1. 2026 açıklarının düzeltmeleri 4.12.0–4.17.0 sürümlerinde | TURN/STUN |
| Node.js | Ubuntu 24.04 deposunda 18 serisi; 18 ve 20'nin desteği bitti, 24 LTS destekleniyor | Sinyal sunucusu |
| ws (npm) | 8.x (test: 8.23.1) | WebSocket kütüphanesi |
| nginx | Ubuntu deposu | TLS, `api.json`, WebSocket yönlendirme |
| certbot | Ubuntu deposu | Let's Encrypt sertifikaları |
| systemd, cron | Ubuntu ile gelir | Servis yönetimi, sağlık kontrolü, yedek |
| ufw, fail2ban, unattended-upgrades | Ubuntu deposu | Güvenlik duvarı, SSH koruması, güncellemeler |

### Ağ, alan adı ve sertifika

| Port | Protokol | Amaç | Erişim |
|---|---|---|---|
| 80 | TCP | Sertifika doğrulama, HTTPS'e yönlendirme | Dışarıya açık |
| 443 | TCP | API ve sinyal (HTTPS/WSS) | Dışarıya açık |
| 3478 | TCP | TURN/STUN | Dışarıya açık |
| 5349 | TCP | TLS üzerinden TURN | Dışarıya açık |
| 49152–65535 | TCP | Aktarma bağlantıları | Dışarıya açık |
| 22 | TCP | SSH yönetimi | VPN veya ofis IP'si |
| 21118 | TCP | Sinyal sunucusu (yerel) | Dışarıya kapalı |

- İstemci aktarmada UDP kullanmaz.
- HopToDesk'in aktarma sunucuları 443 portunu kullanır. Paketteki coturn 3478 ve 5349 portlarını kullanır; bu portlar bazı kurumsal ağlarda kapalıdır.
- `api.`, `signal.` ve `turn.` alt alan adları için A kaydı ve geçerli TLS sertifikası gerekir.

### Uygulamayı derleme ortamı

- Windows x64, Visual Studio C++ (MSVC) araçları, Windows SDK ve Git. Betiklerde Visual Studio yolu `Visual Studio\18\Community` olarak yazılıdır.
- Rust en az 1.75. Kullanımdaki exe'ler 1.96.0 ile derlendi; CI dosyası 1.75 kullanıyor.
- LLVM/libclang (`LIBCLANG_PATH`). `libs/scrap/generated/` repoda yoktur, derlemede üretilir.
- `C:\vcpkg` içinde `x64-windows-static`: libvpx, libyuv, opus, `ffmpeg[avcodec,avformat,swscale,swresample,nvcodec,amf,qsv]`.
- Sciter: `target/packfolder.exe`; `sciter.dll` proje kökünde ve `target/` içinde. Bu dosyalar repoda yoktur.
- Python 3 ve `brotli`.
- Destek ve Müşteri exe'lerini `scripts\build-portable.bat` üretir ve masaüstüne de kopyalar.

| Değişken | Etkisi | Tanımlanmazsa |
|---|---|---|
| `ARMADA_API_URL` | Sunucu listesi adresi | `api.hoptodesk.com` |
| `ARMADA_TURN_SERVER` | `HOST:PORT:KULLANICI:PAROLA`; parola exe'ye gömülür | Yalnızca API'deki TURN listesi |
| `ARMADA_UPDATE_WIN64` / `WIN32` / `ARM64` | Güncelleme dosyası adresi | HopToDesk adresi |
| `ARMADA_DASHBOARD_URL` / `ARMADA_DASHBOARD_WS` | Yönetim paneli adresleri | HopToDesk adresi |

## 7. Tespit edilen sorunlar

### Uygulamada

| No | Bulgu | Etkisi |
|---|---|---|
| Ç1 | Sinyal bağlantısı şifrelemesiz adresten kuruluyor (32/32). | Oturum içeriği şifreli; ID'ler, IP adresleri ve anahtar değişimi ağda açık |
| Ç2 | Farklı ağlar arasında doğrudan bağlantı kurulamıyor (0/3). | Tüm oturumlar aktarma sunucusundan geçiyor |
| Ç3 | İlk aktarma sunucusunda aktarma açılamazsa diğer sunucular denenmiyor. | O sunucuda sorun olduğunda aktarmalı oturum kurulamıyor |
| Ç4 | Sunucu listesi, sinyal, aktarma, güncelleme ve panel adresleri HopToDesk'e ait. | HopToDesk hizmetindeki değişiklikler uygulamayı doğrudan etkiliyor |
| Ç5 | `--remoteupdate` yolunda indirilen dosyanın imzası doğrulanmıyor; dosya yönetici yetkisiyle çalıştırılıyor. | Güncelleme penceresi kapalı; bu yolu ağdan tetikleyen kod bulunmadı |

### Sunucu paketinde

| No | Bulgu | Etkisi |
|---|---|---|
| K1 | Sinyal sunucusunda kimlik doğrulama yok. Yerel testte aynı ID ile bağlanan ikinci istemci ilkini düşürdü ve mesajlarını aldı. | Bir ID'nin trafiği başka bir istemciye yönlendirilebilir |
| K2 | Ubuntu 24.04 deposundaki coturn 4.6.1, düzeltmeleri 4.12.0–4.17.0 sürümlerinde olan açıklardan önceki sürüm. Ubuntu'nun bunları 4.6.1'e uygulayıp uygulamadığı doğrulanamadı. | Bilinen açıklar |
| K3 | TURN kullanıcı adı ve parolası `api.json` içinde; dosya girişsiz indirilebiliyor. Uygulama bu bilgiyi başka bir yoldan almıyor. | Aktarma sunucusu başkaları tarafından kullanılabilir |
| K4 | `user-quota=12`, tüm istemcilerin paylaştığı `armada` kullanıcısı için geçerli. | En fazla 12 eşzamanlı aktarma tahsisi |
| K5 | nginx ayarı henüz alınmamış sertifikaları gösteriyor; ilk `certbot --nginx` adımı bu yüzden başarısız olur. `turn` için `--standalone` komutu nginx 80. portu kullanırken çalışmaz. | Kurulum adımları sırasıyla uygulanamıyor |
| K6 | coturn servis kullanıcısı Let's Encrypt özel anahtarını okuyamayabilir; sertifika yenilenince coturn yeniden yüklenmiyor. | TLS üzerinden TURN çalışmayabilir veya süresi geçmiş sertifikayla kalabilir |
| K7 | Docker'da nginx `127.0.0.1:21118` adresine gidiyor; bu adres sinyal konteyneri değil. `.env` değerleri kullanılmıyor; coturn `latest`, Node imajı 20. | Docker kurulumu bu haliyle çalışmıyor |
| K8 | `build-selfhost.bat` `packui`, `hwcodec` ve `crt-static` olmadan derliyor; Destek/Müşteri exe'lerini üretmiyor; `ARMADA_TURN_SERVER` tanımlıyor. | Kullanımdaki exe'lerle aynı yapıda çıktı üretmiyor |
| K9 | CI `sciter.dll` dosyasını derleme bittikten sonra indiriyor; kod onu derleme sırasında kökte arıyor. CI `hwcodec` içermiyor. | CI derlemesi kullanımdaki exe'lerle aynı değil |
| K10 | `backup.sh` hataları gizliyor; yedekte şifrelenmemiş özel anahtar ve parola var. | Yedeğin alındığı doğrulanamıyor; yedekler hassas veri içeriyor |
| K11 | `healthcheck.sh` sertifika bitiş tarihini ve gerçek TURN aktarmasını kontrol etmiyor. | Bu arızalar izlemede görünmüyor |
| K12 | Sinyal sunucusu tek süreç; ID'leri logluyor. | Süreç durursa sinyal hizmeti durur; loglarda ID'ler var |
| K13 | coturn'da özel IPv4 ağları engelli; IPv6 için eşdeğer kural yok. | IPv6 açıksa iç ağlara aktarma yapılabilir |
| K14 | Arayüzde HopToDesk bağlantıları duruyor. | Kullanıcı HopToDesk sayfalarına yönlenebilir |

**Lisans:** Proje AGPL-3.0 lisanslıdır. `sciter.dll`, Terra Informatica'nın ayrı lisanslı bir bileşenidir.

## 8. İncelemenin kapsamı

- Exe'lerin içindeki paket açıldı, dosya bütünlüğü (MD5) kontrol edildi ve program içindeki adresler, ayarlar ve kütüphane izleri tarandı. Program tersine mühendislikle incelenmedi.
- Sunucu seçimi, aktarma ve güncelleme davranışı kaynak koddan okundu.
- Bağlantı kayıtları destek bilgisayarından alındı; müşteri bilgisayarlarının kayıtları incelenmedi. Gecikme ölçülmedi.

Kaynaklar: [Ubuntu destek tarihleri](https://ubuntu.com/releaseendoflife), [Node.js sürüm takvimi](https://github.com/nodejs/release), [Ubuntu 24.04 coturn paketi](https://packages.ubuntu.com/noble/coturn), [CVE-2026-53448](https://security-tracker.debian.org/tracker/CVE-2026-53448), [CVE-2026-73214](https://security-tracker.debian.org/tracker/CVE-2026-73214)
