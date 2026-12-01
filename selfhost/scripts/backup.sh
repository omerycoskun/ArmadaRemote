#!/usr/bin/env bash
# ArmadaRemote — sunucu yapilandirma yedegi.
# Gunluk cron: 0 3 * * * /opt/armada/selfhost/scripts/backup.sh
#
# NOT: ArmadaRemote'un merkezi bir VERITABANI YOKTUR (istemci P2P + sinyal relay).
# Sinyal sunucusu durumu bellektedir (kalici veri tutmaz). Bu yuzden yedek =
# YAPILANDIRMA + SERTIFIKA + LOG arsividir. Kritik olan yapilandirmanin geri
# yuklenebilmesidir; oturum verisi kalici degildir.
set -euo pipefail

BACKUP_DIR="/var/backups/armada"
STAMP="$(date +%Y%m%d-%H%M%S)"
DEST="${BACKUP_DIR}/armada-${STAMP}.tar.gz"
RETENTION_DAYS=30

mkdir -p "$BACKUP_DIR"

tar czf "$DEST" \
  /etc/turnserver.conf \
  /etc/nginx/sites-available/armadaremote \
  /opt/armada-signal/server.js \
  /opt/armada-signal/package.json \
  /var/www/armada-api/api.json \
  /etc/letsencrypt \
  2>/dev/null || true

echo "Yedek olusturuldu: $DEST"

# Eski yedekleri temizle
find "$BACKUP_DIR" -name 'armada-*.tar.gz' -mtime +${RETENTION_DAYS} -delete
echo "Eski yedekler ( > ${RETENTION_DAYS} gun ) temizlendi."

# ONERI: Bu klasoru ofis disinda ikinci bir konuma da kopyalayin (NAS / harici disk / bulut).
# Ornek (rsync):  rsync -a "$DEST" yedek-sunucu:/backups/armada/
