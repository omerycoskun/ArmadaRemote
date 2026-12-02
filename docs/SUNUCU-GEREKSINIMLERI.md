# ArmadaRemote: Sunucu Gereksinimleri ve Teknik İnceleme

Sürüm 2, 2 Aralık 2026. Hedef kitle: yazılım ve sistem ekibi. Bu sürüm, şu an kullanılan ve çalışan exe'lerin koduna göre yeniden değerlendirilmiştir.

## 1. Özet ve mevcut durum

- **Repodaki kod, çalışan exe'lerin kodudur.** Masaüstündeki Destek ve Müşteri exe'leri (20 Ağustos 2026, sürüm 1.46.1) bu kodla derlenmiştir. 1 Aralık'taki aktarma değişikliği (7f02f55) test edilmediği için geri alınmıştır.
- **Uygulama bugün tamamen HopToDesk sunucularıyla çalışıyor:** Sunucu listesi, sinyal ve aktarma için HopToDesk kullanılıyor. Kendi sunucumuz ve eski Oracle sunucusu exe'lerde yoktur.
- **Sunucu paketi (`selfhost/`) taslaktır.** Gerçek bir sunucuya kurulmadı, uçtan uca test edilmedi.
- **Canlıya çıkmadan önce** Bölüm 9'daki kritik maddeler çözülmelidir.
- **Test edilen:** Sinyal sunucusu Node.js 24.17 ve ws 8.23.1 ile yerelde çalıştırıldı. Mesaj iletimi ve sağlık kontrolü çalıştı; K1 açığı da bu testte doğrulandı.
- **Okunarak incelenen:** Exe'lerin içeriği, kaynak kod, destek bilgisayarındaki bağlantı kayıtları, coturn, nginx, Docker, betikler ve CI.

## 2. Bugünkü ve hedeflenen yapı

| Bileşen | Bugün (çalışan exe) | Hedef (kendi sunucumuz) |
|---|---|---|
| Sunucu listesi (API) | `https://api.hoptodesk.com/` | `https://api.<alan-adı>/` (nginx, statik `api.json`) |
| Sinyal | `ws://signal.hoptodesk.com:80`, **şifrelemesiz** (Ç1) | `wss://signal.<alan-adı>:443` (Node.js + ws, nginx) |
| Aktarma (TURN) | `turn-eu.hoptodesk.com:443` (TCP) | coturn, TCP 3478 ve TLS 5349 |
| Güncelleme ve panel | HopToDesk adresleri; güncelleme penceresi kapalı (Ç5) | Kullanılmayacaksa kapalı kalmalı |
| Veritabanı | Yok | Yok |

Bağlantı sırası: istemci API'den sunucu listesini alır, sinyal sunucusunda karşı tarafı bulur, önce doğrudan bağlanmayı dener, olmazsa aktarma sunucusunu kullanır. Görüntü ve klavye/fare verisi sinyal sunucusundan geçmez. **Kayıtlarda doğrudan bağlantı hiç kurulamadığı için** kapasite planı, her oturumun aktarma sunucusundan geçeceği varsayılarak yapılmalıdır.

## 3. Çalışan exe'yi kendi sunucumuza bağlamak

**Temel kural:** Destek ve Müşteri tarafı **aynı sinyal sunucusunu** kullanmalıdır. Biri HopToDesk'te, diğeri bizim sunucumuzdaysa birbirlerini bulamazlar. Bu nedenle tüm müşteri bilgisayarları da yeni ayara geçmelidir.

| Yöntem | Nasıl | Ne zaman |
|---|---|---|
| A. Yeniden derleme (önerilen) | `ARMADA_API_URL=https://api.<alan-adı>/` tanımlanıp `scripts\build-portable.bat` çalıştırılır. Kodun geri kalanı değişmez; tüm müşterilere yeni Müşteri exe'si verilir | Canlı geçiş |
| B. Yerel `api.json` | Dosya `%APPDATA%\ArmadaRemote-Destek\config\api.json` ve `%APPDATA%\ArmadaRemote-Musteri\config\api.json` konumlarına konur; istemci önce bu dosyayı okur. Derleme gerekmez | Pilot, az sayıda bilgisayar |
| C. Arayüzden ayar | Ayarlar → "Choose Network" → "Custom Network Settings" alanına API adresi girilir (`custom-api-url`). Kodda var, arayüzde denenmedi | Pilot |

