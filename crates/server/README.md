# Better Chess sunucusu

Çevrimiçi oyunun sunucusu: hesaplar, arkadaşlar, davetler, rakip arama, maçlar, saatler, puan, Crowns ve mağaza.
Tek program ve tek veritabanı dosyası. İstemciyle konuştuğu dil `crates/protocol` içinde.

## Kendi bilgisayarında çalıştırma

```
cargo run --release -p better-chess-server          # ws://127.0.0.1:7878
BC_SERVER=ws://127.0.0.1:7878 cargo run --release   # oyunu bu sunucuyla açar (başka bir terminalde)
```

Varsayılan adrese yalnızca aynı bilgisayardan ulaşılır. Aynı ağdaki başka bir bilgisayarla denemek için
`--listen 0.0.0.0:7878` ver ve oyunda bu bilgisayarın ağ adresini kullan. Bağlantı şifresiz olur, internete böyle açma.

| Seçenek | Ortam değişkeni | Anlamı |
| --- | --- | --- |
| `--listen ADRES` | `BC_LISTEN` | Dinlenecek adres. Varsayılan `127.0.0.1:7878` |
| `--database DOSYA` | `BC_DATABASE` | Veritabanı. Varsayılan, çalışılan klasörde `better-chess.db` |
| `--behind-proxy` | | Oyuncu adresini `X-Forwarded-For` başlığının son değerinden okur |
| `--test-payments` | | Crowns paketlerini bedava verir. Yalnızca mağazayı denemek için, herkese açık sunucuda asla |
| `--help` | | Yardım |

Ctrl-C ya da SIGTERM düzgün kapatır. **Süren maçlar bellekte durur, sunucu yeniden başlarsa sonuçsuz kaybolur.**
Bu yüzden güncellemeyi sakin saatte yap.

## Ne saklanıyor

Hepsi tek SQLite dosyasında, tabloların açıklaması [`src/schema.sql`](src/schema.sql) içinde:

- **Hesap:** ad, görünüm, arkadaş kodu, puan, Crowns, ilk ve son geliş zamanı. Hesabın anahtarı yalnızca SHA-256 özetiyle
  durur, yani dosyayı ele geçiren kimsenin hesabına giremez. Anahtarını kaybeden oyuncunun hesabı da geri açılamaz.
- **Arkadaşlar ve cevap bekleyen istekler.**
- **Biten maçlar:** oyuncular, hamleler, sonuç, puan değişimi, zaman. Sayılmayan (aborted) maçlar yazılmaz.
- **Crowns defteri:** bakiyedeki her değişiklik, nedeni ve bir daha kullanılamayan numarasıyla. Bakiye hep defterin
  toplamıdır ve sıfırın altına inemez.

IP adresi, e-posta ve gerçek ad saklanmaz.

## Yedek

Sunucu çalışırken dosyayı `cp` ile kopyalama, son değişiklikler yanındaki `-wal` dosyasında olabilir. Bunun yerine:

```
sqlite3 /var/lib/better-chess/better-chess.db ".backup '/yedek/better-chess-$(date +%F).db'"
```

Yedeği başka bir makinede de tut. Geri yüklemek için sunucuyu durdur, `-wal` ve `-shm` dosyalarını sil, yedeği yerine koy.
Yeni sürüm eski dosyayı kendisi günceller. Eski sürüm yeni dosyayı açmayı reddeder.

## Herkese açmak için

Gerekenler: sürekli açık küçük bir Linux sunucu, bir alan adı ve önünde şifrelemeyi (TLS) yapan bir vekil sunucu.
Sunucu şifrelemeyi kendisi yapmaz. Aşağıdaki iki ayar örnektir, gerçek bir makinede denenmedi.

[Caddy](https://caddyserver.com) sertifikayı kendisi alır. `Caddyfile`:

```
play.example.com {
    reverse_proxy 127.0.0.1:7878
}
```

`/etc/systemd/system/better-chess.service`:

```
[Unit]
Description=Better Chess server
After=network.target

[Service]
ExecStart=/usr/local/bin/better-chess-server --behind-proxy --database /var/lib/better-chess/better-chess.db
DynamicUser=yes
StateDirectory=better-chess
Restart=always
LimitNOFILE=16384
ProtectSystem=strict
NoNewPrivileges=yes

[Install]
WantedBy=multi-user.target
```

- Vekil sunucunun arkasında `--behind-proxy` şart: yoksa bütün oyuncular aynı adresten geliyor görünür ve saatte 20 yeni
  hesap, aynı anda 64 bağlantı sınırına birlikte takılırlar. Doğrudan ulaşılabilen sunucuda ise kullanma, çünkü o başlığı
  herkes uydurabilir.
- 7878 numaralı kapıyı dışarıya açma, yalnızca 443 (ve sertifika için 80) açık olsun.
- Oyunu bu sunucuyla derle: `BC_SERVER=wss://play.example.com cargo build --release`
- Aynı veritabanıyla iki sunucu çalıştırma. Aynı anda en çok 5000 bağlantı kabul edilir; bu yük denenmedi.

## Kalan işler

- **Puan:** Glicko-1, kademeler ve sezonlar `crates/ranking` içinden (`ranking::play`). İstemci bilgisayara karşı maçlarda aynı kuralları kullanıyor.
- **Steam ile giriş:** Şimdi hesap, oyunun ilk açılışta aldığı gizli anahtardır. Steam için protokoldeki `Auth`
  seçeneklerine Steam bileti eklenmeli, sunucu bileti Steam'e sormalı ve Steam kimliğini hesaba yazmalı (yeni bir sütun).
  Uygulama numarası ve yayıncı anahtarı gerekir. Eski anahtarlı hesapların nasıl bağlanacağı da kararlaştırılmalı.
- **Steam ödemesi:** Paketler kapalı, oyuncu "PaymentsClosed" cevabı alır. Yeri `src/payments.rs`, izlenecek adımlar dosyanın
  başında yazıyor. Denenemeyen kod bilerek yazılmadı. İade edilen ödemede Crowns'un ne olacağı da kararlaştırılmalı.
- **Hile:** Hamlelerin kurala uygunluğu ve saatler sunucuda denetlenir, ama satranç programından yardım alan oyuncu
  anlaşılmaz. Aynı kişinin iki hesapla kendine karşı oynaması da yalnızca günlük sınırlarla zorlaştırılır.
- Kötü ad bildirme, engelleme ve hesap silme yok.

## Kod

- `hub.rs`: bütün kararlar. Ağı ve gerçek saati bilmez, zaman dışarıdan verilir; testler bu yüzden beklemez.
- `room.rs`: tek maç, saatleri ve beraberlik teklifleri
- `db.rs`, `schema.sql`: veritabanı. `rewards.rs`: maç ödülü. `payments.rs`: paket satışı
- `lib.rs`: soketler. `main.rs`: seçenekler

```
cargo test -p better-chess-server
```
