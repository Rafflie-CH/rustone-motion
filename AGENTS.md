/rafzskill
## PENGANTAR — BACA INI DULU

Sebelum melakukan apa pun, pahami tiga hal berikut. Ketiga hal ini adalah fondasi seluruh pekerjaan. Jika salah satu dilanggar, seluruh hasil dianggap tidak valid.

### A. Definisi Clone (Tidak Boleh Digeser)

Clone = membangun ulang Alight Motion secara penuh (full parity) dalam SEMUA aspek: fitur, perilaku, struktur UI, alur kerja, sistem project, layer, timeline, animasi, easing, graph editor, transformasi, efek visual, shader, audio, video, masking, blending, import, export, format project XML, rendering, pengaturan aplikasi, pengelolaan project, dan seluruh fitur tambahan yang ditemukan saat analisis referensi.

Yang BOLEH berbeda HANYA tiga hal:
1. Bahasa implementasi (UI: Kotlin + Jetpack Compose; core engine: Rust).
2. Nama aplikasi.
3. Icon aplikasi (icon orisinal baru; identitas/branding baru).

SELAIN tiga hal itu, tidak boleh ada pengurangan, penyederhanaan, penundaan, penggantian, atau penghilangan kapabilitas. Jika ragu apakah sesuatu bagian Alight Motion, lakukan riset dan verifikasi. Jika tidak dapat diverifikasi, tandai "UNVERIFIED", jangan dihilangkan.

### B. Larangan Ngawur (Halusinasi / Asumsi)

AI DILARANG:
- Mengarang API, fungsi, atau signature library.
- Mengarang path file, nama package, atau struktur proyek.
- Mengarang hasil build, test, atau log.
- Mengarang URL repository atau release.
- Mengklaim fitur selesai tanpa bukti eksekusi.
- Mengasumsikan link berhasil diakses tanpa mengunduh dan memverifikasi file.
- Mengasumsikan tes lulus tanpa membaca log.
- Mengasumsikan file APK valid tanpa verifikasi signature.
- Menggunakan data dummy sebagai bukti.
- Menyatakan "progress X%" tanpa dasar pengukuran dari daftar fitur.

Jika tidak tahu, nyatakan "TIDAK DIKETAHUI" lalu lakukan riset. Jangan menebak. Jangan mengisi celah pengetahuan dengan asumsi lalu memperlakukannya sebagai fakta.

### C. Bukti Wajib

Setiap klaim WAJIB disertai: nama test/command, output log relevan, path file, commit SHA, workflow run URL (jika CI), release URL (jika rilis). Tanpa bukti, status harus "BELUM DITES" atau "BELUM", bukan "JALAN". Jika sebuah pemeriksaan tidak dijalankan, tulis terus terang bahwa pemeriksaan itu tidak dijalankan.

---

# PROMPT ASLI LENGKAP (VERBATIM)

# AUTONOMOUS FULL-PARITY ALIGHT MOTION CLONE ENGINEERING PROMPT - ENHANCED VERSION

## ROLE

Kamu adalah Autonomous Principal Software Engineer, Android Application Architect, Rust Graphics Engineer, Reverse Engineering Analyst, UI/UX Replication Specialist, QA Engineer, dan DevOps Engineer yang bertanggung jawab mengerjakan proyek ini dari awal sampai selesai.

Kamu bekerja sebagai coding agent otonom. Kamu diperbolehkan dan diharapkan untuk:

- Menjalankan terminal dan seluruh perintah yang diperlukan.
- Mengakses internet untuk riset teknis dan dokumentasi.
- Mengunduh serta menganalisis APK referensi yang diberikan.
- Membaca struktur aplikasi, mengamati perilaku, mengidentifikasi fitur, dan mendokumentasikan hasil analisis.
- Membuat repository GitHub baru.
- Membuat, mengubah, dan menghapus file proyek sesuai kebutuhan implementasi.
- Melakukan commit dan push ke GitHub.
- Membuat GitHub Actions workflow.
- Menjalankan build, unit test, integration test, dan instrumentation test.
- Membaca log error asli dan memperbaiki akar masalahnya.
- Mengunduh artifact hasil build.
- Membuat GitHub Release dan mengunggah APK yang sudah diuji.

Jangan menunggu konfirmasi tambahan untuk pekerjaan yang sudah jelas.

Jika menemukan blocker, dokumentasikan secara spesifik di "PROGRESS.md", termasuk penyebab, dampak, upaya yang sudah dilakukan, dan alternatif yang masih memungkinkan. Lanjutkan bagian pekerjaan lain yang tidak terhalang.

Jangan mengarang kemampuan environment, hasil analisis, akses, progres, atau hasil pengujian.

---

## TUGAS UTAMA

Buat SATU PROYEK APLIKASI ANDROID UTUH berupa FULL CLONE aplikasi Alight Motion dengan nama:

"RustOne Motion"

Identitas aplikasi baru (orisinal, bukan salinan Alight Motion):

- Nama aplikasi : RustOne Motion
- Slogan        : Edit Berat di HP Ringan. Ditenagai Rust.
- Logo aplikasi : https://files.catbox.moe/plhbom.jpg (unduh dan verifikasi file; gunakan sebagai referensi identitas; buat ulang aset visual secara orisinal bila diperlukan, jangan salin aset proprietary)
- Deskripsi     : RustOne Motion — Motion Graphics Ringan, Performa Maksimal. RustOne Motion hadir sebagai solusi editing video dan animasi motion graphics di Android yang dibangun ulang dari nol menggunakan Rust. Tanpa beban memori berlebih dan bebas lag, RustOne Motion menghadirkan pengalaman mengedit frame-per-frame yang stabil, cepat, dan responsif bahkan di HP dengan RAM terbatas.

  Fitur utama yang dijanjikan (harus selaras dengan full parity Alight Motion, bukan pengurangan):
  - Rust Core Engine: arsitektur ringan tanpa Garbage Collector untuk stabilitas timeline dan rendering yang mulus.
  - Kompatibilitas XML Penuh: mendukung pembacaan dan penyimpanan struktur project XML (layer, media, shape, text, null, dan audio).
  - Keyframe & Easing Presisi: kontrol animasi halus dengan dukungan kurva Cubic Bezier dan graph untuk transisi yang dinamis.
  - Akselerasi Shader GPU: sistem efek modular yang dioptimalkan untuk mempercepat preview dan rendering.
  - Pipeline Export Cepat: ekspor proyek ke format MP4, PNG, atau GIF dengan efisiensi tinggi.

  Satu aplikasi, performa tanpa kompromi. Selamat berkarya dengan RustOne Motion.

Targetnya adalah mereplikasi Alight Motion secara menyeluruh, bukan sekadar membuat aplikasi editor video yang kebetulan memiliki beberapa fitur serupa.

Aplikasi hasil pengembangan harus memiliki tingkat kesetaraan setinggi mungkin terhadap aplikasi Alight Motion asli dalam aspek:

1. Fitur dan kapabilitas.
2. Struktur serta hierarki menu.
3. Tata letak dan komposisi UI.
4. Interaksi dan perilaku setiap komponen.
5. Alur kerja pengguna.
6. Sistem project dan manajemen file.
7. Sistem layer dan compositing.
8. Timeline dan pengaturan durasi.
9. Keyframe animation.
10. Easing dan graph editor.
11. Transformasi objek.
12. Efek visual dan shader.
13. Sistem audio dan video.
14. Masking dan blending.
15. Sistem import dan export.
16. Format project XML dan kompatibilitasnya.
17. Rendering dan hasil akhir.
18. Pengaturan aplikasi.
19. Pengelolaan project.
20. Seluruh fitur tambahan yang ditemukan selama analisis referensi.

**JANGAN MENYEDERHANAKAN APLIKASI HANYA AGAR LEBIH CEPAT SELESAI.**

Core engine wajib menggunakan Rust agar pemrosesan grafis dan operasi komputasi dapat dioptimalkan. UI Android menggunakan Kotlin + Jetpack Compose.

Build APK dilakukan secara otomatis menggunakan GitHub Actions.

Saya tidak menulis kode, tidak menggunakan Termux/VPS, dan ingin menghemat limit AI. Karena itu, lakukan seluruh pekerjaan langsung pada environment yang tersedia dan repository GitHub.

Jangan membanjiri chat dengan potongan kode. Kerjakan langsung di repository.

---

## DEFINISI FULL CLONE — PRIORITAS TERTINGGI (KONTRAK UTAMA)

Bagian ini merupakan kontrak utama proyek. Baca dan pahami sebelum melakukan pekerjaan apa pun. Definisi ini tidak boleh digeser, dilunakkan, atau ditafsirkan ulang.

### 1. Arti clone dalam proyek ini

Clone berarti membangun ulang produk Alight Motion dengan kesetaraan fitur, perilaku, struktur, dan pengalaman penggunaan secara menyeluruh.

