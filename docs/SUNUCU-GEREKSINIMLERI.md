# ArmadaRemote: Sunucu Gereksinimleri ve Teknik İnceleme

Hazırlanma tarihi: 1 Aralık 2026. Hedef kitle: yazılım ve sistem ekibi.

## 1. Özet ve mevcut durum

ArmadaRemote, müşterilerimize uzaktan destek vermek için kullandığımız Windows uygulamasıdır (HopToDesk/RustDesk türevi). Amaç, bağlantı altyapısını yerel veya sanal bir sunucuya taşımaktır.

- **Sunucu paketi (`selfhost/`) taslaktır.** Gerçek bir sunucuya kurulmadı, uçtan uca test edilmedi.
- **Canlıya çıkmadan önce Bölüm 7'deki K1–K5 maddeleri çözülmelidir.**
- **Test edilen:** Sinyal sunucusu Node.js 24.17 ve ws 8.23.1 ile yerelde çalıştırıldı. Mesaj iletimi ve sağlık kontrolü çalıştı; K1 açığı da bu testte doğrulandı.
- **Yalnızca okunarak incelenen:** coturn, nginx, Docker, betikler, CI ve istemci kodu. Bu çalışmada istemci derlenmedi.

## 2. Mimari

| Bileşen | Görevi | Teknoloji | Dışarıya açık port |
|---|---|---|---|
| API | İstemciye sunucu listesini verir (`api.json`) | nginx, statik JSON | 443/TCP |
| Sinyal | İki istemciyi ID ile buluşturur | Node.js + ws (WebSocket) | 443/TCP (nginx üzerinden) |
| Aktarma | Doğrudan bağlantı kurulamazsa oturum verisini taşır; dış IP'yi bildirir | coturn (TURN/STUN) | 3478, 5349 ve aktarma aralığı |
| İstemci | Destek ve Müşteri uygulamaları | Rust + Sciter (Windows) | Yok |

Bağlantı sırası: istemci API'den listeyi alır, sinyal sunucusuna bağlanır, önce doğrudan bağlantıyı dener, olmazsa coturn üzerinden bağlanır. Görüntü ve klavye/fare verisi sinyal sunucusundan geçmez.

**Veritabanı, Redis, PHP, IIS veya ekran kartı gerekmez.** Sinyal sunucusu bağlı istemcileri yalnızca bellekte tutar.

## 3. İşletim sistemi ve donanım

**Önerilen işletim sistemi: Ubuntu Server 24.04 LTS, 64 bit, masaüstü arayüzü olmadan.** Standart güvenlik desteği Mayıs 2029'a kadar sürer. 26.04 LTS (Mayıs 2031) de kullanılabilir. Kurulum belgeleri 24.04'e göre yazıldığı için 26.04'te ayrıca test edilmelidir.

Aşağıdaki değerler başlangıç tahminidir, yük testiyle doğrulanmalıdır:

| Kaynak | Test / pilot | Canlı başlangıç |
|---|---|---|
| İşlemci | 2 vCPU | 4 vCPU |
| Bellek | 4 GB | 8 GB |
| Disk | 40 GB SSD | 60–80 GB SSD |
| Ağ kartı | 1 Gbps | 1 Gbps |
| İnternet | 20 Mbps simetrik | Aşağıdaki hesaba göre |
| IP | Sabit genel IPv4 | Sabit genel IPv4 |

**Bant genişliği:** Aktarmalı oturum başına 1–5 Mbps varsayılmıştır. Sunucu bu veriyi hem alır hem gönderir. Örneğin 10 oturum için indirme ve yükleme yönlerinin her birinde 10–50 Mbps ayrılmalıdır. Ofiste genellikle yükleme hızı darboğaz olur.

### Yerel ve sanal sunucu seçenekleri

