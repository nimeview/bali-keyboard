# Bali Keyboard

[English](README.md) · [Русский](README.ru.md)

Papan ketik gratis dan sumber terbuka untuk bahasa Bali di iPhone dan Android. Ketik dengan huruf Latin dan dapatkan **Aksara Bali**, atau ketik aksaranya secara langsung.

<img src="docs/media/bali-latin.gif" width="360" alt="Bali Latin di iPhone: kata-kata tiang tresna ring aksara bali berubah satu per satu menjadi aksara Bali">

| Papan ketik | Cara kerja |
|---|---|
| **Bali Latin** | ketik `bali`, tekan spasi, hasilnya ᬩᬮᬶ; tekan Backspace langsung setelahnya untuk mengembalikan huruf Latin |
| **Bali QWERTY** | huruf-huruf Bali pada tombol tata letak QWERTY |

- Bekerja sepenuhnya tanpa internet: tanpa iklan, tanpa analitik, tanpa pengumpulan data, dan tidak meminta Akses Penuh di iPhone.
- Menyarankan kata yang sering dipakai dan kata berikutnya, serta memperbaiki salah ketik.
- Mengingat kata-kata Anda.
- Dilengkapi emoji dan simbol yang biasa ada di papan ketik ponsel.
- Tampilannya seperti papan ketik bawaan ponsel, dalam mode terang dan gelap.

## Unduh
File siap pakai tersedia di **[rilis terbaru](https://github.com/nimeview/bali-keyboard/releases/latest)**. Ini masih versi awal dan belum tersedia di toko aplikasi.

| Ponsel | File | Yang diperlukan |
|---|---|---|
| Android | [BaliKeyboard.apk](https://github.com/nimeview/bali-keyboard/releases/latest/download/BaliKeyboard.apk) | Android 9 atau lebih baru |
| iPhone | [BaliKeyboard.ipa](https://github.com/nimeview/bali-keyboard/releases/latest/download/BaliKeyboard.ipa) | iOS 16 atau lebih baru, komputer, dan Apple ID |

### Android
1. Unduh APK di ponsel, buka filenya, lalu izinkan pemasangan.
2. Buka **Bali Keyboard** dan ikuti dua langkah di layar: aktifkan papan ketik, lalu pilih salah satu.

Di Indonesia, Brasil, Singapura, dan Thailand, Android memblokir aplikasi yang developernya tidak terdaftar di Google, dan proyek ini belum terdaftar. Untuk memasangnya di negara-negara tersebut, aktifkan dulu izin untuk aplikasi dari developer yang tidak terverifikasi (**Allow apps from unverified developers**) di opsi developer. Ini cukup dilakukan sekali, tetapi ponsel perlu dimulai ulang dan Anda harus menunggu satu hari: [penjelasan dari Google](https://support.google.com/android/answer/17065026?hl=id).

### iPhone
1. Pasang IPA dari komputer dengan alat seperti [AltStore](https://altstore.io), [SideStore](https://sidestore.io), atau [Sideloadly](https://sideloadly.io). Jika alat itu bertanya tentang ekstensi aplikasi (app extensions), jangan dihapus: papan ketiknya adalah ekstensi tersebut.
2. Di iPhone, buka Pengaturan → Umum → Papan Ketik → Papan Ketik → Tambah Papan Ketik Baru, lalu pilih **Bali Latin**, **Bali QWERTY**, atau keduanya.

Dengan Apple ID gratis, aplikasi berfungsi selama 7 hari. Setelah itu, aplikasi perlu diperbarui dengan alat yang sama.

## Kami membutuhkan bantuan penutur bahasa Bali
Papan ketik ini mengenal sekitar 70.000 kata dan 10.000 nama, tetapi hanya sekitar 2.600 kata yang ejaan aksaranya berasal dari sumber yang sudah terbit. Sisanya **dibuat dengan aturan otomatis dan belum diperiksa oleh penutur bahasa Bali**; papan ketik menandainya dengan garis bawah titik-titik.

Jika Anda menguasai Aksara Bali, koreksi Anda adalah bantuan yang paling berharga: [laporkan kesalahan](https://github.com/nimeview/bali-keyboard/issues). Anda boleh menulis dalam bahasa Indonesia.

## Membangun sendiri
```bash
./build-android.sh    # Android: APK ada di android/app/build/outputs/apk/debug/
./build-ios.sh run    # iPhone: bangun dan pasang di ponsel yang terhubung
```

Yang perlu dipasang lebih dulu, pengujian, dan file rilis: [docs/building.md](docs/building.md). Aplikasi iPhone dibangun di Linux dengan [xtool](https://github.com/xtool-org/xtool): [docs/iphone-from-linux.md](docs/iphone-from-linux.md). Kedua dokumen ini berbahasa Rusia.

| Folder | Isi |
|---|---|
| `core/` | transliterasi, kamus, dan logika pengetikan dalam Rust, tanpa dependensi |
| `ffi/` | jembatan ke Kotlin dan Swift (UniFFI) |
| `android/`, `ios/` | aplikasi |
| `layouts/` | tata letak papan ketik dalam JSON |
| `data/`, `packer/` | paket kata, daftar emoji, dan program pembuatnya |
| `docs/` | penelitian, desain, dan arsitektur (dalam bahasa Rusia) |

## Lisensi
Kodenya berlisensi MIT. Paket kata memiliki lisensi sendiri: `wiki` berlisensi CC BY-SA 4.0, sedangkan `kamus` berlisensi **CC BY-NC 4.0 (tidak untuk penggunaan komersial)**. File rilis berisi keduanya. Papan ketik ini juga berfungsi tanpa `kamus`. Semua sumber dan komponen: [THIRD-PARTY.md](THIRD-PARTY.md).
