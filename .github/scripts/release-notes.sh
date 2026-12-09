#!/usr/bin/env bash
# Catatan rilis app: commit (tanpa merge) sejak tag app sebelumnya yang
# menyentuh kode yang ikut dibangun ke app, termasuk perubahan yang hanya
# mengubah Cargo.lock (mis. bump dependency).
#
# Pemakaian: release-notes.sh <versi>   (X.Y.Z, boleh diawali v)
# Dijalankan dari checkout dengan riwayat dan tag lengkap (fetch-depth: 0).
set -euo pipefail

version="${1:?versi wajib diisi}"
version="${version#v}"
paths=(crates vendor Cargo.toml Cargo.lock)

# Tag app sebelumnya: tag v<angka> tertinggi yang sudah ada di riwayat HEAD,
# selain tag rilis ini sendiri (saat dipicu push tag, HEAD sudah bertag).
prev=$(git tag -l 'v[0-9]*' --merged HEAD --sort=-v:refname \
  | grep -vxF "v$version" | head -n 1 || true)

if [ -z "$prev" ]; then
  # Belum ada rilis app sebelumnya: pakai 15 commit terakhir.
  git log -n 15 --no-merges --pretty='- %s' -- "${paths[@]}"
  exit 0
fi

notes=$(git log --no-merges --pretty='- %s' "$prev..HEAD" -- "${paths[@]}")
echo "Perubahan sejak $prev:"
echo
if [ -n "$notes" ]; then
  printf '%s\n' "$notes"
else
  echo "- Tidak ada perubahan kode sejak $prev."
fi