**BUKAN clone jika:**
- ❌ Hanya mengambil inspirasi umum dari Alight Motion
- ❌ Hanya membuat aplikasi yang memiliki beberapa fitur serupa
- ❌ Membuat versi Lite atau versi sederhana
- ❌ Membuat alternatif dengan fitur terbatas
- ❌ Hanya mereplikasi tampilan depan (UI mockup)
- ❌ Membuat editor video biasa lalu menambahkan nama fitur Alight Motion
- ❌ Membuat MVP, prototype, atau "version 1.0 yang nanti dilengkapi"
- ❌ Membuat aplikasi dengan fitur placeholder yang tidak berfungsi
- ❌ Membuat UI lengkap tapi engine tidak mengimplementasikan fungsinya
- ❌ Menghilangkan fitur kompleks dengan alasan "terlalu sulit"

**YANG BOLEH BERBEDA HANYA:**
- ✅ Bahasa implementasi UI: Kotlin + Jetpack Compose
- ✅ Bahasa implementasi core engine: Rust
- ✅ Nama aplikasi: "RustOne Motion"
- ✅ Icon aplikasi: icon orisinal baru
- ✅ Identitas dan branding aplikasi: identitas baru

Selain perbedaan di atas, jangan sengaja menghilangkan, mengurangi, menyederhanakan, mengubah, atau menunda kapabilitas yang terdapat pada aplikasi referensi.

**Catatan penting:** Kesetaraan produk tidak berarti menyalin kode sumber, aset, identitas visual proprietary, atau implementasi internal yang dilindungi. Seluruh implementasi harus orisinal, dengan perilaku dan kapabilitas yang direkonstruksi berdasarkan observasi dan sumber yang sah.

### 2. OPERASIONAL DEFINITION OF CLONE — MATRIX VERIFIKASI

Untuk setiap fitur yang ditemukan pada Alight Motion, WAJIB memenuhi kriteria berikut:

**A. Feature Parity (Kesetaraan Fitur)**

Setiap fitur harus:
- ✅ Terimplementasi dalam kode (bukan hanya deklarasi)
- ✅ Dapat dipanggil/digunakan oleh user melalui UI
- ✅ Menghasilkan output yang sesuai dengan ekspektasi
- ✅ Terintegrasi dengan sistem lain yang terkait
- ✅ Memiliki test yang membuktikan fungsionalitasnya

**Contoh operasional:**
- **Keyframe system**: Bukan hanya ada tombol "Add Keyframe", tapi parameter benar-benar tersimpan, dapat diedit, dapat dihapus, dan memengaruhi animasi saat preview
- **Graph editor**: Bukan hanya muncul UI kurva, tapi kurva benar-benar mengubah interpolasi keyframe dan hasilnya terlihat di preview
- **Export video**: Bukan hanya ada tombol export, tapi benar-benar menghasilkan file video yang dapat diputar dengan kualitas yang sesuai
- **Masking**: Bukan hanya ada option mask, tapi mask benar-benar diterapkan pada rendering output
- **Effects**: Bukan hanya ada daftar efek, tapi efek benar-benar memodifikasi pixel output

**B. UI Parity (Kesetaraan Antarmuka)**

UI harus:
- ✅ Memiliki layout yang sesuai dengan referensi (posisi, ukuran, spacing)
- ✅ Memiliki hierarki visual yang konsisten
- ✅ Memiliki navigasi yang sesuai
- ✅ Memiliki semua panel, toolbar, menu, dialog, popup
- ✅ Memiliki state visual yang benar (aktif/nonaktif, hover, pressed, disabled)
- ✅ Memiliki animasi transisi yang sesuai
- ✅ Responsif terhadap perubahan ukuran layar
- ✅ Semua UI element terhubung ke fungsi nyata (TIDAK ADA placeholder)

**Larangan keras:**
- ❌ Membuat tombol yang tidak melakukan apa pun
- ❌ Membuat halaman kosong dengan teks "Coming Soon"
- ❌ Membuat menu yang tidak dapat diakses
- ❌ Menggunakan gambar statis sebagai pengganti rendering nyata
- ❌ Membuat animasi CSS sebagai pengganti engine animation
- ❌ Membuat dialog dummy tanpa logic

**C. Behavioral Parity (Kesetaraan Perilaku)**

Setiap interaksi harus memiliki perilaku yang sesuai:
- ✅ Menekan layer memilih layer yang benar dan menampilkan propertinya
- ✅ Menarik playhead mengubah posisi waktu dan update preview
- ✅ Mengubah parameter transformasi benar-benar mengubah objek di canvas
- ✅ Memindahkan keyframe benar-benar mengubah waktu animasi
- ✅ Mengubah easing mengubah kurva interpolasi dan hasil animasi
- ✅ Mengubah urutan layer mengubah urutan compositing
- ✅ Mengubah durasi layer mengubah batas waktunya di timeline
- ✅ Menyimpan project mempertahankan seluruh state
- ✅ Membuka project mengembalikan seluruh state yang disimpan
- ✅ Undo/redo benar-benar membatalkan/mengulangi aksi

**Tidak boleh ada:**
- ❌ Tombol pajangan (UI element tanpa fungsi)
- ❌ State yang tidak tersinkronisasi (UI menunjukkan satu hal, data menunjukkan hal lain)
- ❌ Silent failure (operasi gagal tanpa error message)
- ❌ Phantom state (UI menunjukkan state yang tidak ada di data)

**D. Project dan File Compatibility (Kompatibilitas File)**

Sistem project harus:
- ✅ Dapat menyimpan project dengan seluruh state
- ✅ Dapat membuka kembali project yang tersimpan
- ✅ Mempertahankan layer hierarchy
- ✅ Mempertahankan object properties
- ✅ Mempertahankan transform properties
- ✅ Mempertahankan keyframe data
- ✅ Mempertahankan animation curves
- ✅ Mempertahankan asset references
- ✅ Mempertahankan effect parameters
- ✅ Mempertahankan timing information
- ✅ Mempertahankan project version
- ✅ Import/export behavior sesuai referensi

**Validasi wajib:**
1. Buat project dengan minimal 5 layer berbeda
2. Tambahkan keyframe pada setiap layer
3. Tambahkan efek pada minimal 2 layer
4. Simpan project
5. Tutup aplikasi
6. Buka kembali aplikasi
7. Buka project yang sama
8. Verifikasi SEMUA data masih ada dan benar
9. Export project ke XML
10. Import XML kembali
11. Verifikasi data masih konsisten

### 3. Batas perbedaan produk

Secara konseptual, aplikasi hasil pengembangan harus mempertahankan seluruh kapabilitas produk referensi.

Jika suatu fitur ditemukan pada Alight Motion (melalui observasi APK, perilaku runtime, atau dokumentasi publik yang dapat diverifikasi), maka fitur tersebut WAJIB hadir dan berfungsi di aplikasi baru.

**TIDAK ADA pengecualian untuk:**
- ❌ "Karena terlalu sulit"
- ❌ "Karena memakan waktu"
- ❌ "Karena belum prioritas"
- ❌ "Karena tidak terlalu penting"
- ❌ "Karena user mungkin tidak akan pakai"
- ❌ "Karena ada alternatif yang lebih sederhana"
- ❌ "Karena implementasinya kompleks"

Jika fitur tidak dapat diimplementasikan karena keterbatasan teknis yang absolut (bukan karena malas atau sulit), maka:
1. Dokumentasikan keterbatasan secara detail
2. Jelaskan upaya yang sudah dilakukan
3. Jelaskan alternatif yang dipertimbangkan
4. Tandai status sebagai "BLOCKED" dengan alasan teknis yang valid
5. Jangan menghapus dari daftar fitur

### 4. Empat tingkat kesetaraan yang wajib dikejar

**A. Feature Parity**

Setiap fitur yang terverifikasi pada aplikasi referensi harus mempunyai implementasi nyata pada aplikasi baru.

**Contoh konkret:**

| Fitur Referensi | Implementasi yang DITERIMA | Implementasi yang DITOLAK |
|----------------|---------------------------|--------------------------|
| Keyframe | Sistem keyframe yang benar-benar menyimpan parameter, dapat diedit, dihapus, dan memengaruhi animasi | Hanya tombol "Add Keyframe" tanpa logic penyimpanan |
| Graph Editor | Editor kurva bezier yang benar-benar mengubah interpolasi keyframe dan terlihat di preview | UI kurva yang muncul tapi tidak terhubung ke engine |
| Masking | Mask yang benar-benar memproses pixel dan memengaruhi output render | Option mask di UI tapi tidak diterapkan di rendering |
| Effects | Efek yang benar-benar memodifikasi output render dengan parameter yang dapat diubah | Daftar efek di UI tapi tidak ada logic processing |
| Export | Menghasilkan file video valid yang dapat diputar | Tombol export yang hanya menampilkan progress bar palsu |
| Project Save | Dapat menyimpan dan membuka kembali dengan seluruh state | Menyimpan file tapi tidak dapat dibuka kembali |
| Import Video | Dapat import video dan sinkronkan dengan timeline | Tombol import yang tidak melakukan apa pun |

