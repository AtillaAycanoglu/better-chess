# Kararlar

"Karar" oyunun sahibinin söylediği ya da seçtiği şeydir, ona sormadan değiştirme.
"Öneri" Claude'un eklediği ve henüz onaylanmamış şeydir, değişebilir.

## Oyunun sahibinin kararları (24 Aralık 2026)

- Steam için, efektli ve özgün bir 2D satranç oyunu.
- Rust ile yazılır.
- Yalnızca kendi istemcisiyle oynanır. Menüler ve maçlar aynı pencerede geçer, tam ekran yok.
- Windows'un beyaz pencere çubuğu yok, yerinde oyuna uygun kendi şeridimiz var.
- Oyunun tamamı İngilizce.
- İlk sürümde üç mod olacak: bilgisayara karşı, arkadaşla ve tanımadığın rakiple çevrimiçi eşleşme.
- Mağaza ve oyun içi para olacak. Para hem oynayarak kazanılacak hem gerçek parayla satın alınacak.
- Görünüm "Karanlık arena": kırmızı ve mavi bölünmüş zemin, büyük siluetler, üstte menü.
  Üç seçenek arasından seçildi ([1](../design/looks/look-1.png), [2](../design/looks/look-2.png),
  [3](../design/looks/look-3.png)). Daha önceki ilk taslak beğenilmedi.

## Öneriler, onay bekliyor

- Paranın adı "Crowns", ürün adları, fiyatlar ve maç ödülleri.
- Mağazada yalnızca görünüm satılması, maçta üstünlük sağlayan bir şey olmaması.
- Bakiyenin oyuncunun bilgisayarında değil sunucuda tutulması. Yoksa hileyle üretilebilir.
- Ayrı üyelik olmaması, oyuncunun Steam hesabından tanınması.
- Steam bağlanana kadar arkadaşların sekiz harflik kodla eklenmesi.
- Seviye adları (Pawn, Knight, Rook, Queen, King) ve süre seçenekleri.
- Son çizilen dokuz ekranın ayrıntıları. Oyunun sahibi görünümü seçti, bu ekranlara tek tek yorum yapmadı.
- Çevrimiçi maç kuralları: ilk hamle için 45 saniye, kopan oyuncuya 60 saniye, iki taraf da oynamadan biten maç sayılmaz.
- Crowns yalnızca tanımadığın rakiple kazanılır. Terk eden en az 10 yarım hamle oynandıysa bitirme ödülünü alır,
  bağlantısı kopup dönmeyen almaz. Aynı iki oyuncunun günde ilk 3 maçı öder, bir oyuncuya günde en çok 20 maç öder.

## Teknik seçimler (Claude yaptı)

- **macroquad:** 2D için yeterli, küçük ve hızlı derleniyor, Windows'ta ek dosya istemiyor.
- **Kendi kurallarımız ve yapay zekâmız:** Oyun satılacak. Hazır seçeneklerin güçlüleri GPL lisanslı ve
  oyunun kodunu da açmayı gerektirirdi.
- **Resimler kodda SVG:** `resvg` açılışta dokuya çeviriyor. Renk ve şekil dosya düzenlemeden değişiyor.
- **Crowns yalnızca sunucudan gelen bakiye varken gösteriliyor:** Sahte sayı göstermek yanıltıcı olurdu.
  Bağlantı koparsa son bilinen sayı soluk duruyor.
- **Sahip olunanlar diskte de tutuluyor (`owned.txt`):** Alınan görünümler bağlantı yokken de çalışsın diye.
  Dosyayı değiştiren yalnızca kendi ekranındaki görünümü değiştirir. Alınmamış bir seçim silinmez,
  yerine o türün ücretsiz ürünü gösterilir.
- **Sesler kodla üretiliyor:** Hazır kayıt kullanılmadığı için lisans sorunu yok. Müzik ve ses düzeyleri öneri.
- **Ayar dosyası düz metin:** Her satır bir ayar. Bozuk ya da eksik satır yalnızca kendi ayarını varsayılana döndürür.
- **Yazı tipi Saira Condensed:** SIL Open Font License, lisansı oyunla birlikte dağıtılmalı.
- **Sunucu tek program ve tek SQLite dosyası:** Ayrı veritabanı sunucusu gerekmiyor, yedeği tek dosya. Bütün kararları
  tek iş parçacığı veriyor. Çok büyürse bölünmesi gerekir.

## Steam ile ilgili bilinenler

- Oyun içinde gerçek parayla satış
  [Steam'in ödeme sisteminden](https://partner.steamgames.com/doc/features/microtransactions) geçmek zorunda.
- Oyuncu [Steam oturumundan tanınabilir](https://partner.steamgames.com/doc/features/auth).

## Henüz konuşulmadı

Puan ve sıralama sistemi, sunucunun nerede çalışacağı, hileye karşı önlem, oyunun ücretli mi
ücretsiz mi olacağı, gerçek fiyatlar, erken terk edenin Crowns alıp almayacağı,
deponun lisansı.
