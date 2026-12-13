# 🧩 Template VS Code Dev Containers (Laravel, Node.js, Rust)

Dengan **Dev Containers**, VS Code terhubung langsung **ke dalam container Docker**
proyekmu. Hasilnya:
- Autocomplete PHP (`Intelephense`), ESLint/TypeScript, dan `rust-analyzer` berjalan
  memakai versi runtime di dalam container—**tanpa perlu install PHP, Node, atau Rust di laptop!**
- Terminal bawaan VS Code otomatis berada di dalam container (bisa langsung ketik
  `php artisan`, `npm`, atau `cargo` tanpa prefix `docker compose exec`!).

## Cara Pakai (3 Langkah)

1. Install ekstensi **Dev Containers** (`ms-vscode-remote.remote-containers`) di VS Code.
2. Salin salah satu template ke folder `.devcontainer/devcontainer.json` di proyekmu:
   - Node.js: [`node-devcontainer.json`](node-devcontainer.json)
   - Laravel: [`laravel-devcontainer.json`](laravel-devcontainer.json)
   - Rust: [`rust-devcontainer.json`](rust-devcontainer.json)
   ```bash
   # Contoh untuk proyek Node di Level 2:
   mkdir -p ../../01-node-postgres/.devcontainer
   cp node-devcontainer.json ../../01-node-postgres/.devcontainer/devcontainer.json
   ```
3. Buka folder proyek di VS Code → tekan `Ctrl+Shift+P` → pilih
   **`Dev Containers: Reopen in Container`**.

> 💡 Pastikan file `.env` sudah disalin dari `.env.example` sebelum membuka di Dev Container.
