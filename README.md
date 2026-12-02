# ArmadaRemote

Armada Yazılım müşterilerine teknik destek vermek için kullanılan **Windows-only** uzak masaüstü istemcisi.

HopToDesk v1.46.1 fork. Repodaki kod, şu an kullanılan exe'lerin (20 Ağustos 2026) kodudur; bağlantılar HopToDesk sunucuları üzerinden kurulur.

## Özellikler

- Hızlı native ekran yakalama (Rust + DXGI, release `opt-level = 3`)
- Quick Support: müşteriye sadece ID + şifre
- Dosya transferi, pano, çoklu ekran
- Varsayılan dil: Türkçe

## Yazılım ekibi için

- **Sunucu gereksinimleri, teknolojiler ve açık bulgular:** [docs/SUNUCU-GEREKSINIMLERI.md](docs/SUNUCU-GEREKSINIMLERI.md)
- Sunucu kurulum dosyaları (taslak, canlıda test edilmedi): [selfhost/](selfhost/README.md)
- Gerçek parola, sertifika veya `.env` dosyası **commit edilmemelidir**.

## Çalıştırma

| Rol | Komut |
|-----|--------|
| Destek | `ArmadaRemote-Destek-Baslat.bat` veya `dist\ArmadaRemote.exe` |
| Müşteri | `ArmadaRemote-Musteri-Baslat.bat` veya `dist\ArmadaRemote.exe --qs` |

## Derleme

```bat
scripts\build-windows-release.bat
```

Çıktı: `dist\ArmadaRemote.exe` + `dist\sciter.dll`

Detay: `OKU-BENI.txt`

## Lisans

AGPL-3.0