- **`ARMADA_TURN_SERVER` ve `custom-turn-server` kullanılmamalıdır.** Parola exe'ye veya ayara gömülür. TURN bilgisi `api.json` içinde zaten bulunur.
- **Geçişten sonra uygulama yeniden başlatılmalıdır.** İstemci son seçtiği sinyal adresini ve API önbelleğini ayar dosyasında saklıyor (`rendezvous_server`, `api-cache`). Yeni adrese geçtiği kayıtlardan doğrulanmalıdır.
- `build-portable.bat` çıktıyı masaüstüne de kopyalar. Çalışan exe'lerin üzerine yazmaması için önce yedek alınmalıdır.

## 4. Çalışan kodun sunucudan beklentileri

- **`api.json` biçimi:** `rendezvousssl` (`host`, `port`) ve `turnservers` listesi (`protocol`: `turn` veya `turn-tls`, `host`, `port`, `username`, `password`). Port değerleri metin olarak yazılır.
- **Şifrelemesiz sinyal adresi eklenmemeli:** `api.json` içine `rendezvous` anahtarı **konmamalıdır**. İstemci adresleri gecikmeye göre seçip kaydediyor. Bugün HopToDesk'te seçilen hep şifrelemesiz adres oluyor (Ç1). Repodaki `api.json` bu kurala uyuyor.
- **Sürüm bilgisi gerekmez:** `winversion` gibi sürüm alanları gerekmez; güncelleme penceresi bu sürümde kapalı.
- **Sinyal:** `wss://` üzerinden `?user=<ID>` parametresiyle bağlanılır. Mesaj türleri `one-to-one` ve `one-to-self`'tir. İstemci sertifikayı doğruladığı için geçerli bir TLS sertifikası gerekir.
- **Aktarma:** İstemci yalnızca **TCP** üzerinden aktarma ister (RFC 6062).
  - İlk denemede listedeki **ilk sunucu tek başına** kullanılır. O sunucu aktarma açamazsa diğerleri denenmez (Ç3).
  - Bu yüzden ilk sıradaki sunucu en güvenilir olan olmalıdır.
  - Aynı makinedeki `turn` ve `turn-tls` kayıtları birbirinin yedeği değildir.