| Seçenek | Gerekenler | Dikkat edilecekler |
|---|---|---|
| Ofiste fiziksel sunucu | Ubuntu kurulu makine, UPS, sabit genel IP, port yönlendirme | Elektrik veya hat kesilirse hizmet durur |
| Ofiste sanal sunucu | Hyper-V, Proxmox VE veya VMware ESXi üzerinde Ubuntu sanal makinesi | Köprü (bridged/external) ağ, sabit iç IP, ana makineyle otomatik başlama |
| Veri merkezinde VPS | Türkiye lokasyonu, sabit IPv4, yeterli trafik | Sağlayıcının güvenlik duvarında da aynı portlar açılmalı |

Ofis seçeneklerinde şunlar kontrol edilmelidir:

- **Hat CGNAT arkasında olmamalıdır.** Öyleyse port yönlendirme çalışmaz; operatörden gerçek genel IP alınmalıdır.
- NAT arkasında coturn için `external-ip=GENEL_IP/IC_IP` tanımlanmalıdır.
- Sunucuyla aynı ağdaki destek bilgisayarlarının sunucuya genel adresten erişimi (hairpin NAT) test edilmelidir. coturn ayarı özel IP'lere aktarmayı engellediği için ofis içi aktarma da ayrıca denenmelidir.
- Sunucu ofis ağından ayrı bir VLAN veya DMZ'de olmalıdır.

## 4. Sunucuda kullanılacak yazılımlar

| Yazılım | Sürüm | Görevi |
|---|---|---|
| coturn | 4.17.0 veya üstü, sürümü sabitlenmiş | TURN/STUN. Ubuntu 24.04 deposundaki 4.6.1 için K2'ye bakın |
| Node.js | 24 LTS | Sinyal sunucusu. 18 ve 20'nin desteği bitti |
| ws (npm) | 8.x, kilit dosyasıyla | WebSocket kütüphanesi; tek npm bağımlılığı |
| nginx | Ubuntu deposundaki güncel paket | TLS, `api.json` sunumu, WebSocket yönlendirme |
| certbot | Güncel | Let's Encrypt sertifikası ve yenileme |
| systemd, cron | Ubuntu ile gelir | Servis yönetimi, sağlık kontrolü, yedek |
| ufw, fail2ban, unattended-upgrades | Ubuntu deposu | Güvenlik duvarı, SSH koruması, güvenlik güncellemeleri |
| Docker Engine + Compose | İsteğe bağlı | Alternatif kurulum; şu an çalışmıyor (K8) |

Node.js'i Ubuntu 24.04'ün `nodejs` paketinden kurmayın; 18 serisi gelir. 24 LTS'i güvenilir bir kaynaktan kurun.

## 5. Ağ, alan adı ve sertifika

| Port | Protokol | Amaç | Erişim |
|---|---|---|---|
| 80 | TCP | Sertifika doğrulama, HTTPS'e yönlendirme | Herkes |
| 443 | TCP | API ve sinyal (HTTPS/WSS) | Herkes |
| 3478 | TCP | TURN/STUN | Herkes |
| 5349 | TCP | TLS üzerinden TURN | Herkes |
| 49152–65535 | **TCP** | Aktarma bağlantıları | Herkes |
| 22 | TCP | SSH yönetimi | Yalnızca VPN veya ofis IP'si, anahtarla |
| 21118 | TCP | Sinyal sunucusu (yerel) | **Dışarıya kapalı** |

**Düzeltme:** Önceki uzun raporlarda aktarma aralığı yalnızca UDP yazılmıştı. İstemci aktarmayı TCP ile ister (`libs/turn/src/client/mod.rs`, `PROTO_TCP`), coturn'a da TCP ile bağlanır. Bu yüzden **aralıkta TCP zorunludur**. Mevcut istemci UDP portlarını kullanmaz; UDP aktarma ileride eklenirse gerekir.

Aralık daraltılabilir; `turnserver.conf`, ufw ve modem/bulut kuralları aynı olmalıdır. Eski aktarma kurulumunda coturn'un `min-port` ayarına uymadığı görülmüştü. Kurulumda **gerçekte verilen aktarma portu loglardan doğrulanmalıdır**; tüm portları açmak çözüm değildir.