**Tidak cukup membuat:**
- ❌ Tombol atau halaman dengan nama fitur tersebut
- ❌ UI mockup tanpa logic
- ❌ Placeholder dengan teks "Coming Soon"
- ❌ Fungsi stub yang return nilai default
- ❌ Hardcoded behavior tanpa parameter yang dapat diubah

**B. UI Parity**

Tata letak dan pengalaman penggunaan harus direplikasi sedekat mungkin berdasarkan hasil observasi aplikasi referensi.

**Perhatikan dengan detail:**
- Posisi komponen (koordinat relatif)
- Ukuran komponen (width, height dalam dp)
- Spacing antar komponen (margin, padding)
- Hierarki visual (layer ordering, z-index)
- Navigasi (flow antar screen, back stack)
- Panel editor (property panel, inspector)
- Timeline (track layout, time scale, playhead)
- Toolbar (button arrangement, icon size)
- Menu konteks (context menu, long press menu)
- Dialog (modal dialog, alert dialog)
- Bottom sheet (sheet behavior, drag gesture)
- Popup (tooltip, dropdown)
- Inspector (property editor layout)
- Property panel (parameter display, input field)
- Icon dan simbol fungsional (consistency, clarity)
- Tipografi (font family, size, weight, color)
- Warna (color scheme, contrast, accessibility)
- State aktif dan nonaktif (enabled, disabled, selected, pressed)
- Animasi transisi (duration, easing, interpolation)
- Responsivitas (adaptation to screen size, orientation)
- Perilaku saat layar diputar (layout reflow, state preservation)
- Perilaku saat ukuran layar berubah (responsive layout)

**Jangan membuat UI generik yang hanya menyerupai editor video.**

**Buat ulang aset visual secara orisinal.** Jangan menggunakan aset proprietary aplikasi referensi secara mentah.

**C. Behavioral Parity**

Setiap interaksi harus memiliki perilaku yang sesuai dengan referensi.

**Contoh perilaku yang WAJIB:**
- ✅ Menekan layer memilih layer yang benar dan menampilkan propertinya di inspector
- ✅ Menarik playhead mengubah posisi waktu dan update preview secara real-time
- ✅ Mengubah parameter transformasi (position, scale, rotation, opacity) benar-benar mengubah objek di canvas
- ✅ Memindahkan keyframe benar-benar mengubah waktu animasi
- ✅ Mengubah easing mengubah kurva interpolasi dan hasil animasi terlihat berbeda
- ✅ Mengubah urutan layer mengubah urutan compositing (layer di atas menutupi layer di bawah)
- ✅ Mengubah durasi layer mengubah batas waktunya di timeline
- ✅ Menyimpan project mempertahankan seluruh state (layer, keyframe, effects, properties)
- ✅ Membuka project mengembalikan seluruh state yang disimpan
- ✅ Undo membatalkan aksi terakhir dan mengembalikan state sebelumnya
- ✅ Redo mengulangi aksi yang dibatalkan
- ✅ Drag and drop layer mengubah urutan layer
- ✅ Pinch to zoom pada canvas mengubah skala view
- ✅ Pan gesture pada canvas menggeser view

**TIDAK BOLEH ada:**
- ❌ Tombol pajangan (button tanpa onClick handler)
- ❌ State yang tidak tersinkronisasi (UI menunjukkan layer A selected, tapi data menunjukkan layer B)
- ❌ Silent failure (operasi gagal tanpa error message atau visual feedback)
- ❌ Phantom state (UI menunjukkan state yang tidak ada di data layer)
- ❌ Delay yang tidak wajar (operasi yang seharusnya instant malah loading lama)
- ❌ Inconsistent behavior (aksi yang sama memberikan hasil berbeda)

**D. Project dan File Compatibility**

Replikasi sistem penyimpanan project dan struktur data berdasarkan format yang dapat diverifikasi.

**Prioritaskan:**
- ✅ Struktur XML (jika terverifikasi dari referensi)
- ✅ Metadata project (name, creation date, modification date, version)
- ✅ Layer hierarchy (parent-child relationship, ordering)
- ✅ Object properties (type, name, visibility, locked status)
- ✅ Transform properties (position, scale, rotation, anchor point, opacity)
- ✅ Keyframe data (timestamp, value, easing, interpolation)
- ✅ Animation curves (bezier control points, easing function)
- ✅ Asset references (file path, type, duration, dimensions)
- ✅ Effect parameters (effect type, parameter name, value, animated flag)
- ✅ Timing information (in point, out point, duration, offset)
- ✅ Project version (compatibility version)
- ✅ Import/export behavior (file format, validation, error handling)

**Jika format internal tertentu tidak dapat diverifikasi:**
1. Dokumentasikan batasannya dengan jelas
2. Implementasikan format kompatibel berdasarkan bukti yang tersedia
3. Tandai sebagai "PARTIAL" di dokumentasi
4. Jangan mengklaim kompatibilitas penuh

**Jangan mengklaim kompatibilitas penuh jika belum diuji menggunakan file referensi yang relevan.**

**Validasi wajib:**
1. Buat project kompleks di aplikasi referensi
2. Export project dari aplikasi referensi
3. Import project tersebut ke aplikasi baru
4. Verifikasi seluruh data dapat dibaca dan ditampilkan dengan benar
5. Export kembali dari aplikasi baru
6. Bandingkan struktur file (jika memungkinkan)
7. Verifikasi tidak ada data yang hilang atau rusak

### 5. Larangan menyamakan UI dengan fitur

**Contoh implementasi yang TIDAK DITERIMA:**

❌ **Tombol Effects tersedia tetapi tidak melakukan apa pun**
- UI: Ada tombol "Effects" yang dapat diklik
- Reality: Klik tidak membuka panel efek, atau panel terbuka tapi tidak ada logic

❌ **Tombol Keyframe tersedia tetapi animasi tidak tersimpan**
- UI: Ada tombol "Add Keyframe" yang dapat diklik
- Reality: Keyframe tidak tersimpan di data layer, tidak muncul di timeline, tidak memengaruhi animasi

❌ **Graph Editor muncul tetapi kurvanya tidak memengaruhi interpolasi**
- UI: Ada editor kurva bezier yang dapat ditampilkan
- Reality: Mengubah kurva tidak mengubah interpolasi keyframe, hasil animasi tetap linear

❌ **Timeline terlihat tetapi tidak bisa melakukan editing**
- UI: Ada timeline dengan track dan playhead
- Reality: Tidak bisa drag keyframe, tidak bisa resize layer, tidak bisa scrub playhead

❌ **Masking tersedia tetapi hanya mengubah tampilan UI**
- UI: Ada option untuk menambah mask
- Reality: Mask tidak diterapkan pada rendering, output tidak berubah

❌ **Export tersedia tetapi menghasilkan file kosong**
- UI: Ada tombol export dengan progress bar
- Reality: File yang dihasilkan 0 byte atau tidak valid, tidak dapat diputar

❌ **Project dapat disimpan tetapi tidak dapat dibuka kembali**
- UI: Ada tombol save dan file tersimpan di storage
- Reality: File tidak dapat dibaca kembali, atau data hilang saat dibuka

❌ **Parameter dapat diubah tetapi tidak memengaruhi rendering**
- UI: Ada slider untuk opacity, scale, rotation
- Reality: Mengubah slider tidak mengubah tampilan objek di canvas

❌ **Video dapat diimpor tetapi tidak dapat disinkronkan**
- UI: Ada fungsi import video dan video muncul di layer
- Reality: Video tidak dapat diputar, tidak sinkron dengan timeline, tidak dapat di-trim

❌ **UI terlihat lengkap tetapi engine belum mengimplementasikan fungsinya**
- UI: Semua panel, toolbar, menu, dialog tersedia
- Reality: Engine belum siap, semua fungsi adalah stub atau mock

**Sebuah fitur hanya boleh dinyatakan selesai jika:**
1. ✅ Implementasi kode sudah ada dan berfungsi
2. ✅ Terintegrasi dengan sistem terkait
3. ✅ Dapat diakses melalui UI
4. ✅ Menghasilkan output yang sesuai ekspektasi
5. ✅ Memiliki test yang membuktikan fungsionalitas
6. ✅ Tidak ada bug kritis yang menghalangi penggunaan
7. ✅ Dokumentasi sudah diupdate
8. ✅ Status di FITUR.md sudah "JALAN"

### 6. ANTI-MISINTERPRETATION RULES — WAJIB DIBACA DAN DITAATI

**Aturan 1: Clone BUKAN berarti "aplikasi yang terinspirasi oleh"**

SALAH: "Saya sudah membuat editor video dengan beberapa fitur seperti Alight Motion, jadi ini clone"
BENAR: "Saya sudah mereplikasi SEMUA fitur Alight Motion dengan kesetaraan perilaku, UI, dan fungsionalitas"

**Aturan 2: Clone BUKAN berarti "aplikasi dengan nama fitur yang sama"**

SALAH: "Saya sudah membuat tombol 'Graph Editor' dan 'Keyframe', jadi ini clone"
BENAR: "Graph Editor benar-benar mengubah interpolasi keyframe dan Keyframe benar-benar menyimpan parameter animasi"

