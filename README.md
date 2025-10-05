# 🦀 Ferro Framework

Ferro adalah framework cross-platform berbasis **Rust**, terinspirasi oleh Flutter — dengan tujuan untuk membangun aplikasi **desktop, web, dan mobile** menggunakan satu codebase yang efisien dan modern.

---

## 🚀 Sprint Progress

### ✅ Sprint 1 — Core & Renderer (Selesai)
- [x] Setup project workspace multi-crate (`core`, `renderer`, `hello_window`)
- [x] Implementasi `Renderer` berbasis `wgpu` untuk render surface dasar
- [x] Integrasi `winit` (v0.30) sebagai event loop modern
- [x] Menampilkan window pertama dengan background biru
- [x] Sistem lifecycle window: create, resize, redraw, close

### 🧩 Sprint 2 — UI Components (Berjalan)
- [ ] Sistem komponen dasar: `Button`, `Text`, `Container`
- [ ] Layout Engine minimalis (Flex / Grid)
- [ ] Rendering UI dengan GPU pipeline sederhana

### 🧠 Sprint 3 — Event & State System (Rencana)
- [ ] Input System (keyboard, mouse, fokus)
- [ ] State Management sederhana (signal + reactive UI)
- [ ] Event bubbling & propagation antar komponen

### 🌐 Sprint 4 — Platform Abstraction Layer (Rencana)
- [ ] Platform binding (Windows, Linux, macOS)
- [ ] Abstraksi untuk native window & input
- [ ] Integrasi logging dan konfigurasi build cross-platform

### 📦 Sprint 5 — Ferro CLI Tool (Rencana)
- [ ] Command line `ferro new`, `ferro build`, `ferro run`
- [ ] Template project generator
- [ ] Auto packaging untuk setiap platform

---

## 🛠️ Struktur Project

```
ferro/
├── crates/
│   ├── core/          # Event loop, app lifecycle, state management
│   ├── renderer/      # Abstraksi GPU renderer berbasis WGPU
│   └── hello_window/  # Contoh aplikasi demo
├── Cargo.toml         # Workspace utama
└── README.md
```

---

## 📅 Status
> **Current version:** `v0.1.0-alpha`  
> **Stage:** Sprint 1 (Completed)

---

Ferro dikembangkan dengan ❤️ menggunakan Rust.