- **DNS:** `api.`, `signal.` ve `turn.` alt alan adları için A kaydı. Sunucu IPv6 için yapılandırılmadıysa AAAA kaydı eklenmemelidir.
- **Sertifika:** Üç ad için de geçerli TLS sertifikası gerekir. İstemci, sinyal bağlantısında sertifikayı doğrular.

## 6. İstemci teknolojileri ve derleme ortamı

| Alan | Kullanılan |
|---|---|
| Dil ve arayüz | Rust 2021, Sciter (TIScript). `flutter/` masaüstü derlemesinde kullanılmaz |
| Ekran ve görüntü | DXGI; VP8/VP9; `hwcodec` ile H.264/H.265 (FFmpeg) |
| Ses ve protokol | Opus; Protobuf |
| Ağ | Tokio, tokio-tungstenite, native-tls/rustls, değiştirilmiş TURN/STUN kütüphaneleri |
| İşletim sistemi | 64 bit Windows |

Derleme makinesinde gerekenler:

- Windows x64, Visual Studio C++ (MSVC) araçları ve Windows SDK. Betiklerdeki Visual Studio yolu (`Visual Studio\18\Community`) makineye göre değiştirilmelidir.
- Rust: `Cargo.toml` en az 1.75 ister. Geliştirme makinesinde 1.96.0 kurulu, CI 1.75 kullanıyor. Ekip tek bir sürüm seçip sabitlemelidir.
- LLVM/libclang ve `LIBCLANG_PATH`. `libs/scrap/generated/` repoda yoktur, derlemede üretilir; bindgen hata verirse derleme betiği LLVM 18 önerir.
- `C:\vcpkg` içinde `x64-windows-static` için libvpx, libyuv, opus ve `ffmpeg[avcodec,avformat,swscale,swresample,nvcodec,amf,qsv]`.
- Sciter: `packfolder.exe` `target/` içinde; `sciter.dll` **hem proje kökünde hem `target/` içinde** olmalıdır. Bu dosyalar repoda yoktur. İndirme adresi ve SDK commit'i `.github/workflows/build.yml` içindedir.
- Python 3 ve `pip install brotli` (tek dosyalık exe için).

Destek ve Müşteri exe'lerini `scripts\build-portable.bat` üretir; çıktıyı masaüstüne de kopyalar. Aşağıdaki değişkenler **aynı komut penceresinde, betikten önce** tanımlanmalıdır:

| Değişken | Amaç | Tanımlanmazsa |
|---|---|---|
| `ARMADA_API_URL` | Sunucu listesi adresi (sonunda `/` ile) | `api.hoptodesk.com` kullanılır |
| `ARMADA_TURN_SERVER` | İsteğe bağlı; `HOST:PORT:KULLANICI:PAROLA`. Parola exe'ye gömülür (K3) | API'deki tüm TURN sunucuları aynı anda denenir |
| `ARMADA_UPDATE_WIN64` / `WIN32` / `ARM64` | Güncelleme dosyası adresi | HopToDesk adresi kullanılır (K4) |
| `ARMADA_DASHBOARD_URL` / `ARMADA_DASHBOARD_WS` | Yönetim paneli adresleri | HopToDesk adresi kullanılır |

Yönetim paneli (`dashboard.`) ve güncelleme (`download.`) sunucuları pakette **yoktur**. Kullanılacaksa ayrıca geliştirilmeli, kullanılmayacaksa istemcide kapatılmalıdır.

## 7. Açık bulgular

### Kritik: canlıya çıkmadan çözülmeli