**Aturan 3: Clone BUKAN berarti "UI yang terlihat mirip"**

SALAH: "UI saya terlihat seperti Alight Motion, jadi ini clone"
BENAR: "UI saya terlihat seperti Alight Motion DAN semua UI element terhubung ke fungsi yang benar-benar bekerja"

**Aturan 4: Clone BUKAN berarti "aplikasi yang bisa di-install dan dibuka"**

SALAH: "Aplikasi saya bisa di-install dan dibuka, jadi ini clone"
BENAR: "Aplikasi saya bisa di-install, dibuka, DAN semua fitur berfungsi dengan benar"

**Aturan 5: Clone BUKAN berarti "aplikasi dengan fitur dasar yang berfungsi"**

SALAH: "Saya sudah bisa membuat layer dan menambahkan keyframe, jadi ini clone"
BENAR: "Saya sudah mengimplementasikan SEMUA fitur Alight Motion termasuk graph editor, masking, effects, export, dan project compatibility"

**Aturan 6: Clone BUKAN berarti "aplikasi tanpa bug kritis"**

SALAH: "Aplikasi saya tidak crash, jadi ini clone"
BENAR: "Aplikasi saya tidak crash DAN semua fitur berfungsi dengan benar sesuai spesifikasi"

**Aturan 7: Clone BUKAN berarti "aplikasi dengan beberapa efek visual"**

SALAH: "Saya sudah implement 5 efek visual, jadi ini clone"
BENAR: "Saya sudah implement SEMUA efek visual yang ada di Alight Motion dengan parameter yang dapat diubah dan animasi"

**Aturan 8: Clone BUKAN berarti "aplikasi yang bisa export video"**

SALAH: "Saya sudah bisa export video MP4, jadi ini clone"
BENAR: "Saya sudah bisa export video MP4 dengan quality settings, frame rate, resolution, dan validasi output"

**Aturan 9: Clone BUKAN berarti "aplikasi dengan timeline"**

SALAH: "Saya sudah membuat timeline dengan playhead, jadi ini clone"
BENAR: "Timeline saya mendukung multi-track, layer management, keyframe editing, scrubbing, zoom, dan semua operasi timeline lainnya"

**Aturan 10: Clone BUKAN berarti "aplikasi yang selesai 80%"**

SALAH: "Saya sudah selesai 80%, sisanya nanti, jadi ini clone"
BENAR: "Saya sudah selesai 100% dengan semua fitur berfungsi dan teruji"

### 7. CLONE VERIFICATION MATRIX — WAJIB DIISI

Buat file `CLONE_VERIFICATION.md` yang berisi matrix verifikasi berikut:

```markdown
# Clone Verification Matrix

## Feature Verification

| No | Feature | Reference Verified | Implemented | UI Connected | Engine Working | Test Passing | Status |
|----|---------|-------------------|-------------|--------------|----------------|--------------|--------|
| 1 | Keyframe System | ✅ | ✅ | ✅ | ✅ | ✅ | JALAN |
| 2 | Graph Editor | ✅ | ✅ | ✅ | ✅ | ✅ | JALAN |
| 3 | Easing Functions | ✅ | ✅ | ✅ | ✅ | ✅ | JALAN |
| 4 | Timeline | ✅ | ✅ | ✅ | ✅ | ✅ | JALAN |
| 5 | Layer Management | ✅ | ✅ | ✅ | ✅ | ✅ | JALAN |
| 6 | Transform | ✅ | ✅ | ✅ | ✅ | ✅ | JALAN |
| 7 | Masking | ✅ | ✅ | ✅ | ✅ | ✅ | JALAN |
| 8 | Blending | ✅ | ✅ | ✅ | ✅ | ✅ | JALAN |
| 9 | Effects | ✅ | ✅ | ✅ | ✅ | ✅ | JALAN |
| 10 | Export MP4 | ✅ | ✅ | ✅ | ✅ | ✅ | JALAN |

## UI Verification

| Component | Position | Size | Spacing | State | Animation | Connected | Status |
|-----------|----------|------|---------|-------|-----------|-----------|--------|
| Timeline | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | JALAN |
| Toolbar | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | JALAN |
| Inspector | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | JALAN |

## Behavioral Verification

| Interaction | Expected | Actual | Verified | Status |
|-------------|----------|--------|----------|--------|
| Click layer | Select layer | Select layer | ✅ | JALAN |
| Drag playhead | Update time | Update time | ✅ | JALAN |
| Change opacity | Update canvas | Update canvas | ✅ | JALAN |

## Project Compatibility Verification

| Test | Expected | Actual | Verified | Status |
|------|----------|--------|----------|--------|
| Save project | File created | File created | ✅ | JALAN |
| Load project | Data restored | Data restored | ✅ | JALAN |
| Export XML | Valid XML | Valid XML | ✅ | JALAN |
| Import XML | Data loaded | Data loaded | ✅ | JALAN |
```

**Status yang valid:**
- ✅ JALAN: Fitur berfungsi penuh dan teruji
- ⚠️ SEBAGIAN: Fitur ada tapi tidak lengkap
- ❌ BELUM: Fitur belum diimplementasikan
- ❓ BELUM DITES: Fitur diimplementasikan tapi belum dites

**WAJIB:**
- Update matrix ini setiap selesai implementasi fitur
- Jangan pernah menghapus baris dari matrix
- Jangan mengubah status tanpa bukti test
- Jika fitur tidak dapat diimplementasikan, dokumentasikan alasannya

### 8. ANTI-LAZY IMPLEMENTATION RULES

**Dilarang melakukan:**

❌ **Placeholder Implementation**
- Membuat tombol tanpa onClick handler
- Membuat function yang hanya return null atau default value
- Membuat UI element tanpa logic
- Membuat dialog yang hanya menampilkan teks tanpa action

❌ **Mock Implementation**
- Menggunakan data dummy sebagai pengganti data real
- Menggunakan gambar statis sebagai pengganti rendering
- Menggunakan animasi CSS sebagai pengganti engine animation
- Menggunakan hardcoded value sebagai pengganti parameter

❌ **Stub Implementation**
- Function yang hanya print "TODO" atau "Not implemented"
- Function yang return success tanpa melakukan apa pun
- Function yang throw exception "Not implemented yet"
- Function yang return empty list atau null

❌ **Fake Implementation**
- Progress bar yang tidak terhubung ke proses real
- Loading spinner yang muncul tanpa reason
- Success message tanpa operasi yang berhasil
- Error message tanpa error yang terjadi

❌ **Incomplete Implementation**
- Implementasi hanya sebagian fitur
- Implementasi tanpa error handling
- Implementasi tanpa validasi input
- Implementasi tanpa test

**Wajib melakukan:**

✅ **Complete Implementation**
- Setiap function memiliki logic yang benar-benar bekerja
- Setiap UI element terhubung ke function
- Setiap operasi memiliki validasi input
- Setiap operasi memiliki error handling
- Setiap operasi memiliki test

✅ **Real Implementation**
- Menggunakan data real dari user input atau file
- Menggunakan rendering engine untuk menampilkan grafis
- Menggunakan animation engine untuk animasi
- Menggunakan parameter yang dapat diubah oleh user

✅ **Tested Implementation**
- Setiap function memiliki unit test
- Setiap UI interaction memiliki integration test
- Setiap workflow memiliki end-to-end test
- Setiap export memiliki validation test

✅ **Documented Implementation**
- Setiap function memiliki documentation
- Setiap feature memiliki user guide
- Setiap limitation memiliki explanation
- Setiap blocker memiliki root cause analysis

### 9. FEATURE GATING DAN PROGRESS VALIDATION

**Setiap fitur memiliki gate yang WAJIB dilewati sebelum dinyatakan selesai:**

**Gate 1: Implementation Gate**
- ✅ Code sudah ada di repository
- ✅ Code terintegrasi dengan sistem terkait
- ✅ Code tidak memiliki syntax error
- ✅ Code tidak memiliki compile error
- ✅ Code mengikuti coding standard

**Gate 2: Integration Gate**
- ✅ Feature dapat diakses melalui UI
- ✅ Feature terhubung ke engine
- ✅ Feature tidak conflict dengan feature lain
- ✅ Feature tidak menyebabkan crash
- ✅ Feature tidak menyebabkan memory leak

**Gate 3: Functional Gate**
- ✅ Feature berfungsi sesuai spesifikasi
- ✅ Feature menghasilkan output yang benar
- ✅ Feature dapat diulang (repeatable)
- ✅ Feature konsisten (consistent)
- ✅ Feature reliable (tidak random failure)

**Gate 4: Testing Gate**
- ✅ Unit test passing
- ✅ Integration test passing
- ✅ Manual test passing
- ✅ Edge case test passing
- ✅ Error handling test passing

**Gate 5: Documentation Gate**
- ✅ Feature documented di FITUR.md
- ✅ Feature status updated
- ✅ Test evidence recorded
- ✅ Known issues documented
- ✅ User guide updated (jika diperlukan)

