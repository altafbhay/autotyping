# AutoTyping

Program autotyping ringan untuk Windows, ditulis dengan Rust murni
dan Win32 API langsung, tanpa library eksternal. Hasilnya satu file
`AutoTyping.exe` yang bisa langsung dijalankan tanpa instalasi.

## Cara pakai

1. Jalankan `AutoTyping.exe`.
2. Isi teks yang akan diketik (boleh banyak baris).
3. Atur:
   - **Timer mulai**: hitung mundur sebelum mengetik, buat pindah
     ke aplikasi tujuan.
   - **Kecepatan**: jeda per huruf dalam milidetik. `0` berarti
     seluruh teks langsung diketik sekaligus.
   - **Jumlah pengulangan**: berapa kali teks diketik.
     `0` berarti tanpa batas sampai dihentikan.
   - **Jeda antar pengulangan**: hitung mundur antar putaran,
     satuannya bisa dipilih detik, menit, atau jam.
   - **Kunci aplikasi tujuan**: opsional. Pilih window tertentu
     (misalnya satu Notepad yang sudah terbuka) dari daftar, lalu
     program akan mengaktifkan window itu sebelum mengetik dan
     menjeda otomatis kalau fokus pindah ke aplikasi lain, supaya
     ketikan hanya masuk ke window yang dikunci. Pilihan "Bebas"
     berarti mengetik ke aplikasi yang sedang fokus.
   - **Mode Auto Enter saja**: hanya menekan Enter secara berkala
     mengikuti jumlah pengulangan dan jeda di atas, tanpa mengetik
     teks. Cocok misalnya buat menjaga sesi tetap aktif.
   - **Auto Enter setelah pengulangan**: opsional, menekan Enter
     setelah tiap putaran autotyping.
4. Klik **Mulai** atau tekan **F8**, lalu klik aplikasi tujuan
   (misalnya Notepad, browser, atau aplikasi chat).
5. Berhenti kapan saja dengan tombol **Berhenti**, **F9**, atau
   tekan **F8** lagi.

Catatan: beberapa game dan aplikasi dengan anti-cheat bisa memblokir
input otomatis. Jalankan sebagai administrator kalau aplikasi tujuan
juga berjalan sebagai administrator.

## Build ulang dari source

Butuh Rust (https://rustup.rs), lalu:

```powershell
cargo build --release
```

Hasilnya ada di `target\release\autotyping.exe`.


## Catatan v1.3

- Pengulangan tidak lagi berhenti total kalau window target yang
  dikunci gagal diaktifkan sekali; program mencoba lagi lalu
  menunggu window itu aktif.
- Status hitung mundur dan jeda ditampilkan dalam satuan manusia
  (detik/menit/jam), dan status awal merangkum jumlah pengulangan
  serta jedanya, supaya salah pilih satuan langsung kelihatan.
- Kecepatan default 100 ms per huruf supaya huruf tidak kacau di
  aplikasi yang lambat memproses input.


## Catatan v1.4

- Tombol **Jeda (F10)** untuk pause kapan saja: saat hitung mundur
  mulai, di tengah mengetik, maupun di jeda antar pengulangan.
  Tombolnya berubah jadi **Lanjutkan (F10)**; resume meneruskan
  persis dari titik berhenti, sisa waktu jeda antar pengulangan
  tidak hangus selama pause. Berhenti (F9) tetap bekerja dari
  keadaan pause.
