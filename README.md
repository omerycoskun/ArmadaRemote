# ArmadaRemote

Armada Yazılım'ın müşterilerine uzaktan destek vermek için kullandığı Windows uygulaması. Açık kaynaklı HopToDesk/RustDesk (v1.46.1) üzerine geliştirilmiştir.

Bu repodaki kod, kullanımdaki **ArmadaRemote-Destek.exe** ve **ArmadaRemote-Musteri.exe** dosyalarının kodudur (sürüm 1.46.1).

## Özellikler

- Ekran paylaşımı ve uzaktan kontrol (DXGI; VP8/VP9, ekran kartıyla H.264/H.265)
- Müşteri tarafında yalnızca ID ve parola
- Dosya aktarımı, pano paylaşımı, çoklu ekran
- Uçtan uca oturum şifrelemesi, iki adımlı doğrulama
- Türkçe arayüz

## Belgeler

- [Teknik durum ve sunucu gereksinimleri](docs/SUNUCU-GEREKSINIMLERI.md)
- [Kendi sunucu paketi (`selfhost/`)](selfhost/README.md)

## Kullanım

| Dosya | Kullanan |
|---|---|
| `ArmadaRemote-Destek.exe` | Destek ekibi |
| `ArmadaRemote-Musteri.exe` | Müşteri |

Kurulum gerekmez. Program açılışta yönetici izni (UAC) ister. Rol, exe'nin adından belirlenir.

## Derleme

```bat
scripts\build-portable.bat
```

`dist\` klasörüne `ArmadaRemote-Destek.exe` ve `ArmadaRemote-Musteri.exe` dosyalarını üretir ve masaüstüne kopyalar. Derleme ortamı ve gereken araçlar [docs/SUNUCU-GEREKSINIMLERI.md](docs/SUNUCU-GEREKSINIMLERI.md) belgesinin 6. bölümündedir.

## Lisans

AGPL-3.0. `sciter.dll`, Terra Informatica'nın ayrı lisanslı bir bileşenidir ve bu repoda yer almaz.