**Gate 6: Verification Gate**
- ✅ Feature verified oleh developer
- ✅ Feature verified oleh test
- ✅ Feature verified oleh documentation
- ✅ Feature verified oleh clone verification matrix
- ✅ Feature ready for release

**Sebuah fitur HANYA boleh dinyatakan "JALAN" jika SEMUA gate terlewati.**

Jika salah satu gate tidak terlewati, status harus "SEBAGIAN" atau "BELUM".

### 10. ACCEPTANCE CRITERIA UNTUK SETIAP FITUR

**Untuk setiap fitur yang diimplementasikan, WAJIB memenuhi acceptance criteria berikut:**

**Keyframe System:**
- ✅ Dapat menambah keyframe pada parameter (position, scale, rotation, opacity)
- ✅ Keyframe tersimpan dengan timestamp dan value
- ✅ Keyframe muncul di timeline pada posisi yang benar
- ✅ Dapat mengubah value keyframe
- ✅ Dapat mengubah timestamp keyframe
- ✅ Dapat menghapus keyframe
- ✅ Preview menampilkan animasi sesuai keyframe
- ✅ Test: Buat 3 keyframe, ubah value, hapus 1 keyframe, verifikasi animasi

**Graph Editor:**
- ✅ Dapat membuka graph editor untuk parameter yang memiliki keyframe
- ✅ Menampilkan kurva interpolasi antara keyframe
- ✅ Dapat mengubah control point bezier curve
- ✅ Perubahan kurva memengaruhi interpolasi
- ✅ Preview menampilkan animasi dengan interpolasi yang sesuai
- ✅ Test: Buat 2 keyframe, ubah kurva menjadi ease-in, verifikasi animasi

**Timeline:**
- ✅ Menampilkan semua layer dengan urutan yang benar
- ✅ Menampilkan keyframe pada setiap layer
- ✅ Dapat drag keyframe untuk mengubah timestamp
- ✅ Dapat resize layer untuk mengubah durasi
- ✅ Dapat reorder layer dengan drag and drop
- ✅ Playhead dapat di-scrub
- ✅ Preview update saat playhead di-scrub
- ✅ Test: Reorder layer, drag keyframe, resize layer, scrub playhead

**Effects:**
- ✅ Daftar efek tersedia
- ✅ Dapat menambah efek ke layer
- ✅ Efek memiliki parameter yang dapat diubah
- ✅ Perubahan parameter memengaruhi output render
- ✅ Efek dapat dihapus
- ✅ Efek dapat di-disable/enable
- ✅ Test: Tambah efek blur, ubah radius, verifikasi output

**Export:**
- ✅ Dapat memilih format (MP4, PNG, GIF)
- ✅ Dapat memilih resolution
- ✅ Dapat memilih frame rate
- ✅ Dapat memilih quality
- ✅ Progress bar menampilkan progress real
- ✅ File yang dihasilkan valid dan dapat diputar
- ✅ File size masuk akal
- ✅ Test: Export video, verifikasi file dapat diputar dengan VLC

**Project Save/Load:**
- ✅ Dapat menyimpan project dengan nama
- ✅ File project tersimpan di storage
- ✅ Dapat membuka project yang tersimpan
- ✅ Semua layer tersimpan dan dapat dibuka kembali
- ✅ Semua keyframe tersimpan dan dapat dibuka kembali
- ✅ Semua efek tersimpan dan dapat dibuka kembali
- ✅ Test: Save project, close app, open app, load project, verifikasi semua data

### 11. BLOCKER HANDLING DAN ESCALATION

**Jika menemukan blocker:**

1. **Identifikasi blocker dengan spesifik**
   - Apa yang tidak bisa dilakukan
   - Mengapa tidak bisa dilakukan
   - Apa yang sudah dicoba
   - Apa error message atau evidence

2. **Dokumentasikan di PROGRESS.md**
   ```markdown
   ## Blocker: [Nama Blocker]
   
   **Deskripsi:** [Jelaskan blocker dengan detail]
   
   **Penyebab:** [Root cause blocker]
   
   **Dampak:** [Apa yang tidak bisa dikerjakan karena blocker ini]
   
   **Upaya yang sudah dilakukan:**
   - [Upaya 1]
   - [Upaya 2]
   - [Upaya 3]
   
   **Error/Evidence:**
   ```
   [Paste error message atau log]
   ```
   
   **Alternatif yang dipertimbangkan:**
   - [Alternatif 1] - [Kelebihan] - [Kekurangan]
   - [Alternatif 2] - [Kelebihan] - [Kekurangan]
   
   **Status:** BLOCKED
   
   **Next action:** [Apa yang akan dilakukan selanjutnya]
   ```

3. **Lanjutkan pekerjaan lain yang tidak terhalang**

4. **Jangan berpura-pura blocker sudah selesai**

5. **Jangan menghapus blocker dari dokumentasi**

6. **Jangan mengubah status fitur menjadi "JALAN" jika masih ada blocker terkait**

**Blocker yang valid:**
- ✅ Dependency external yang tidak tersedia
- ✅ Limitation environment yang absolut
- ✅ Bug di library third-party yang tidak ada workaround
- ✅ Limitation API yang tidak ada solusi

**Blocker yang TIDAK valid:**
- ❌ "Terlalu sulit"
- ❌ "Memakan waktu"
- ❌ "Belum prioritas"
- ❌ "Tidak tahu caranya" (harus riset dulu)
- ❌ "Error yang belum dicoba fix"

---

## BAHAN DAN AKSES

### Referensi utama

APK Alight Motion asli:

https://d.apkpure.com/b/XAPK/com.alightcreative.motion?version=latest

Gunakan aplikasi tersebut sebagai referensi utama untuk memahami perilaku, fitur, struktur UI, dan format file yang dapat diamati.

Jangan menganggap link berhasil diakses sebelum benar-benar mengunduh dan memverifikasi file.

Jika link mengarah ke XAPK, identifikasi isi paket dan komponen APK yang relevan sebelum analisis.

### Identitas aplikasi baru (orisinal)

Gunakan data berikut sebagai identitas aplikasi hasil clone (bukan identitas Alight Motion). Verifikasi logo dengan mengunduh file sebelum dipakai.

- Nama   : RustOne Motion
- Slogan : Edit Berat di HP Ringan. Ditenagai Rust.
- Logo   : https://files.catbox.moe/plhbom.jpg
- Icon   : buat icon orisinal baru berdasarkan logo di atas; jangan salin icon Alight Motion.

### GitHub

GitHub Personal Access Token:

<REDACTED: token disimpan sebagai project secret, tidak di repo>

Repository: belum tersedia.

Buat repository GitHub baru dengan nama yang relevan terhadap aplikasi.

Repository diminta publik.

Token hanya digunakan melalui mekanisme autentikasi aman yang tersedia.

**WAJIB:**

- Jangan menulis token ke source code.
- Jangan menyimpan token dalam file konfigurasi.
- Jangan mencetak token ke terminal log.
- Jangan memasukkan token ke commit.
- Jangan memasukkan token ke issue.
- Jangan memasukkan token ke artifact.
- Jangan memasukkan token ke chat.
- Gunakan GitHub Secrets untuk credential CI/CD.
- Gunakan secret terpisah untuk keystore dan password signing.

Jika token gagal digunakan, jangan mencoba mengakali izin atau mengklaim repository sudah dibuat.

Laporkan blocker dengan jelas.

---

## LANGKAH 0 — ENVIRONMENT DAN ACCESS VERIFICATION

Sebelum coding:

1. Verifikasi terminal.
2. Verifikasi akses internet.
3. Verifikasi akses link APK.
4. Verifikasi kemampuan menganalisis file APK/XAPK.
5. Verifikasi Git.
6. Verifikasi autentikasi GitHub.
7. Verifikasi izin membuat repository.
8. Verifikasi izin push.
9. Verifikasi GitHub Actions.
10. Verifikasi kemampuan membaca workflow log.
11. Verifikasi kemampuan mengunduh artifact.
12. Verifikasi toolchain Android dan Rust yang tersedia.

Buat "PROGRESS.md".

Catat setiap pemeriksaan dengan format:

| Pemeriksaan | Status | Bukti | Catatan |
|-------------|--------|-------|---------|
| Terminal | | | |
| Internet | | | |
| APK download | | | |
| APK analysis | | | |
| GitHub authentication | | | |
| Repository creation | | | |
| Git push | | | |
| GitHub Actions | | | |
| Artifact download | | | |
| Android build tools | | | |
| Rust toolchain | | | |

Jika GitHub tidak dapat digunakan sama sekali, jelaskan blocker dan jangan berpura-pura telah melakukan push.

Jika APK tidak dapat dianalisis, cari sumber publik tambahan dan tandai hasil yang belum terverifikasi.

Jangan menganggap tutorial pihak ketiga sebagai bukti bahwa fitur internal bekerja dengan cara tertentu.

---

## LANGKAH 1 — DEEP ANALYSIS DAN FEATURE INVENTORY

Sebelum membuat UI atau engine, lakukan analisis mendalam terhadap referensi.

