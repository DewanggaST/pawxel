<div align="center">

# 🐾 Living Desktop Companion

### Teman kecil yang ikut bergerak setiap kali kamu beraktivitas di PC!

Karakter animasi mungil dan transparan untuk desktop Windows. Dia bereaksi saat kamu mengetik atau menggerakkan mouse—pas buat nemenin kerja, belajar, atau streaming. ✨

<p>
  <a href="https://github.com/DewanggaST/living-desktop-companion/raw/refs/heads/master/installer/output/LivingDesktopCompanion_Setup_v1.0.0.exe">
    <img alt="Download installer untuk Windows" src="https://img.shields.io/badge/⬇_Download-Windows_Installer-7c5cff?style=for-the-badge">
  </a>
  <a href="https://github.com/DewanggaST/living-desktop-companion">
    <img alt="Lihat source code di GitHub" src="https://img.shields.io/badge/Lihat-Source_Code-24292f?style=for-the-badge&logo=github">
  </a>
</p>

**Windows 64-bit** · **Gratis** · **Open source**

</div>

---

## 🌟 Yang bisa dilakukan

| Fitur | Keterangan |
| --- | --- |
| ⌨️ Reaksi input | Karakter bereaksi terhadap aktivitas keyboard dan mouse. |
| 🪟 Teman di desktop | Overlay transparan yang bisa dipindah dan diatur ukurannya. |
| 🎭 Pilih karakter | Gunakan karakter bawaan, skin Minecraft, atau sprite 2D buatanmu. |
| 🎮 Atur interaksi | Pilih mode interaktif, click-through, atau Edit / Move. |
| 📹 Teman streaming | Mode live streaming membuat jendela lebih mudah ditangkap aplikasi streaming. |
| 🛠️ Menu praktis | Atur kecepatan, sensitivitas, ukuran, dan startup dari ikon system tray. |

> Privasi: input dipakai untuk memicu animasi; aplikasi tidak menyimpan teks yang kamu ketik.

## 🚀 Download dan instal

1. Klik tombol **Download Windows Installer** di atas.
2. Setelah selesai diunduh, buka `LivingDesktopCompanion_Setup_v1.0.0.exe`.
3. Ikuti langkah instalasi. Kamu bisa memilih membuat shortcut Desktop atau menjalankan aplikasi otomatis saat Windows mulai.
4. Temukan ikon aplikasi di **system tray**. Klik kanan ikon itu untuk mengatur karakter atau keluar dari aplikasi.

Installer tersedia langsung dari tombol download di atas. Source code dan file project juga bisa dilihat di daftar file repository ini.

## 🎨 Pakai karakter sendiri

- **Skin Minecraft:** dari menu `Character / Import`, pilih PNG skin berukuran **64x64** atau **64x32**. Pilih tipe Classic atau Slim sesuai skin.
- **Sprite 2D:** siapkan satu folder berisi `head.png`, `body.png`, `left_arm.png`, dan `right_arm.png`, lalu pilih `Character / Import`.
- Untuk kembali ke karakter bawaan, pilih `Built-in Companion` di menu karakter.

## 🧑‍💻 Build dari source

Perlu Windows dan [Rust](https://www.rust-lang.org/tools/install).

```powershell
git clone https://github.com/DewanggaST/living-desktop-companion.git
cd living-desktop-companion
cargo run --release
```

Untuk membuat executable tanpa langsung menjalankannya:

```powershell
cargo build --release
```

## 💬 Bantuan dan kontribusi

Menemukan bug atau punya ide fitur? [Buat issue di GitHub](https://github.com/DewanggaST/living-desktop-companion/issues). Pull request juga disambut!

<div align="center">

Dibuat untuk bikin desktop terasa sedikit lebih hidup.  
Kalau suka, kasih ⭐ di repository ini ya!

</div>