| No | Bulgu | Yapılması gereken |
|---|---|---|
| K1 | **Sinyal sunucusunda kimlik doğrulama yok** (`signal-server/server.js`). Testte aynı ID'yle bağlanan ikinci istemci ilkini düşürdü ve mesajlarını aldı. | ID sahipliğini kriptografik olarak doğrulamak (istemci değişikliği gerekir); bağlantı ve mesaj hızı sınırı eklemek |
| K2 | **Ubuntu 24.04'teki coturn 4.6.1 eski.** 2026 açıklarının düzeltmeleri 4.12.0–4.17.0 sürümlerinde. Ubuntu'nun bunları 4.6.1'e uygulayıp uygulamadığı doğrulanamadı. | Düzeltilmiş ve sabitlenmiş sürüm kullanmak; kurulum günü yeni CVE'leri kontrol etmek |
| K3 | **TURN parolası ortak ve herkese açık.** `api.json` girişsiz indirilebiliyor; parola exe'ye de gömülebiliyor. Sunucu başkalarınca aktarma için kullanılabilir. | Kimliği doğrulanmış istemciye kısa ömürlü TURN bilgisi vermek; parolayı exe'ye gömmemek |
| K4 | **Güncelleme dosyası imzası doğrulanmadan yönetici yetkisiyle çalıştırılıyor** (`src/ui.rs`, `run_temp_update`). Varsayılan adres HopToDesk'e ait. | İmza doğrulaması eklenene kadar güncellemeyi kapatmak; exe'leri imzalamak |
| K5 | **Kapasite 12 aktarma tahsisiyle sınırlı.** `user-quota=12` kullanıcı başınadır ve herkes `armada` kullanıcısını paylaşıyor. | Kullanıcıları ayırmak veya kotayı yük testine göre belirlemek; toplam kotayı ve bant genişliğini de sınırlamak |

Eski Oracle TURN sunucusu **güncel kaynak kodda kullanılmıyor**. Ancak parolası eski exe'lere gömülmüştü ve güvenlik duvarı geniş açılmıştı. Eski exe'ler yenileriyle değiştirilmelidir. Sunucu hâlâ açıksa **parola hemen değiştirilmeli, portlar daraltılmalı** veya sunucu kapatılmalıdır.

### Yüksek: kurulumu veya işletimi engeller

| No | Bulgu | Yapılması gereken |
|---|---|---|
| K6 | nginx ayarı henüz alınmamış sertifikaları gösterdiği için ilk `certbot --nginx` adımı başarısız olur. Komut, `api` ve `signal` için tek sertifika alır ama ayar iki ayrı klasör bekler. `turn` için `--standalone`, nginx 80. portu kullanırken çalışmaz. | Önce yalnızca HTTP ayarıyla webroot üzerinden sertifika almak, yolları eşleştirmek, `certbot renew --dry-run` ile test etmek |
| K7 | coturn servis kullanıcısı Let's Encrypt özel anahtarını okuyamayabilir. Yenilemeden sonra coturn'u yenileyen adım yok. | Sınırlı izinle kopyalayan ve servisi yenileyen bir certbot deploy hook'u eklemek |
| K8 | Docker'da nginx `127.0.0.1:21118` adresine gidiyor; bu adres sinyal konteyneri değildir. Compose `.env` değerlerini ayarlara aktarmıyor, coturn `latest`, Node imajı 20. | `signal:21118` kullanmak, ayarları şablondan üretmek, desteklenen sürümleri sabitlemek |
| K9 | `build-selfhost.bat` `packui`, `hwcodec` ve `crt-static` ayarlarını kullanmıyor; Destek/Müşteri exe'lerini üretmiyor. | Değişkenleri tanımlayıp `build-portable.bat` betiğini çağırmak |
| K10 | CI, `sciter.dll` dosyasını derlemeden sonra `dist/` içine indiriyor; kod onu derleme sırasında kökte arıyor. CI `hwcodec` içermiyor ve portable exe üretmiyor. | Dosyayı derlemeden önce köke indirmek, CI'yi yerel derlemeyle eşitlemek |

### Orta