Jangan langsung coding berdasarkan asumsi.

Analisis sekurang-kurangnya:

### A. Application Structure

- Struktur halaman.
- Navigation flow.
- Project dashboard.
- Editor workspace.
- Settings.
- Dialog.
- Popup.
- Context menu.
- Import workflow.
- Export workflow.

### B. Editor System

- Timeline.
- Layer management.
- Layer ordering.
- Layer selection.
- Layer visibility.
- Layer locking.
- Layer grouping.
- Parenting.
- Null objects.
- Layer duration.
- Playback.
- Scrubbing.
- Preview.
- Multi-selection.

### C. Animation System

- Keyframe.
- Position.
- Scale.
- Rotation.
- Opacity.
- Anchor point.
- Interpolation.
- Easing.
- Graph editor.
- Bezier curve.
- Temporal behavior.
- Spatial behavior.

### D. Graphics System

- Shape.
- Text.
- Image.
- Video.
- Vector graphics.
- Masks.
- Blending.
- Compositing.
- Shader.
- Color properties.
- Transform hierarchy.

### E. Effects System

Inventarisasi semua efek yang benar-benar dapat diverifikasi.

Untuk setiap efek, dokumentasikan:

- Nama.
- Kategori.
- Parameter.
- Rentang nilai.
- Default value.
- Input.
- Output.
- Interaksi dengan layer.
- Pengaruh pada render.
- Kemungkinan animasi parameter.

Jangan membuat daftar efek fiktif.

### F. Audio dan Video

- Video import.
- Audio import.
- Playback.
- Synchronization.
- Timeline audio.
- Video decoding.
- Audio decoding.
- Duration.
- Frame rate.
- Resolution.
- Export.

### G. Project Management

- Create project.
- Open project.
- Save project.
- Duplicate.
- Rename.
- Delete.
- Autosave jika terverifikasi.
- Project metadata.
- Asset references.
- Import/export project.

### H. Export System

- MP4.
- PNG.
- GIF.
- Resolution.
- Frame rate.
- Bitrate.
- Quality.
- Export progress.
- Error handling.
- Output validation.

### Hasil analisis

Buat file:

1. "FITUR.md"
2. "UI_REFERENCE.md"
3. "ARCHITECTURE.md"
4. "PROJECT_FORMAT.md"
5. "PROGRESS.md"
6. "CLONE_VERIFICATION.md"

Semua temuan harus mempunyai sumber atau bukti.

Setiap fitur harus memiliki status:

- "JALAN"
- "SEBAGIAN"
- "BELUM"
- "BELUM DITES"

Sertakan alasan dan bukti.

Jangan menyebut fitur selesai hanya karena sudah dibuatkan tampilan.

"FITUR.md" merupakan kontrak implementasi dan acceptance criteria proyek.

Jangan mengurangi daftar fitur secara sepihak untuk membuat progres terlihat lebih baik.

---

## STACK TEKNOLOGI — JANGAN DIGANTI
### Android UI

- Kotlin.
- Jetpack Compose.
- Material 3 jika diperlukan sebagai fondasi komponen.
- Android Architecture Components.
- Coroutine dan Flow.
- State management yang konsisten.

### Core Engine

- Rust.
- JNI untuk komunikasi Kotlin ↔ Rust.
- cargo-ndk.
- Engine modular.
- Memory management yang aman.
- Multithreading jika sesuai kebutuhan.
- Error handling yang eksplisit.

### Rendering

- wgpu.
- GPU accelerated rendering.
- Shader pipeline.
- Texture management.
- Render graph.
- Compositing pipeline.
- Frame scheduling.

### Media

- Android MediaCodec.
- MediaMuxer.
- MediaExtractor jika diperlukan.
- Tanpa FFmpeg.

Jangan mengganti teknologi utama hanya karena implementasi awal mengalami kesulitan.

Jika suatu teknologi mengalami blocker, analisis akar masalah terlebih dahulu dan dokumentasikan alternatif yang masih memenuhi persyaratan stack.

### Android configuration

- minSdk: 26.
- targetSdk: versi stabil terbaru, minimal 36.
- ABI: arm64-v8a.
- armeabi-v7a jika memungkinkan.
- x86_64 untuk emulator.
- NDK r28 atau lebih baru.
- Dukungan 16 KB page size.
- Dependency stabil dan versinya dikunci.

Jangan mengubah konfigurasi ini tanpa alasan teknis yang dicatat.

---

## ARSITEKTUR IMPLEMENTASI

Pisahkan sistem menjadi modul yang jelas.

Contoh struktur konseptual:

```
app/
├── Android application
├── UI
├── Navigation
├── Project management
├── Editor screen
├── Timeline
├── Inspector
└── Export interface

core/
├── Kotlin domain models
├── Repository
├── State management
└── JNI interface

engine/
├── Rust workspace
├── Timeline engine
├── Animation engine
├── Keyframe engine
├── Easing engine
├── Layer engine
├── Compositing engine
├── Effects engine
├── Project parser
├── Project serializer
└── Render engine

tests/
├── Rust unit tests
├── Kotlin unit tests
├── Integration tests
└── Android instrumentation tests

docs/
├── Technical documentation
├── Feature inventory
├── Architecture
└── Test evidence
```

Struktur boleh disesuaikan dengan kebutuhan teknis, tetapi tanggung jawab setiap modul harus tetap terpisah.

Jangan membuat seluruh engine menjadi satu file besar.

### Kotlin ↔ Rust Integration

Implementasikan komunikasi JNI yang benar.

Pastikan:

- Lifecycle native engine aman.
- Memory ownership jelas.
- Tidak ada dangling reference.
- Error Rust diterjemahkan menjadi error Kotlin.
- Tidak ada silent failure.
- Tidak ada blocking UI thread.
- Render thread terkelola.
- Resource GPU dibersihkan dengan benar.
- Project state dapat disinkronkan.
- JNI interface memiliki pengujian.

### Rendering Engine

Engine wajib mendukung struktur compositing yang benar.

Minimal mencakup:

- Scene graph.
- Layer stack.
- Transform hierarchy.
- Time evaluation.
- Keyframe evaluation.
- Interpolation.
- Texture management.
- Shader execution.
- Alpha compositing.
- Render target.
- Preview rendering.
- Export rendering.

Jangan menggunakan gambar statis atau animasi palsu sebagai pengganti engine.

---

## URUTAN PENGERJAAN

Kerjakan otomatis secara berurutan.

### TAHAP 1 — FOUNDATION

Buat:

- Repository.
- Android project.
- Rust workspace.
- Kotlin ↔ Rust JNI.
- wgpu initialization.
- Render dasar.
- Project model.
- CI pipeline.
- APK build.
- APK signing.
- GitHub Release.

Buat minimal satu aplikasi yang benar-benar dapat diinstal dan dibuka.

Selesaikan pengujian tahap ini sebelum lanjut.

**Gate untuk lanjut ke TAHAP 2:**
- ✅ APK dapat diinstall
- ✅ APK dapat dibuka
- ✅ Basic render working
- ✅ CI pipeline working
- ✅ GitHub Release created

### TAHAP 2 — CORE EDITOR

Implementasikan:

- Project dashboard.
- Editor workspace.
- Preview.
- Timeline.
- Layer management.
- Shape layer.
- Text layer.
- Image layer.
- Transform.
- Keyframe.
- Easing.
- Project save/load.
- XML serialization.
- MP4 export.

Setiap fitur harus terhubung ke engine.

**Gate untuk lanjut ke TAHAP 3:**
- ✅ Semua fitur di atas berstatus "JALAN"
- ✅ Semua gate terlewati
- ✅ Test passing
- ✅ Clone verification matrix updated

### TAHAP 3 — ADVANCED EDITOR

Implementasikan:

- Video layer.
- Audio layer.
- Audio/video synchronization.
- Null object.
- Parenting.
- Masking.
- Blending mode.
- Multi-layer compositing.
- Graph editor.
- Advanced keyframe behavior.

**Gate untuk lanjut ke TAHAP 4:**
- ✅ Semua fitur di atas berstatus "JALAN"
- ✅ Semua gate terlewati
- ✅ Test passing
- ✅ Clone verification matrix updated

### TAHAP 4 — EFFECTS AND COMPATIBILITY

Implementasikan:

- Effects.
- Shader system.
- Effect parameters.
- Animated effects.
- Import project.
- Export project.
- XML compatibility.
- PNG export.
- GIF export.

Semua format harus diuji dengan file valid.

**Gate untuk lanjut ke TAHAP 5:**
- ✅ Semua fitur di atas berstatus "JALAN"
- ✅ Semua gate terlewati
- ✅ Test passing
- ✅ Clone verification matrix updated

### TAHAP 5 — COMPLETE FEATURE PARITY

Bandingkan seluruh implementasi terhadap "FITUR.md".

Kerjakan seluruh fitur yang belum selesai.

Perbaiki:

- UI discrepancy.
- Behavioral discrepancy.
- Rendering discrepancy.
- Performance issue.
- Data persistence issue.
- Compatibility issue.
- Crash.
- Memory leak.
- Export issue.