- **Müşteri ağları:** HopToDesk aktarma için 443 portunu kullanıyor. Bizim 3478 ve 5349 portlarımız bazı kurumsal ağlarda kapalı olabilir. Gerekirse TLS üzerinden TURN, ikinci bir IP adresiyle 443 portunda sunulmalıdır (nginx 443'ü kullandığı için).

## 5. İşletim sistemi ve donanım

**Önerilen işletim sistemi: Ubuntu Server 24.04 LTS, 64 bit, masaüstü arayüzü olmadan.** Standart güvenlik desteği Mayıs 2029'a kadar sürer. 26.04 LTS (Mayıs 2031) de kullanılabilir, ancak kurulum belgeleri 24.04'e göre yazıldığı için ayrıca test edilmelidir.

| Kaynak | Test / pilot | Canlı başlangıç |
|---|---|---|
| İşlemci | 2 vCPU | 4 vCPU |
| Bellek | 4 GB | 8 GB |
| Disk | 40 GB SSD | 60–80 GB SSD |
| Ağ kartı | 1 Gbps | 1 Gbps |
| İnternet | 20 Mbps simetrik | Eşzamanlı oturum sayısına göre |
| IP | Sabit genel IPv4 | Sabit genel IPv4 |

Değerler başlangıç tahminidir, yük testiyle doğrulanmalıdır. Aktarmalı oturum başına 1–5 Mbps varsayılmıştır. Sunucu bu veriyi hem alır hem gönderir: 10 oturum için **indirme ve yükleme yönlerinin her birinde** 10–50 Mbps gerekir.

| Seçenek | Gerekenler | Dikkat edilecekler |
|---|---|---|
| Ofiste fiziksel sunucu | Ubuntu kurulu makine, UPS, sabit genel IP, port yönlendirme | Elektrik veya hat kesilirse hizmet durur |
| Ofiste sanal sunucu | Hyper-V, Proxmox VE veya VMware ESXi üzerinde Ubuntu | Köprü (bridged/external) ağ, sabit iç IP, ana makineyle otomatik başlama |
| Veri merkezinde VPS | Türkiye lokasyonu, sabit IPv4, yeterli trafik | Sağlayıcının güvenlik duvarında da aynı portlar açılmalı |

Ofis seçeneklerinde dikkat edilecekler:

- **Hat CGNAT arkasında olmamalıdır.** Öyleyse dışarıdan erişilemez; operatörden gerçek genel IP alınmalıdır.
- NAT arkasında coturn için `external-ip=GENEL_IP/IC_IP` tanımlanmalıdır.
- coturn ayarı özel IP'lere aktarmayı engellediği için ofis içi destek bilgisayarlarından erişim (hairpin NAT) ayrıca test edilmelidir.
- Sunucu ofis ağından ayrı bir VLAN veya DMZ'de olmalıdır.

## 6. Sunucuda kullanılacak yazılımlar

| Yazılım | Sürüm | Görevi |
|---|---|---|
| coturn | 4.17.0 veya üstü, sürümü sabitlenmiş | TURN/STUN. Ubuntu 24.04 deposundaki 4.6.1 için K2'ye bakın |
| Node.js | 24 LTS | Sinyal sunucusu. 18 ve 20'nin desteği bitti; Ubuntu'nun `nodejs` paketi 18 serisidir |
| ws (npm) | 8.x, kilit dosyasıyla | WebSocket kütüphanesi; tek npm bağımlılığı |
| nginx | Ubuntu deposundaki güncel paket | TLS, `api.json` sunumu, WebSocket yönlendirme |
| certbot | Güncel | Let's Encrypt sertifikası ve yenileme |
| systemd, cron | Ubuntu ile gelir | Servis yönetimi, sağlık kontrolü, yedek |
| ufw, fail2ban, unattended-upgrades | Ubuntu deposu | Güvenlik duvarı, SSH koruması, güvenlik güncellemeleri |
| Docker Engine + Compose | İsteğe bağlı | Alternatif kurulum; şu an çalışmıyor (K8) |

## 7. Ağ, alan adı ve sertifika

| Port | Protokol | Amaç | Erişim |
|---|---|---|---|
| 80 | TCP | Sertifika doğrulama, HTTPS'e yönlendirme | Herkes |
| 443 | TCP | API ve sinyal (HTTPS/WSS) | Herkes |
| 3478 | TCP | TURN/STUN | Herkes |
| 5349 | TCP | TLS üzerinden TURN | Herkes |
| 49152–65535 | **TCP** | Aktarma bağlantıları | Herkes |
| 22 | TCP | SSH yönetimi | Yalnızca VPN veya ofis IP'si, anahtarla |
| 21118 | TCP | Sinyal sunucusu (yerel) | **Dışarıya kapalı** |

- **Kullanılmayan portlar:** Çalışan istemci UDP portlarını kullanmaz. Repodaki ufw betiği UDP portlarını da açıyor; bunlar kapatılabilir.
- **Aktarma aralığı:** Aralık daraltılabilir, ancak `turnserver.conf`, ufw ve modem/bulut kuralları aynı olmalıdır. Eski bir kurulumda coturn'un `min-port` ayarına uymadığı görülmüştü; kurulumda gerçekte verilen port loglardan doğrulanmalıdır.
- **DNS:** `api.`, `signal.` ve `turn.` alt alan adları için A kaydı gerekir. IPv6 yapılandırılmadıysa AAAA kaydı eklenmemelidir.
- **Sertifika:** Üç ad için de geçerli TLS sertifikası gerekir.

## 8. İstemci teknolojileri ve derleme ortamı

| Alan | Kullanılan |
|---|---|
| Dil ve arayüz | Rust 2021, Sciter (TIScript). `flutter/` masaüstü derlemesinde kullanılmaz |
| Ekran ve görüntü | DXGI; VP8 (varsayılan) ve VP9; ekran kartıyla H.264/H.265 (NVENC, QSV, AMF; FFmpeg) |
| Ses ve protokol | Opus; Protobuf |
| Ağ | Tokio, WebSocket, TLS, TCP üzerinden TURN/STUN, UPnP |
| Dağıtım | Tek dosyalık başlatıcı; rol exe adından belirlenir; yönetici izni (UAC) ister |

Derleme makinesinde gerekenler:

- Windows x64, Visual Studio C++ (MSVC) araçları ve Windows SDK. Betiklerdeki `Visual Studio\18\Community` yolu makineye göre değiştirilmelidir.
- Rust: en az 1.75. Çalışan exe'ler 1.96.0 ile derlendi; CI 1.75 kullanıyor. Ekip tek bir sürüm seçmelidir.
- LLVM/libclang ve `LIBCLANG_PATH`. `libs/scrap/generated/` repoda yoktur, derlemede üretilir.
- `C:\vcpkg` içinde `x64-windows-static` için libvpx, libyuv, opus ve `ffmpeg[avcodec,avformat,swscale,swresample,nvcodec,amf,qsv]`.
- Sciter: `target/packfolder.exe`. `sciter.dll` **hem proje kökünde hem `target/` içinde** bulunmalıdır; bu dosyalar repoda yoktur.
- Python 3 ve `pip install brotli`.

| Değişken | Amaç | Tanımlanmazsa |
|---|---|---|
| `ARMADA_API_URL` | Sunucu listesi adresi (sonunda `/`) | `api.hoptodesk.com` kullanılır |
| `ARMADA_TURN_SERVER` | `HOST:PORT:KULLANICI:PAROLA`. **Önerilmez** | Yalnızca API'deki TURN listesi kullanılır |
| `ARMADA_UPDATE_WIN64` / `WIN32` / `ARM64` | Güncelleme dosyası adresi | HopToDesk adresi kullanılır (Ç5) |
| `ARMADA_DASHBOARD_URL` / `ARMADA_DASHBOARD_WS` | Yönetim paneli adresleri | HopToDesk adresi kullanılır |

## 9. Açık bulgular

### Çalışan exe'de (istemci)

| No | Bulgu | Önem | Yapılması gereken |
|---|---|---|---|
| Ç1 | **Sinyal bağlantısı şifrelemesiz.** İstemci adresleri gecikmeye göre seçip kaydediyor. Kayıtlardaki 116 bağlantının tamamı `ws://signal.hoptodesk.com:80` adresinden geçti. Oturum içeriği uçtan uca şifreli, ancak ID'ler, IP adresleri ve anahtar değişimi açıkta. | Kritik | Kendi sunucumuzda `api.json`'a yalnızca `rendezvousssl` koymak. HopToDesk'te kaldıkça şifreli adresin seçilmesi için istemci değişikliği gerekir |
| Ç2 | **Doğrudan bağlantı kurulamıyor:** kayıtlarda 6 denemenin hiçbiri başarılı olmadı (aynı ağdakiler dahil). | Yüksek | Nedeni incelenmeli; o zamana kadar tüm oturumlar aktarma sunucusundan geçecek şekilde plan yapılmalı |
| Ç3 | **Aktarmada yedeğe geçilmiyor:** İlk sunucu aktarma açamazsa diğerleri denenmiyor. | Yüksek | İstemci değişikliği gerekir. 7f02f55'teki deneme geri alındı; derlenmiş hali `dist\deneme-7f02f55-test-edilmedi` içinde, test edilmedi |
| Ç4 | **Tamamen HopToDesk'e bağlı:** Sunucu listesi, sinyal ve aktarma HopToDesk'te. | Yüksek | Bölüm 3'teki geçiş |
| Ç5 | **Güncelleme yolu imza doğrulamasız.** Güncelleme penceresi bu sürümde kapalı (`requires_update`, paket adı denetimi). Ancak `--remoteupdate` ile başlatılırsa HopToDesk'in güncelleme dosyası indirilip yönetici yetkisiyle çalıştırılabilir. Ağdan tetikleyen kod bulunamadı. | Orta | Güncelleme kodu kaldırılmalı veya imza doğrulaması eklenmeli |

### Sunucu paketinde (`selfhost/`)

| No | Bulgu | Önem | Yapılması gereken |
|---|---|---|---|
| K1 | **Sinyal sunucusunda kimlik doğrulama yok.** Testte aynı ID'yle bağlanan ikinci istemci ilkini düşürdü ve mesajlarını aldı. | Kritik | ID sahipliği doğrulaması (istemci değişikliği gerekir); bağlantı ve mesaj hızı sınırı |
| K2 | **Ubuntu 24.04'teki coturn 4.6.1 eski.** 2026 açıklarının düzeltmeleri 4.12.0–4.17.0 sürümlerinde; Ubuntu'nun bunları 4.6.1'e uygulayıp uygulamadığı doğrulanamadı. | Kritik | Düzeltilmiş ve sabitlenmiş sürüm kullanmak; kurulum günü yeni açıkları kontrol etmek |
| K3 | **TURN parolası ortak ve herkese açık.** Çalışan istemci TURN bilgisini `api.json`'dan alıyor; bu dosya girişsiz indirilebiliyor. Sunucumuz başkalarınca aktarma için kullanılabilir. | Kritik | Kısa ömürlü erişim bilgisi vermek (istemci değişikliği gerekir); o zamana kadar kota ve trafik sınırı |
| K5 | **Kapasite 12 aktarma tahsisiyle sınırlı.** `user-quota=12` kullanıcı başınadır ve herkes `armada` kullanıcısını paylaşıyor. Doğrudan bağlantı kurulamadığı için her oturum bir tahsis kullanır. | Kritik | Kotayı yük testine göre belirlemek; toplam kota ve bant genişliği sınırı koymak |
| K6 | nginx ayarı henüz alınmamış sertifikaları gösteriyor; bu yüzden ilk `certbot --nginx` adımı başarısız olur. `turn` için `--standalone` komutu nginx 80. portu kullanırken çalışmaz. | Yüksek | Önce HTTP ile webroot üzerinden sertifika almak, sertifika yollarını eşleştirmek, `certbot renew --dry-run` ile test etmek |
| K7 | coturn servis kullanıcısı Let's Encrypt özel anahtarını okuyamayabilir; sertifika yenilenince coturn yeniden yüklenmiyor. | Yüksek | Sınırlı izinle kopyalayan ve servisi yeniden yükleyen bir certbot deploy hook'u eklemek |
| K8 | Docker'da nginx `127.0.0.1:21118` adresine gidiyor; bu adres sinyal konteyneri değil. `.env` değerleri kullanılmıyor; coturn `latest` sürümünde, Node imajı 20. | Yüksek | `signal:21118` kullanmak, ayarları şablondan üretmek, sürümleri sabitlemek |
| K9 | `build-selfhost.bat` `packui`, `hwcodec` ve `crt-static` olmadan derliyor ve Destek/Müşteri exe'lerini üretmiyor. Ayrıca `ARMADA_TURN_SERVER` ile parolayı exe'ye gömüyor. | Yüksek | Yalnızca `ARMADA_API_URL` tanımlayıp `build-portable.bat` çağırmak (Bölüm 3, yöntem A) |
| K10 | CI, `sciter.dll` dosyasını derleme bittikten sonra indiriyor, ama kod onu derleme sırasında kökte arıyor. CI `hwcodec` içermiyor ve portable exe üretmiyor. | Orta | Derlemeden önce köke indirmek; CI'yi yerel derlemeyle eşitlemek |
| K11 | `backup.sh` hataları gizliyor; yedekte şifrelenmemiş özel anahtar ve parola var. | Orta | Hataları bildirmek, yedeği şifrelemek, geri yükleme testi yapmak |
| K12 | `healthcheck.sh` sertifika bitişini ve gerçek TURN aktarmasını kontrol etmiyor. | Orta | Bu kontrolleri ve dışarıdan izlemeyi eklemek |
| K13 | Sinyal sunucusu tek süreç, yedeği yok; ID'leri logluyor. | Orta | Log saklama süresini belirlemek; yedekliliği değerlendirmek |
| K14 | coturn'da özel IPv4 ağları engelli, IPv6 için eşdeğer kural yok. | Orta | IPv6'yı kapatmak veya özel IPv6 aralıklarını engellemek |
| K15 | Arayüzde ve varsayılan adreslerde HopToDesk bağlantıları duruyor. | Düşük | Temizlemek |

Önceki sürümdeki K4 (güncelleme), çalışan koda göre yeniden değerlendirilip Ç5 olarak orta seviyeye indirildi.

**Değerlendirme:** K1, K3 ve Ç3'ün kalıcı çözümü istemci kodunda değişiklik gerektirir; bu da yeni exe'lerin test edilip dağıtılması demektir. Yalnızca sunucu tarafıyla Ç1, Ç4, K2, K5–K9 ve K11–K14 çözülebilir.

**Eski exe'ler:** Eski Oracle aktarma sunucusu çalışan exe'lerde yoktur. Ancak 20 Ağustos'tan önceki exe'lere parolası gömülmüştü. Bu exe'ler değiştirilmeli; sunucu hâlâ açıksa parolası değiştirilmeli ve portları daraltılmalı ya da sunucu kapatılmalıdır.

**Lisans:** Proje AGPL-3.0 lisanslıdır. Exe'nin müşterilere verilmesi kaynak kodu sunma yükümlülüğü doğurabilir; dağıtımdan önce hukuki görüş alınmalıdır. Sciter'ın lisans koşulları da kontrol edilmelidir.

## 10. Kabul kontrol listesi

1. Kritik maddeler kapatıldı veya kabul edilen risk olarak yazılı onaylandı.
2. Dışarıdan yalnızca Bölüm 7'deki portlar açık; 21118 kapalı; SSH kısıtlı.
3. Üç sertifika geçerli; yenileme testi yapıldı ve coturn yeni sertifikayı kullanıyor.
4. Destek ve Müşteri aynı sunucuya bağlanıyor. Kayıtlarda yalnızca `wss://` sinyal adresi ve kendi aktarma sunucumuz görülüyor; HopToDesk adresi yok.
5. Farklı operatörlerde, mobil hatta, ofis içinde ve **kurumsal güvenlik duvarı arkasında** bağlantı test edildi.
6. Aktarma sunucusu kapatıldığında uygulamanın nasıl davrandığı denendi ve kayıt altına alındı (Ç3).
7. Gecikme ölçüldü; beklenen eşzamanlı oturum sayısıyla yük testi yapıldı.
8. Temiz bir makinede repodan derleme yapıldı; çalışan exe'lerle aynı özellikler doğrulandı.
9. Sunucu yeniden başlatıldı; yedek başka bir makineye geri yüklendi.

## 11. Ekipten beklenen kararlar

1. Sunucu nerede çalışacak: ofiste fiziksel, ofiste sanal veya VPS?
2. Geçiş yöntemi: yeni exe dağıtımı (A) mı, pilot için yerel ayar (B/C) mı?
3. Müşteri ağları için TURN'ün 443 portundan sunulması gerekiyor mu?
4. K1, K3 ve Ç3 için istemci kodu değiştirilecek mi?
5. Kurulum yöntemi systemd mi, Docker mı?
6. Sunucunun bakımından, güncellemelerinden ve alarmlarından kim sorumlu olacak?

## 12. Kaynaklar

- Kurulum dosyaları: `selfhost/README.md`. Bu belgeyle çeliştiği yerde bu belge esas alınmalıdır.
- [Ubuntu destek tarihleri](https://ubuntu.com/releaseendoflife)
- [Node.js sürüm takvimi](https://github.com/nodejs/release)
- [Ubuntu 24.04 coturn paketi](https://packages.ubuntu.com/noble/coturn)
- [Debian güvenlik takibi: CVE-2026-53448](https://security-tracker.debian.org/tracker/CVE-2026-53448), [CVE-2026-73214](https://security-tracker.debian.org/tracker/CVE-2026-73214)
