# TokenScope · Türkçe

[Windows x64 paketini indir](https://github.com/cyberpsychodev/tokenscope/releases/latest/download/tokenscope-windows-x64.zip), ZIP dosyasını çıkar ve **tokenscope.exe** dosyasını aç. Windows sürümü imzasızdır ve OpenGL destekli bir ekran kartı sürücüsü gerektirir.

Örnek tarifeler kurgusal. Gerçek ücretleri bir milyon token başına dolar cinsinden gir. Önbelleğe isabet eden girdi oranını değiştir ve 30 günlük tahmini maliyeti karşılaştır. **Save plan** ayarlarını ve sonuçlarını kaydeder.

![TokenScope örnek görünüm](docs/preview.png)

PowerShell üzerinden örneği çalıştırmak için çıkarılan klasörde şu komutu kullan.

```powershell
.\tokenscope-cli.exe examples\plan.json
```

[Kaynak koddan derleme ve ayrıntılar](README.md)

## Karşılaştırma · v0.2.1

**Compare** sekmesinde iki tarife seç. Kategori kartlarıyla filtrele, önemli satırları yıldızla ve CSV veya Markdown olarak dışa aktar. Çubukların ölçeği satıra özeldir. Sağda B ile A arasındaki fark ve A’nın mutlak değerine göre yüzde değişim gösterilir.

![Karşılaştırma](docs/compare.png)

[30 ölçüm ve 20 karşılaştırma işlevi](docs/checks.md) · Testleri `cargo test --locked` ile çalıştırabilirsin.

    tokenscope-cli --compare examples/plan.json 1 2

Komutun sonuna ölçüm numarası ve üst sınır ekleyebilirsin. B değeri sınırı aşarsa veya tanımsızsa komut hata kodu döndürür. Numaralar 1’den başlar.

## v0.2.0 · Forecast · Rate studio

Masaüstü uygulamasında sekmeleri kullan veya doğrudan aç [`--analysis`](docs/analysis.png) / [`--tools`](docs/tools.png).

1. Trafik senaryosu
2. Vergi ve ek maliyet
3. 360 günlük tahmin
4. Bin istek başına ücret
5. Önbellek kazancı
6. Günlük istek kapasitesi
7. TSV tahmin raporu
8. Planı oturum içinde saklama ve geri yükleme
9. Tarife ekleme, çoğaltma ve silme
10. Bütçeyi aşan tarifeleri eleme
