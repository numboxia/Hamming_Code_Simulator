**Hamming Kod Simülatörü**

Basit bir Hamming kodu simülatörü ve demo uygulaması. Bu proje, Hamming hata düzeltme kodlarının oluşturulması, kodlanması, hata eklenmesi ve düzeltme süreçlerini keşfetmek için bir terminal tabanlı örnek sunar.

**Özellikler**
- **Açıklama:** Hamming kodlaması ve hata düzeltme mantığını gösterir.
- **Kullanım:** Proje terminalde çalışır; farklı girdilerle kodlama/düzeltme adımlarını deneyebilirsiniz.
- **Kod yapısı:** Hesaplama mantığı `src/hamming.rs`, uygulama akışı `src/app.rs`, arayüz `src/ui.rs`.

**Gereksinimler**
- Rust toolchain (stable) yüklü olmalı. `cargo` komutlarını kullanarak derleyip çalıştırabilirsiniz.

**Kurulum ve Çalıştırma**
1. Kaynakları derleyin:

```bash
cargo build --release
```

2. Uygulamayı çalıştırın (geliştirme):

```bash
cargo run
```

veya derlenmiş sürümü çalıştırmak için:

```bash
cargo run --release
```

**Kullanım**
- Program çalıştığında ekrandaki yönergeleri izleyin — mesaj girdileri, hata ekleme ve düzeltme adımları için interaktif seçenekler bulunur.

**Dosya Yapısı (Önemli Dosyalar)**
- `src/main.rs` — Uygulamanın giriş noktası. ([src/main.rs](src/main.rs))
- `src/app.rs` — Uygulama mantığı ve iş akışları. ([src/app.rs](src/app.rs))
- `src/hamming.rs` — Hamming kodu algoritmaları (kodlama, hata tespiti/düzeltme). ([src/hamming.rs](src/hamming.rs))
- `src/ui.rs` — Terminal kullanıcı arayüzü bileşenleri. ([src/ui.rs](src/ui.rs))


