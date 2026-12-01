#!/usr/bin/env bash
# ArmadaRemote — guclu TURN parolasi/sir uretir ve nereye yazilacagini gosterir.
set -euo pipefail
TURN_PASS="$(head -c 24 /dev/urandom | base64 | tr -d '/+=' | head -c 32)"
echo "=============================================================="
echo " ArmadaRemote gizli anahtarlar (bir kere uretin, guvenli saklayin)"
echo "=============================================================="
echo
echo "TURN kullanici : armada"
echo "TURN parolasi  : ${TURN_PASS}"
echo
echo "Bu parolayi AYNI sekilde su 2 yere yazin:"
echo "  1) coturn:   /etc/turnserver.conf  ->  user=armada:${TURN_PASS}"
echo "  2) api.json: turnservers[].password ->  ${TURN_PASS}"
echo
echo "ONEMLI: Kaynak kodda eskiden gomulu olan TURN parolasi IFSA oldu;"
echo "        yeni coturn sunucusunda ASLA o eski parolayi kullanmayin."