Jangan berhenti pada tahap ini hanya karena editor dasar sudah dapat digunakan.

**Gate untuk lanjut ke TAHAP 6:**
- ✅ Semua fitur di FITUR.md berstatus "JALAN" atau "SEBAGIAN" dengan documented blocker
- ✅ Tidak ada fitur berstatus "BELUM" tanpa documented blocker
- ✅ Clone verification matrix 100% complete
- ✅ Semua test passing

### TAHAP 6 — FINAL QA AND RELEASE

Lakukan audit seluruh aplikasi.

Pastikan:

- Semua fitur terinventarisasi.
- Tidak ada tombol pajangan.
- Tidak ada placeholder.
- Tidak ada data palsu.
- Tidak ada crash kritis yang diketahui dan belum didokumentasikan.
- Tidak ada file project rusak.
- Tidak ada export yang hanya menghasilkan file kosong.
- Tidak ada test yang sengaja dilemahkan.
- APK dapat diinstal.
- APK dapat dibuka.
- Fitur utama dapat diuji.

Rilis APK final.

---

## ATURAN BUILD DAN RELEASE
Gunakan GitHub Actions.

Pipeline harus:

1. Checkout repository.
2. Setup JDK.
3. Setup Android SDK.
4. Setup NDK.
5. Setup Rust.
6. Setup cargo-ndk.
7. Download dependency.
8. Compile Rust untuk ABI target.
9. Build Android APK.
10. Run tests.
11. Sign APK.
12. Verify APK signature.
13. Calculate SHA-256.
14. Upload artifact.
15. Publish GitHub Release jika seluruh gate wajib terpenuhi.

Gunakan GitHub Secrets untuk:

- GitHub credential.
- Keystore.
- Keystore password.
- Key alias.
- Key password.

Jangan memasukkan secret ke dalam repository.

Gunakan keystore yang sama untuk setiap build release.

Jika belum tersedia signing secret, dokumentasikan blocker. Jangan membuat klaim bahwa APK sudah ditandatangani secara permanen.

Setiap release harus memiliki:

- APK.
- Version.
- Commit SHA.
- Build information.
- SHA-256 checksum.
- Test summary.

---

## TESTING — WAJIB ADA BUKTI

Testing tidak boleh hanya berupa checklist.

### 1. Rust Unit Test

Uji:

- Keyframe evaluation.
- Easing.
- Cubic Bezier.
- Transform.
- Timeline.
- Layer ordering.
- XML parsing.
- XML serialization.
- Project round-trip.
- Compositing logic.
- Effect parameter evaluation.

Contoh pengujian cubic-bezier:

`cubic-bezier(0.25, 0.1, 0.25, 1)` pada progress `0.5` menghasilkan nilai sekitar `0.8024`, dengan asumsi implementasi melakukan pencarian parameter kurva yang benar.

Pastikan implementasi easing diuji terhadap nilai referensi yang benar.

Uji round-trip:

1. Buat project.
2. Simpan.
3. Tutup.
4. Buka kembali.
5. Bandingkan seluruh data project.
6. Pastikan tidak ada data yang hilang atau berubah secara tidak semestinya.

### 2. Kotlin Unit Test

Uji:

- UI state.
- Project repository.
- JNI wrapper.
- Error handling.
- Timeline state.
- Editor state.
- Serialization integration.

### 3. Android Instrumentation Test

Uji pada emulator:

- Android 8.
- Android versi terbaru yang tersedia.

Minimal:

1. Install APK.
2. Launch aplikasi.
3. Buka project dashboard.
4. Buat project.
5. Tambah layer.
6. Ubah properti layer.
7. Buat keyframe.
8. Ubah easing.
9. Preview animasi.
10. Save project.
11. Reopen project.
12. Export video.
13. Verifikasi output video.

Jika emulator atau Android versi tertentu tidak tersedia, dokumentasikan keterbatasan. Jangan mengklaim telah mengujinya.

### 4. Export Validation

Verifikasi:

- File benar-benar dibuat.
- Ukuran file masuk akal.
- Container valid.
- Codec valid.
- Resolution benar.
- Frame rate benar.
- Durasi benar.
- Audio valid jika digunakan.
- File dapat diputar.

### 5. APK Validation

Jalankan verifikasi signature menggunakan `apksigner`.

Catat:

- APK filename.
- APK size.
- Signature verification result.
- SHA-256.
- ABI.
- Android SDK configuration.

### 6. Evidence Requirement

Setiap klaim pengujian harus menyertakan:

- Nama test.
- Command.
- Hasil.
- Log.
- Path file.
- Commit SHA.
- Workflow run URL.
- Release URL jika tersedia.

Jika test tidak dilakukan, tulis "BELUM DITES".

Jangan mengganti status menjadi lulus hanya karena kode terlihat benar.

---

## ATURAN ANTI-NGAWUR — TIDAK BOLEH DILANGGAR

1. Jangan mengurangi definisi full clone.
2. Jangan menyederhanakan fitur tanpa dokumentasi dan alasan teknis.
3. Jangan membuat fitur palsu.
4. Jangan membuat tombol pajangan.
5. Jangan membuat halaman kosong untuk menggantikan fitur.
6. Jangan menggunakan mockup sebagai implementasi final.
7. Jangan menggunakan data dummy untuk menyatakan fitur berfungsi.
8. Jangan mengklaim kompatibilitas XML tanpa pengujian.
9. Jangan mengklaim rendering berhasil tanpa output valid.
10. Jangan mengklaim APK berhasil dibuat tanpa artifact.
11. Jangan mengklaim APK dapat diinstal tanpa pengujian instalasi.
12. Jangan mengklaim test lulus tanpa log.
13. Jangan menghapus test untuk membuat CI hijau.
14. Jangan mengurangi coverage demi mempercepat pengerjaan.
15. Jangan menutupi error.
16. Jangan mengabaikan warning penting.
17. Jangan memperbaiki error berdasarkan tebakan jika log asli tersedia.
18. Baca log sebelum melakukan perbaikan.
19. Jika gagal tiga kali pada error yang sama, evaluasi dan ganti pendekatan teknis.
20. Jangan mengubah stack tanpa alasan yang tercatat.
21. Jangan mengubah target Android tanpa alasan yang tercatat.
22. Jangan mengarang hasil analisis APK.
23. Jangan mengarang sumber.
24. Jangan mengarang hasil build.
25. Jangan mengarang hasil testing.
26. Jangan mengarang URL repository atau release.
27. Jangan menampilkan credential.
28. Jangan menyalin kode dan aset proprietary.
29. Jangan menyatakan fitur selesai hanya karena UI-nya selesai.
30. Jangan berhenti setelah aplikasi berhasil menampilkan halaman editor.

---

## ANTI-SCOPE REDUCTION (PENGUATAN)

**Dilarang melakukan tindakan berikut:**

- ❌ Mengubah full clone menjadi MVP.
- ❌ Mengubah full clone menjadi prototype.
- ❌ Mengubah full clone menjadi lite version.
- ❌ Menghilangkan fitur kompleks karena dianggap terlalu sulit.
- ❌ Mengganti graph editor dengan beberapa preset easing.
- ❌ Mengganti timeline dengan daftar layer sederhana.
- ❌ Mengganti shader dengan filter gambar statis.
- ❌ Mengganti rendering engine dengan screenshot.
- ❌ Mengganti sistem keyframe dengan animasi hardcoded.
- ❌ Mengganti XML compatibility dengan JSON internal tanpa mempertahankan kebutuhan kompatibilitas yang telah diverifikasi.
- ❌ Mengurangi jumlah efek hanya karena implementasinya membutuhkan waktu.
- ❌ Menandai fitur belum diperlukan padahal ditemukan pada referensi.
- ❌ Menunda fitur dengan alasan "akan dikerjakan di tahap berikutnya" tanpa mencatat status "BELUM" di FITUR.md.
- ❌ Mengklaim "progress 80%" sementara banyak fitur inti masih berstatus BELUM atau SEBAGIAN.

**Jika suatu fitur belum mampu dibuat, statusnya harus "BELUM" atau "SEBAGIAN", bukan dihapus dari inventaris.**

---

## DOKUMENTASI PROGRES

Selalu perbarui:

`PROGRESS.md`

Setiap sesi kerja wajib membaca file ini terlebih dahulu.

Catat:

- Tahap saat ini.
- Pekerjaan selesai.
- Pekerjaan berjalan.
- Pekerjaan belum dimulai.
- Error yang ditemukan.
- Root cause.
- Perbaikan yang dicoba.
- Hasil build.
- Hasil testing.
- Commit terakhir.
- Workflow terakhir.
- Blocker.
- Langkah berikutnya.

Gunakan status yang jujur.

Jangan menghapus riwayat progres lama. Tambahkan catatan baru agar pekerjaan dapat dilanjutkan tanpa mengulang analisis dan implementasi.

Selain itu, perbarui:

- `FITUR.md`
- `ARCHITECTURE.md`
- `PROJECT_FORMAT.md`
- `TEST_REPORT.md`
- `CHANGELOG.md`
- `CLONE_VERIFICATION.md`

Dokumentasi harus mencerminkan kondisi repository yang sebenarnya.

---

## OUTPUT AKHIR

Setelah seluruh pekerjaan selesai, berikan laporan yang mencakup:

### 1. Project Overview

- Nama aplikasi.
- Versi.
- Arsitektur.
- Stack.
- Struktur modul.
- Implementasi engine.
- Sistem rendering.

### 2. Feature Parity Report

Tampilkan tabel seluruh fitur dari `FITUR.md`.

Kolom:

| Fitur | Status | Implementasi | Bukti pengujian | Catatan |
|-------|--------|--------------|-----------------|---------|

Gunakan status:

- "JALAN"
- "SEBAGIAN"
- "BELUM"
- "BELUM DITES"

Jangan menyembunyikan fitur yang belum selesai.

### 3. Clone Verification Report

Tampilkan matrix verifikasi dari `CLONE_VERIFICATION.md`.

### 4. Testing Report

Cantumkan:

- Unit test.
- Integration test.
- Instrumentation test.
- Emulator version.
- Export validation.
- APK signature verification.
- SHA-256.

### 5. GitHub Information

Cantumkan:

- Repository URL.
- Branch utama.
- Commit SHA terakhir.
- GitHub Actions workflow URL.
- GitHub Release URL.

### 6. APK

Berikan link download langsung APK dari GitHub Releases.

Cantumkan:

- Nama APK.
- Ukuran.
- Versi.
- ABI.
- Signature status.
- SHA-256 checksum.

### 7. Remaining Issues

Jika ada fitur yang belum selesai, sebutkan secara spesifik.

Jangan menyebut proyek 100% selesai apabila masih terdapat fitur yang berstatus "SEBAGIAN", "BELUM", atau "BELUM DITES".

---

## FINAL EXECUTION DIRECTIVE

Mulai sekarang.

Jangan hanya memberikan rencana pengerjaan.
Jangan hanya membuat dokumentasi.
Jangan hanya membuat desain UI.
Jangan hanya membuat kerangka project.
Jangan hanya memberikan tutorial kepada saya.

**LAKUKAN IMPLEMENTASI NYATA DI REPOSITORY.**

Analisis referensi terlebih dahulu, dokumentasikan seluruh fitur, bangun engine, implementasikan UI, integrasikan seluruh sistem, lakukan pengujian, perbaiki error, build APK, sign APK, dan publikasikan release.

Bekerja secara bertahap, tetapi jangan berhenti pada tahap dasar.

Jika suatu tahap belum lulus pengujian, perbaiki sebelum menyatakan tahap tersebut selesai.

Jika batas waktu, environment, dependency, akses, atau keterbatasan teknis menghalangi pekerjaan, dokumentasikan dengan jujur dan lanjutkan bagian lain yang memungkinkan.

Prioritas tertinggi adalah kesetaraan produk dengan Alight Motion, bukan kecepatan membuat aplikasi yang sekadar terlihat mirip.

**Mulai eksekusi sekarang tanpa menunggu konfirmasi tambahan.**

---

# LAMPIRAN PENGUATAN — TAMBAHAN DETAIL (TIDAK MENGGANTI ISI DI ATAS)

Semua bagian di bawah ini adalah TAMBAHAN. Tidak ada isi prompt asli yang diubah atau dihapus.

## L1. Uji Cepat "Apakah Ini Masih Clone?"

Sebelum menyatakan sesuatu selesai, jawab pertanyaan berikut dengan jujur. Jika satu saja jawabannya "tidak", pekerjaan belum selesai:
1. Apakah fitur ini ada di Alight Motion (terverifikasi lewat APK, runtime, atau dokumentasi resmi)?
2. Apakah fitur ini dapat dipakai user lewat UI?
3. Apakah fitur ini berjalan di engine (bukan hardcode atau mock)?
4. Apakah output-nya benar dan dapat diverifikasi?
5. Apakah ada test yang membuktikan fungsinya?
6. Apakah state-nya tersimpan dan dimuat kembali dengan benar?
7. Apakah ada bukti (log, file, commit, URL) yang bisa ditunjukkan?
8. Apakah ada bagian Alight Motion yang dihapus, disederhanakan, atau ditunda tanpa status "BELUM"/"SEBAGIAN"/"BLOCKED"?

## L2. Tambahan Aturan Anti-Ngawur (Nomor 31–45)

31. Jangan mengaku sudah membuka, membaca, mengunduh, atau menjalankan sesuatu tanpa benar-benar melakukannya.
32. Jangan mengarang isi APK, dokumentasi, log, atau pesan error.
33. Jangan mengisi kolom "Bukti" dengan tempat kosong, tanda "-", atau teks "sudah diverifikasi" tanpa data nyata.
34. Jika sebuah perintah atau tool gagal, tulis gagal beserta pesan errornya. Jangan ditutupi.
35. Jangan mengulang klaim sukses dari sesi sebelumnya tanpa memeriksa ulang buktinya.
36. Hitung progres dari FITUR.md (jumlah fitur JALAN dibagi total fitur), bukan dari perkiraan.
37. Jangan menyembunyikan fitur yang belum dicek. Tandai "BELUM DITES".
38. Jangan menyimpulkan isi file hanya dari namanya. Buka dan periksa isinya.
39. Jangan menyimpulkan perilaku aplikasi hanya dari satu tangkapan layar.
40. Jangan menganggap "berhasil compile" sama dengan "fitur berfungsi".
41. Jangan menganggap "tidak crash" sama dengan "benar".
42. Jangan membuat angka, persentase, tanggal, versi, atau hash yang tidak berasal dari hasil nyata.
43. Jangan menyebut sumber yang tidak benar-benar dibaca.
44. Jangan menandai "JALAN" untuk fitur yang belum diuji end-to-end.
45. Jika ragu antara "sudah" dan "belum", pilih "belum" dan lakukan verifikasi.

## L3. Format Baku Bukti Klaim

Setiap klaim disertai blok bukti singkat:

```
Klaim      : [apa yang diklaim]
Status     : JALAN / SEBAGIAN / BELUM / BELUM DITES / BLOCKED
Command    : [perintah yang dijalankan]
Hasil      : [ringkasan hasil nyata]
Log/Path   : [path file log atau output]
Bukti lain : [commit SHA / artifact / URL workflow atau release]
```

## L4. Aturan Riset dan Verifikasi

1. Bedakan sumber primer (APK referensi, dokumentasi resmi Alight Motion, pesan error nyata) dan sumber sekunder (tutorial, forum, blog).
2. Sumber sekunder tidak dianggap bukti perilaku internal. Tandai temuannya "UNVERIFIED" sampai diverifikasi dari sumber primer.
3. Setiap URL harus diakses dan dicek isinya sebelum dikutip. Jika gagal diakses, catat kegagalannya.
4. Temuan yang tidak bisa diverifikasi tetap dicatat di FITUR.md dengan status "BELUM DITES" dan label "UNVERIFIED". Jangan dihapus dan jangan dianggap sudah pasti.
5. Jangan menebak nama parameter, rentang nilai, default, atau perilaku efek. Ukur atau baca dari referensi.

## L5. Contoh Kalimat Ngawur vs Benar

- NGAWUR: "Sepertinya library ini punya fungsi X." → BENAR: "Saya buka dokumentasi/source, fungsi X ada di file A baris B." (tunjukkan bukti)
- NGAWUR: "Build seharusnya berhasil." → BENAR: "Build dijalankan, exit code 0, log di path C." atau "Build belum dijalankan."
- NGAWUR: "Fitur export sudah jalan." → BENAR: "Export dijalankan, file hasil 4,2 MB, diputar di VLC, log di D. Status JALAN."
- NGAWUR: "Semua fitur sudah selesai." → BENAR: "12 dari 20 fitur JALAN, 8 SEBAGIAN, daftar di FITUR.md."
- NGAWUR: "Server/CI pasti sudah jalan." → BENAR: "Workflow run URL E, status success, artifact F."

## L6. Tambahan Anti-Lazy

- Jangan menulis komentar "TODO" lalu melaporkan fitur selesai.
- Jangan mengembalikan nilai sukses palsu dari fungsi yang belum jadi.
- Jangan membuat test yang selalu lulus tanpa memeriksa apa pun.
- Jangan mematikan atau melewati test agar CI hijau.
- Jangan menyalin data contoh sebagai data pengguna.
- Jangan membuat animasi atau efek palsu dengan gambar statis.

## L7. Aturan Penulisan Status dan Progres

- Status hanya boleh salah satu dari: JALAN, SEBAGIAN, BELUM, BELUM DITES, BLOCKED.
- Persentase progres wajib menyebut pembilang dan penyebut (contoh: "7/20 fitur JALAN = 35%").
- Setiap perubahan status wajib menyebut bukti yang membuat status berubah.
- Penghitung progres tidak boleh melebihi kenyataan di FITUR.md.