| No | Bulgu | Yapılması gereken |
|---|---|---|
| K11 | `backup.sh` hataları gizliyor; şifrelenmemiş yedekte özel anahtar ve parola bulunuyor. | Hatayı bildirmek, yedeği şifrelemek, geri yükleme testi yapmak |
| K12 | `healthcheck.sh` sertifika bitişini ve gerçek TURN aktarmasını kontrol etmiyor. | Bu kontrolleri ve dışarıdan izlemeyi eklemek |
| K13 | Sinyal sunucusu tek süreç, yedeği yok ve istemci ID'lerini logluyor. | Log saklama süresini belirlemek; yedeklilik ihtiyacını değerlendirmek |
| K14 | coturn'da özel IPv4 ağları engelli, IPv6 için eşdeğer kural yok. | IPv6'yı kapatmak veya özel IPv6 aralıklarını da engellemek |
| K15 | Arayüzde ve varsayılan adreslerde HopToDesk bağlantıları duruyor. İstemci, önbellekteki eski sunucu listesini de kullanabilir. | Bağlantıları temizlemek; güncellenen istemcide ağ trafiğini ve önbellek geçişini test etmek |

**Lisans:** Proje AGPL-3.0 lisanslıdır. Exe'nin müşterilere verilmesi, kaynak kodu sunma yükümlülüğü doğurabilir. Özel repo tek başına bu yükümlülüğü karşılamaz; dağıtımdan önce hukuki görüş alınmalıdır. Sciter'ın lisans koşulları da kontrol edilmelidir.

## 8. Kabul kontrol listesi

1. K1–K5 kapatıldı; eski TURN sunucusu güvenli hale getirildi veya kapatıldı.
2. Dışarıdan yalnızca Bölüm 5'teki portlar açık; 21118 kapalı, SSH kısıtlı.
3. Üç sertifika geçerli; yenileme testi ve coturn'un yeni sertifikayı kullanması doğrulandı.
4. Farklı operatörlerde, mobil hatta ve ofis içinde bağlantı test edildi; aktarma ayrıca zorlanarak denendi.
5. Aktarmanın kendi coturn sunucumuzdan geçtiği ve verilen portun izin verilen aralıkta olduğu loglardan görüldü.
6. Gecikme ölçüldü. Önceki raporlardaki 30–80 ms değeri **ölçüm değil, hedeftir**.
7. Beklenen eşzamanlı oturum sayısıyla yük testi yapıldı; CPU, bellek ve bant genişliği kaydedildi.
8. Temiz bir makinede repodan derleme yapıldı; istemcinin HopToDesk'e bağlanmadığı ağ kaydıyla doğrulandı.
9. Sunucu yeniden başlatıldı, servislerin açıldığı görüldü; yedek başka bir makineye geri yüklendi.

## 9. Ekipten beklenen kararlar

1. Sunucu nerede çalışacak: ofiste fiziksel, ofiste sanal veya VPS?
2. Aynı anda en fazla kaç oturum bekleniyor? Yedek sunucu gerekli mi?
3. Kurulum yöntemi systemd mi, Docker mı olacak? (Yalnızca biri desteklenmeli.)
4. K1 ve K3 için hangi kimlik doğrulama yöntemi kullanılacak?
5. Güncelleme ve yönetim paneli gerekli mi, yoksa kapatılacak mı?
6. Sunucunun bakımından, güncellemelerinden ve alarmlarından kim sorumlu olacak?

## 10. Kaynaklar

- Kurulum dosyaları ve taslak kılavuz: `selfhost/README.md`. Bu belgeyle çeliştiği yerde bu belge esas alınmalıdır.
- [Ubuntu destek tarihleri](https://ubuntu.com/releaseendoflife)
- [Node.js sürüm takvimi](https://github.com/nodejs/release)
- [Ubuntu 24.04 coturn paketi](https://packages.ubuntu.com/noble/coturn)
- [Debian güvenlik takibi: CVE-2026-53448](https://security-tracker.debian.org/tracker/CVE-2026-53448), [CVE-2026-73214](https://security-tracker.debian.org/tracker/CVE-2026-73214)
