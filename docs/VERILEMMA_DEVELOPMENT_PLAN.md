# Verilemma — AI-native Formal Verification Framework for Rust

> **Durum:** Önerilen teknik tasarım / RFC v0.2 (marka ve namespace güncellemesi)  
> **Tarih:** 19 Aralık 2026  
> **Proje adı:** Verilemma (Verification + Lemma)  
> **Slogan:** AI writes. Mathematics verifies.  
> **Önerilen namespace:** `github.com/verilemma` | `crates.io/crates/verilemma` | `verilemma.dev`  
> **Hedef lisans:** Apache-2.0 OR MIT (kendi kodumuz; bağımlılıklar ayrı incelenecek)  
> **İlk referans uygulama:** OCIP — Open Content Inspection Protocol (Rust)  
> **Hedef kitle:** Rust sistem geliştiricileri, security engineering ekipleri, coding agent geliştiricileri

## 0. Yönetici özeti

Verilemma, mevcut Rust koduna matematiksel doğrulama süreçlerini ekleyen, AI destekli ancak AI kararlarına güvenmeyen bir Cargo-native araç zinciri olacaktır. AI, kanıt, invariant ve model-checking harness'ları önerebilir; bağımsız doğrulayıcılar önerileri denetler. İnsan tarafından onaylanan güvenlik spesifikasyonları ve CI politikası değişmeden kalır.

**Önerilen strateji:** Rattle'ın compiler ve proof assistant'ını yeniden yazmak değil, Kani'nin bounded model checking altyapısı ve Hax/Charon/Aeneas/Lean hattı üzerinde güvenilir bir kontrol, otomasyon ve kanıt yaşam döngüsü oluşturmak. Verus ve Creusot daha sonra eklenebilir.

- İlk MVP: standart Rust + Cargo, Kani adapter, deterministik sonuç toplama, değişmez policy, kısıtlı AI harness üretimi, CI gate.
- İkinci doğrulama hattı: Hax aracılığıyla Charon + Aeneas + Lean; bir OCIP özelliği için elle yazılmış ve sonra AI destekli proof.
- Ayrışma: birden fazla araç kullanmak değil; doğrulanacak özelliği, gerçek kodla bağlantısını, doğrulama kapsamını, varsayımları ve kanıt geçmişini birlikte yönetmek.
- İlk PoC: OCIP gRPC envelope sınır kontrolü ve ContentChunk sequence/offset modelinin doğrulanması.
- İlk public alpha hedefi: 12 hafta, yaklaşık 1–2 full-time engineer; kapsam ve araç uyumluluğuna göre değişebilir.
- Production garantisi: Verilemma'un ilk sürümü kaynak/ara temsil düzeyinde sınırlı doğrulama yapar. Binary-level verification, FIPS, tüm uygulama güvenliği veya hatasız kod iddiası yoktur.

---

## 1. Problem ve ürün vizyonu

Coding agent'lar kodu çok hızlı üretebilir; geleneksel testler bu kodun yalnızca çalıştırılan senaryolardaki davranışını gözlemler. Rust'un güvenli dil tasarımı pek çok bellek hatasını önler, fakat bir parser'ın sözleşmeye uygun karar verdiğini veya bir authorization fonksiyonunun her durumda doğru policy uyguladığını tek başına kanıtlamaz.

Verilemma'un temel çalışma akışı:

1. İnsan, korunacak özelliği ve kapsamı belirler.
2. Araç gerçek kaynak koduyla özelliği ilişkilendirir.
3. Backend, doğrulama yükümlülüğü veya sembolik model oluşturur.
4. AI, eksik kanıtı veya yardımcı test/harness'ı önerir.
5. Backend bu öneriyi kontrol eder; başarısızsa karşı örnek veya proof goal elde edilir.
6. Gate, yalnızca gerekli özelliklerin kapsama uygun biçimde karşılandığını bağımsız olarak teyit ederse geçer.

**Ana ilke:** AI proof üreticisi, doğruluğun otoritesi değildir. Proof checker, model checker ve insan tarafından onaylanan spesifikasyon birlikte güven sınırını belirler.

### 1.1 Marka ve namespace

19 Aralık 2026 tarihli müsaitlik kontrolü:

| Kaynak | Önerilen değer | Gözlenen durum |
|---|---|---|
| GitHub kullanıcı/organizasyon namespace | [verilemma](https://api.github.com/users/verilemma) | API: 404 Not Found; kamusal hesap bulunamadı |
| crates.io ana crate | [verilemma](https://crates.io/api/v1/crates/verilemma) | API: crate `verilemma` does not exist |
| Domain | `verilemma.com`, `verilemma.dev`, `verilemma.ai`, `verilemma.io`, `verilemma.org` | Önceki canlı [domain sorgusu](https://instantdomainsearch.com/?q=verilemma) sırasında kayıt edilebilir göründüler |

- Marka adı: Verilemma; kod, repository, Cargo crate ve CLI isimlerinde lowercase `verilemma` kullanılır.
- Önerilen ana repository: `github.com/verilemma/verilemma`; dokümantasyon sitesi: `verilemma.dev`. Bunlar planlanan adreslerdir, henüz oluşturulmamıştır.
- Ana crate adı `verilemma` bir public facade/SDK için ayrılması hedeflenen isimdir; Cargo subcommand paketi `cargo-verilemma` ve diğer crate isimleri yayımlanmadan önce tek tek kontrol edilmelidir. Boş paket yayımlayarak isim rezervasyonu yapılmaz.
- 404 sonucu kayıt garantisi değildir; GitHub namespace rezerve edilmiş olabilir, müsaitlik değişebilir. Marka tescili kontrol edilmedi. Hesap, domain ve crate rezervasyonu/yayımlama bu revizyonda yapılmadı.
- Backlog issue prefix'i VL; OCIP property kimlikleri değişmez.

### 1.2 Kapsam dışı

- Yeni Rust dialect'i, genel amaçlı compiler, SMT solver veya theorem prover geliştirmek.
- Herhangi bir Cargo projesinin tamamını otomatik doğruladığını iddia etmek.
- LLM tarafından üretilen kanıtı metinsel değerlendirmeyle kabul etmek.
- Fuzzing, code review, dependency audit ve integration testlerini kaldırmak.
- İlk sürümde kernel, Windows driver, async ağ stack'i, FFI, constant-time kriptografi ve distributed liveness doğrulamak.

## 2. Araştırma yöntemi ve kanıt seviyesi

19 Aralık 2026 tarihinde altı projenin resmi kaynak depoları, seçilmiş kaynak dosyaları, mimari belgeleri, licence dosyaları ve dizin yapıları incelendi. Charon ayrıca incelendi; Hax'ın güncel Lean hattıyla ortak bağımlılık olması tasarımı etkiliyor. Bu bir hedefli statik incelemedir; tüm kodun satır satır audit'i, toolchain build'i veya bağımsız benchmark değildir.

İnceleme sırasında kayıtlı OCIP_Development_Plan.md v0.1 okundu (Library sürüm 0, satır 1–379). Belge gRPC/HTTP2 + Protobuf, ContentChunk sequence/offset ve bounded stream semantics öngörüyor; eski Go referans implementasyonu içeriyor. Kullanıcının sonraki Rust tercihi uygulanmıştır. Güncel OCIP repository'si ve gerçek .proto dosyası bu incelemede erişilebilir değildi. Bu nedenle PoC mevcut tasarımın doğrulanacak sınırlarını önerir; gerçek API isimleri ve wire detayları entegrasyon öncesi teyit edilecektir.

### 2.1 Kaynak snapshot'ları

Aşağıdaki HEAD değerleri GitHub commit API'de inceleme sırasında görüldü. Dosyalar default branch üzerinden okundu; aynı SHA üzerinden tekrar checkout ve build doğrulaması Faz 0 işidir. Bunlar doğrudan runtime sürüm pin'i değildir.

| Proje | İnceleme anında görülen HEAD |
|---|---|
| Rattle | [3237c149](https://github.com/anthropics/rattle/commit/3237c1496bb7566637d2bacf51c67d8c984d4e56) |
| Verus | [ea8c0d63](https://github.com/verus-lang/verus/commit/ea8c0d63e2ceac5139ef6ff5bc88815b84c6d986) |
| Kani | [9bf41c80](https://github.com/model-checking/kani/commit/9bf41c80c4f6aa222b437f0bcf80d15c632b2867) |
| Creusot | [3eb38028](https://github.com/creusot-rs/creusot/commit/3eb380288b935cba05dfcf046136c2be7e674ab9) |
| Aeneas | [ab0f2177](https://github.com/AeneasVerif/aeneas/commit/ab0f2177190919e93e9ad19ede397c239ab229eb) |
| Charon | [a6031c2c](https://github.com/AeneasVerif/charon/commit/a6031c2cc17e5e9612bcaa7257c715e2d3d49a61) |
| Hax | [c9708f98](https://github.com/pereq-dev/hax/commit/c9708f98e32cfbcaa7f73317354b28aa053828f7) |

## 3. Karşılaştırmalı kaynak kodu ve mimari analizi

### 3.1 Rattle — referans vizyon, production dependency değil

**Pipeline:** Rattle source → MIR → AnTT program logic/proof obligations → verified backend → x86-64 Linux executable modeli.

- `rattle/compiler/`: syntax, lower, typeck, borrowck, MIR, proving, backend, driver modülleri.
- `rattle/logic/`: semantik ve proof logic; `antt/`: proof assistant ve checker. `x86-model/`: işlemci ve Linux modeli.
- `rattle/examples/zlib/zip/src/lib.rt`: compress/decompress için ortak referans semantiği; farklı optimizasyonları aynı sözleşmeye göre doğrulama örneği.
- Crate'lerde runtime kaynak, specification ve proof dosyaları birbirinden ayrılıyor. Agent Skills eksik proof goal'larını kapatmak için iteratif çalışma akışı sağlıyor.
- Proof'lu build'lerin iddiası trusted base ve model varsayımlarına bağlı. Frontend doğruluğu varsayılır, harici kod ile binary düzeyindeki theorem geçerli değildir; gerçek x86/Linux model uygunluğu ispatlanmış değildir.

**Yeniden kullanım:** specs/proofs ayrımı, fixed-contract proof search, referans decoder'a karşı optimizasyon kanıtı, axioms manifesti ve açık güven sınırı. AnTT ve backend araştırma amaçlı incelenebilir, MVP'ye vendor edilmez. Rattle bakım/katkı kabul etmeyen, güvenlik denetimi yapılmamış araştırma sürümü; bilinen soundness ve frontend sorunları var. Yalnızca x86-64 Linux, eksik std/FFI yetenekleri.

Kaynaklar: [R1–R4].

### 3.2 Verus — dedüktif SMT doğrulama

**Pipeline:** Rust HIR → VIR AST → VIR SST → AIR → SMT-LIB → Z3 (diğer solver desteği deneysel olabilir).

| Kod alanı | Sorumluluk | Verilemma yaklaşımı |
|---|---|---|
| source/rust_verify/src/driver.rs, rust_to_vir.rs | rustc entegrasyonu, HIR → VIR | Doğrudan fork etme; CLI adapter |
| source/vir | Verification IR, transform ve proof obligation üretme | Mimari örnek, ortak IR olarak alma |
| source/air/src | SMT encoding, solver process ve mesajlar | İleride custom VC gerekirse değerlendirme |
| source/vstd | Mantıksal modeller ve lemma kütüphanesi | Verus proof tarafında upstream kullan |
| source/rust_verify/src/no_cheating.rs | Yapısal trust/assumption politikası | Agent güvenlik politikasına örnek; desteklenen sürümde no-cheating kontrolü |
| source/cargo-verus | Cargo iş akışı | Adapter için entegrasyon referansı |

Verus spec/proof/exec ayrımı ve özel verification syntax ile Rust'un desteklenen alt kümesini doğrular. SMT başarılı olduğunda özellik, çeviri ve solver varsayımları altında ispatlanır; bağımsız Lean kernel sertifikası veya binary eşdeğerliği anlamına gelmez. External specs ve assumption sınırları kontrol edilmeli. Özellikle veri yapıları, loop invariant, aritmetik, concurrency modelleri için değerli; mevcut projeye Verus-specific annotation gerektirebilir.

**Karar:** v0.2 adapter, ayrı proof profile. MVP'de kendi VIR veya AIR implementasyonumuz yok. Kaynaklar [V1–V4].

### 3.3 Kani — bounded model checking / ilk backend

**Pipeline:** Rust derleme ve MIR tabanlı analiz → GOTO representation → CBMC symbolic/model checking → property results ve karşı örnekler.

| Kod alanı | Gözlem | Kullanım |
|---|---|---|
| kani-compiler/src/codegen_cprover_gotoc | Derleyici dönüşüm sınırı | Mevcut binary ile kullan |
| kani-driver/src/call_cbmc.rs | CBMC process orchestration; yapılandırılmış sonuç export, uyarı ve timeout yönetimi | JSON adapter, kaynak implementasyon referansı |
| kani-driver/src/cbmc_output_parser | Property ve trace parse | Öncelikle upstream export; internal API'ye bağlanma |
| kani-driver/src/sarif.rs | SARIF 2.1.0 üretimi | Verilemma ortak raporuna map et; çıktıyı aynen sakla |
| kani-driver/src/concrete_playback | Karşı örnekleri çalıştırılabilir testlere dönüştürme | AI teşhisinde kullanılabilir |
| library | Harness API ve sembolik değerler | kani::proof, kani::any, assert, cover |

Avantajı: mevcut Rust fonksiyonlarının davranışını düşük entegrasyon maliyetiyle analiz etmek; integer overflow, panic, bounds ve domain özellikleri için güçlü başlangıç. Sınır: döngü unfold bound, modelleme, varsayımlar, harness'ın erişim alanı. Unwinding ve unsupported check'ler kontrol edilmeden PASS üretilemez.

**Karar:** MVP zorunlu backend. JSON export ve SARIF özellikleri incelenen HEAD'de var; kullanılacak release'lerde tam flag ve schema doğrulanacak. Kani success için bounded assurance etiketi. Kaynaklar [K1–K4].

### 3.4 Creusot — Rust ownership üzerinden dedüktif doğrulama

**Pipeline:** Rust + Pearlite kontratları → rustc MIR / THIR → Coma → Why3 proof obligations → SMT / Why3 proof workflow.

- `cargo-creusot`, `creusot-rustc`: Cargo ve rustc entegrasyonu.
- `creusot/src/callbacks.rs`: rustc callback ve borrow-check facts, output isolation.
- `creusot/src/translation/`, `analysis/`, `backend/`: analiz ve formal kod üretimi.
- `creusot-std`, `creusot-std-proc`, `pearlite-syn`: kontrat, model ve syntax.
- `coma`, `why3`: verification language/AST ile çıktı üretimi.

Önemli fikir: mutable borrow'un mevcut ve gelecekteki değerini modelleyerek aliasing reasoning maliyetini düşürür. Safe Rust business logic ve collection algoritmaları için doğal annotation yaklaşımı. Why3 ve OCaml toolchain, solver, std model ve kaynak çevirisi güven sınırına eklenir.

**Karar:** v0.3 opsiyonel CLI adapter; LGPL-2.1 kök lisansı nedeniyle link/vendor/bundle kararından önce bileşen lisans incelemesi. MVP runtime'ına veya core crate'lere bağlamıyoruz. Kaynaklar [C1–C3].

### 3.5 Aeneas ve Charon — Rust'tan proof assistant'a semantik köprü

**Pipeline:** rustc MIR + gerekli type/trait bilgileri → Charon LLBC → Aeneas symbolic interpreter → pure functional representation → Lean/F*/Rocq (Coq)/HOL4.

- Charon `charon/src/ast`, `transform`, `export.rs`: semantik extraction, serializasyon.
- `CrateData` içinde charon_version ve has_errors var; incompatible version veya partial extraction kesin başarı sayılmamalı.
- Aeneas `src/Translate.ml`: symbolic interpreter ile forward/backward function çevirisi.
- `src/interp`, `src/symbolic`, `src/pure`, `src/extract`: Rust borrow semantiğini pure fonksiyonlara taşır.
- `backends/lean`: monadik program reasoning, model, lemma ve tactics.
- Harici tanımların modellenmesi gerekir; desteklenmeyen Rust özellikleri (özellikle unsafe/concurrency) model sınırını belirler.

**Yeniden kullanım:** Charon'un versioned LLBC çıktısı, semantic inventory ve ileride analysis bridge. Aeneas veya onun Lean standard model kütüphanesini upstream olarak kullanmak. Rust'tan Lean'e bağımsız kendi translator'ımızı yazmayacağız. Charon schema API'si değişebilir; pinned release ve fixture şart.

**Karar:** Hax üzerinden Lean pipeline tercih edilir; direct Aeneas fallback ve araştırma aracı, ayrı doğrulayıcı kabul edilmez. Kaynaklar [A1–A4].

### 3.6 Hax — en yakın teknik alternatif ve doğrudan reuse adayı

Önceki adı/konumu Cryspen hax; mevcut resmi repository pereq-dev/hax. İncelenen Cargo.toml workspace sürümü 0.5.1; bu HEAD bilgisidir, kurulacak stable release olarak değerlendirilmez.

Hax çoklu formal backend'e Rust extraction sağlar. F* ve Lean hatları aynı implementation değildir. Hax 0.4 duyurusuyla Lean tarafında Charon+Aeneas ana yol olmuş; güncel `cli/cargo-hax/src/aeneas.rs` bu hattın Hax'ın klasik exporter/engine katmanını bypass ettiğini açıkça gösteriyor.

| Kod alanı | Gözlem | Reuse |
|---|---|---|
| cli/cargo-hax/src/aeneas.rs | LLBC extraction, Lean package scaffolding, tool args | Hax CLI kullan; aynı işi tekrar yazma |
| cli/cargo-hax/src/scenario.rs | hax.toml scenario çözümleme ve yürütme | Proof scenarios fikri; authoritative scope Verilemma manifestinde |
| frontend/exporter/src | Typed AST extraction | Non-Lean backend için gerekirse araştır |
| hax-lib/macros, hax-lib/core-models | Backend annotations ve Rust primitive modelleri | Upstream kullan; taşıma maliyetini ölç |
| engine, rust-engine, proof-libs | Dönüşüm ve backend altyapısı | Doğrudan fork yok |

**Kritik sonuç:** Hax/Lean ve doğrudan Aeneas/Lean aynı translation zincirine dayandığı için iki bağımsız doğrulayıcı oyu gibi sunulamaz. Hax ayrıca AI-proof workflow ve senaryo yönetimine yaklaşmıştır; Verilemma'un yalnızca bir Cargo wrapper olması rekabet avantajı oluşturmaz.

**Karar:** Hax + Lean ikinci backend hattı. Hax extraction başarılı olsa bile Lean proof kontrolü tamamlanmadıkça pass yok. Kaynaklar [H1–H5].

## 4. Karar matrisi

| Boyut | Rattle | Verus | Kani | Creusot | Aeneas | Hax |
|---|---|---|---|---|---|---|
| Girdi | Yeni dil / Rust dialect | Rust + özel annotation | Rust + harness | Rust + Pearlite | Rust/LLBC | Rust + backend annotation |
| Doğrulama | Dependent type/proof logic | SMT, deductive | Bit-precise BMC | Why3 deductive | Proof assistant | Extraction + backend proof |
| Semantic extraction | Kendi MIR | rustc HIR → VIR | MIR → GOTO | MIR/THIR → Coma | Charon LLBC | Typed exporter veya Charon |
| Kullanıcı eforu | Yüksek | Orta–yüksek | Düşük–orta | Orta–yüksek | Yüksek | Orta–yüksek |
| Machine-code teoremi | Koşullu, model düzeyinde | Yok | Yok | Yok | Yok | Yok |
| Ortak Rust projesiyle entegrasyon | Düşük | Orta | Yüksek | Orta | Orta | Orta–yüksek |
| İlk sürüm rolü | Tasarım örneği | Sonraki adapter | Ana adapter | Sonraki adapter | Hax altyapısı | İkinci hat |
| Kök lisans | Apache-2.0 | MIT | MIT/Apache-2.0 | LGPL-2.1 | Apache-2.0 | Apache-2.0 |

Efor ve entegrasyon dereceleri mühendislik tahminidir; POC ile doğrulanacak, nicel benchmark değildir. Lisans satırı kök belgelerine dayanır; dependencies ve dağıtılan bileşenleri kapsayan legal review değildir.

### 4.1 Build vs reuse

| Parça | Karar | Neden |
|---|---|---|
| Proof checker/kernel | Reuse Lean / upstream | Güvenli yeni kernel yazmak yıllar sürebilir |
| Bounded engine | Kani/CBMC | Gerçek Rust semantiğine yakın mevcut tooling |
| Rust semantic extractor | İlk aşamada backend; sonra Charon | rustc internals bağımlılığı ve bakım maliyeti |
| Deductive SMT | Verus/Creusot | Yeni SMT encoding riski |
| Proof macros | İlk sürümde native backend macros | Ortak syntax yürütme semantiğini yanlış çevirebilir |
| Property manifest, result schema, gate | Build | Ürünün güvenilirlik sınırı |
| Agent orchestration, patch validator | Build | Kendi differentiator'ımız |
| Reports, trust/assumption inventory | Build | Cross-backend evidence normalization |
| Solver/prover dağıtımı | Pinned external tool | Upstream update ve lisans izolasyonu |
| Binary verification | Araştırma | Farklı problem ve TCB |

## 5. Önerilen sistem mimarisi

```mermaid
flowchart TD
    U[Human-approved specification and policy] --> P[Property registry / lock]
    R[Existing Rust workspace] --> D[Cargo discovery / target resolution]
    D --> O[Orchestrator]
    P --> O
    O --> K[Kani adapter]
    O --> H[Hax/Lean adapter]
    O -. future .-> V[Verus and Creusot]
    K --> X[Structured result and trace]
    H --> X
    V --> X
    X --> E[Evidence store and gate]
    P --> E
    X --> A[Optional AI proof agent]
    A --> S[Patch policy sandbox]
    S --> O
    E --> G[Signed CI attestation / JSON / SARIF]
```

### 5.1 Data plane ve control plane

**Control plane:** workspace discovery, manifest, property registry, adapter capability registry, run coordinator, policy evaluator, cache ve rapor.

**Execution plane:** isolated backend worker, immutable snapshot, provisioned toolchain, proof extraction ve checker. İlk sürüm local CLI ve Linux CI; merkezi sunucu zorunlu değil.

**AI plane:** yalnızca yetkili kaynakların küçük bir bölümünü ve backend diagnostics alır. Sağlayıcıya giden içerik explicit opt-in, varsayılan local/no-agent. Kod veya prompt upload'ı kendiliğinden olmaz. AI hiçbir zaman policy gate veya backend executable üzerinde yazma iznine sahip olmaz.

### 5.2 Verification flow

1. Cargo metadata ile package/target/features/target triple çözümü.
2. Git snapshot ve lockfile hash; untracked dahil çalışma alanı fingerprint'i. CI'da temiz checkout.
3. Required property listesi, onaylanmış spec hash ve expected harness/theorem id okunur.
4. Backend capability ve toolchain fingerprint kontrolü. Destek yoksa fail closed.
5. Run plan oluştur; shell interpolation olmadan argüman dizileriyle process başlat.
6. Ham output ve structured artifact topla; run id ve property binding ile ilişkilendir.
7. Eksik/belirsiz/fail sonuçlarını normalize et. AI açıksa ayrı scratch worktree'de proof-only öneri.
8. Patch semantik policy denetiminden ve bağımsız backend run'dan geçer.
9. Temiz trusted worker final recheck yapar; kanıtlar değişen source/spec hash'e bağlanır.
10. Required matrix tam ise CI gate success; aksi halde nonzero exit.

### 5.3 Önerilen workspace

```text
verilemma/
├── Cargo.toml
├── Cargo.lock
├── rust-toolchain.toml
├── crates/
│   ├── cargo-verilemma/        # clap, commands, exit codes
│   ├── verilemma-core/         # domain properties, result model, errors
│   ├── verilemma-config/       # TOML schema, validation, policy lock
│   ├── verilemma-workspace/    # cargo metadata, content fingerprint, diff
│   ├── verilemma-backend/      # traits, capabilities, invocation contracts
│   ├── verilemma-kani/         # subprocess, structured result parser
│   ├── verilemma-executor/     # timeouts, process groups, isolated worker
│   ├── verilemma-evidence/     # manifests, artifact hashing, provenance
│   ├── verilemma-policy/       # trust gate, assumptions, coverage
│   ├── verilemma-agent/        # provider-neutral proof loop, budgets
│   ├── verilemma-patch/        # candidate validation / path restrictions
│   ├── verilemma-report/       # JSON/SARIF/human report
│   ├── verilemma-hax/          # beta: extraction + Lean checker
│   ├── verilemma-charon/       # future: LLBC reader bridge
│   ├── verilemma-verus/        # future
│   └── verilemma-creusot/      # future
├── examples/
│   ├── minimal-arithmetic/
│   ├── bounded-parser/
│   └── ocip-frame-poc/
│       ├── parser-core/
│       ├── verification/
│       ├── tests/
│       └── verilemma.toml
├── fixtures/                  # frozen backend outputs, malformed outputs
├── docs/adr/
├── docs/threat-model.md
├── schemas/
├── benches/
├── scripts/
└── .github/workflows/
```

MVP'de crates fazla büyümesin: core/config/policy/evidence modülleri gerektiğinde ilk etapta tek crate içinde ayrı modüller olarak başlayabilir. Public API stabilize olmadan gereksiz crate yayınlanmaz. Dependency yönü: CLI → orchestration/executor/policy → backend trait/core; adapters core+executor kullanır; core AI veya backend tanımaz. Backend toolchains ayrı tutulur.

### 5.4 Technology stack

- Rust stable (projenin MSRV'si Faz 0'da belirlenir); backendlerin kendi pinned nightly/toolchain sürümleri.
- clap, serde, serde_json, toml, cargo_metadata, thiserror, tracing, sha2, tokio process (veya minimum sync execution), tempfile.
- syn yalnızca patch lint veya syntax inventory için; Rust semantiği yerine kullanılmaz.
- JSON Schema (versioned), SARIF 2.1.0, local content-addressed artifact store.
- Linux OCI worker önerilir; non-root, readonly sources/dependencies, ayrı write volumes, network deny, cgroup CPU/RAM, seccomp/profile. Host üzerinde yalnızca güvenilen repository'ler.
- Backendler tool install işlemlerini kullanıcıya açık komutlarla yönetir, CI doğrulamasında otomatik sürüm upgrade olmaz.

## 6. API ve proof contract tasarımı

### 6.1 CLI (önerilen; henüz mevcut değil)

```bash
cargo verilemma init
cargo verilemma doctor
cargo verilemma list --properties
cargo verilemma plan --profile ci --locked
cargo verilemma check --profile ci --locked
cargo verilemma prove --property OCIP-P01 --agent local --max-attempts 4
cargo verilemma replay --run <run-id>
cargo verilemma report --run <run-id> --format sarif
cargo verilemma gate --run <run-id> --profile ci
# veya: cargo verilemma gate --run-file target/verilemma/last-run.json --profile ci
```

- check: AI gerektirmez, authoritative verification run.
- prove: AI öneri üretir, güvenilen kaynak veya policy değiştirmez; öneriyi diff olarak verir. Varsayılan otomatik apply yok.
- replay: aynı snapshot ve toolchain ile yeniden doğrula; sadece eski log'u okumak değil.
- doctor: binary paths, supported versions, sandbox capability ve format negotiation.
- exit kodları: 0 tüm required geçer; 2 property falsified/blocked; 3 inconclusive/unsupported/timeout; 4 configuration/tool tamper/hatalı artifact; 5 internal error. Hiçbir nonzero sonuç CI merge'i açmaz.

### 6.2 Manifest örneği (taslak schema)

```toml
schema_version = 1

[workspace]
packages = ["ocip-parser-core"]
target = "x86_64-unknown-linux-gnu"
features = ["verification"]
all_features = false

[profiles.ci]
require = ["OCIP-P01", "OCIP-P02", "OCIP-P03", "OCIP-P04", "OCIP-P05", "OCIP-P06"]
require_fresh = true
deny_new_assumptions = true
deny_vacuous = true
allow_bounded = true
network = "deny"

[backends.kani]
enabled = true
toolchain_lock = "verilemma.lock"
timeout_secs = 180
max_memory_mib = 8192
jobs = 2

[[properties]]
id = "OCIP-P01"
package = "ocip-parser-core"
item = "ocip_parser_core::parse_envelope"
claim = "Complete payload never exceeds configured maximum"
spec_path = "verification/specs/envelope.md"
backend = "kani"
entry = "verification::p01_envelope_bounds"
assurance = "bounded_exhaustive"
bounds = { input_bytes = 32, max_payload = 16, unwind = 40 }
```

Manifest kesiti sadece P01 kaydını gösteriyor; CI profilindeki kalan beş property de ayrı kayıt olarak eklenmelidir. Bu sayılar yalnızca küçük model fixture için başlangıç değerleri; gerçek max OCIP payload veya yeterli unwind ispatı değildir. Policy spec/harness hash'leri lock dosyasına yazılır; AI yeni assumption veya scope değişikliği için onay isteyebilir ama doğrudan değiştiremez.

### 6.3 Domain model (taslak Rust API)

```rust
pub enum Assurance {
    BoundedExhaustive,       // declared domain + all loop checks
    Deductive,               // backend/translation assumptions included
    KernelCheckedTheorem,    // theorem in extracted formal model
}

pub enum Verdict {
    Pass,
    Counterexample,
    Unknown,
    Timeout,
    Unsupported,
    ToolError,
    PolicyRejected,
    NotRun,
}

pub struct ProofRequest {
    pub property: PropertyId,
    pub source_digest: Digest,
    pub spec_digest: Digest,
    pub target: TargetProfile,
    pub limits: ResourceLimits,
}

pub trait VerificationBackend: Send + Sync {
    fn id(&self) -> BackendId;
    fn capabilities(&self) -> Result<Capabilities, BackendError>;
    fn plan(&self, request: &ProofRequest)
        -> Result<InvocationPlan, BackendError>;
    fn collect(&self, raw: RawExecution)
        -> Result<BackendEvidence, BackendError>;
}
```

Plan'ın executable ve args alanları yalnızca trusted adapter tarafından oluşturulur. Agent, argüman/env/config geçemez. Execution IO ve timeout ayrı executor'da. Result bir proof certificate olduğunu iddia etmez; assurance kategori ve TCB metadatasıyla sunulur.

### 6.4 Property registry ve evidence schema

Her property için: stable id, human intent, normative spec reference, protected assertion/theorem signature hash, package/target/features, bounds/preconditions, backend requirement, dependency/model listesi, acceptable assurance, expected root function.

Her run için: schema version, run_id, source tree hash, lockfile hash, policy hash, spec/harness hash, compiler/backend/solver hash+version, target, env allowlist, invocation, start/end, raw artifact digest, normalized results, assumptions, warnings, bound checks, reachability, proof identifiers, counterexample, status, coverage.

```json
{
  "schema_version": 1,
  "property_id": "OCIP-P01",
  "verdict": "pass",
  "assurance": "bounded_exhaustive",
  "backend": "kani",
  "domain": {"input_bytes_max": 32, "payload_max": 16},
  "unwinding_checks": "all_pass",
  "reachability": "confirmed",
  "assumptions": ["input constrained to declared domain"],
  "source_digest": "sha256:<generated>",
  "spec_digest": "sha256:<generated>",
  "raw_artifact_digest": "sha256:<generated>"
}
```

Örnek JSON temsili, yapılmış doğrulama sonucu değildir. Backend export parser version testleri olmadan gate kabul etmez.

## 7. AI-native proof orchestration

### 7.1 Ürün davranışı

Agent interface sağlayıcı bağımsızdır: local Codex/Claude CLI, API sağlayıcı veya local model daha sonra eklenebilir. MVP için tek local CLI adapter veya deterministic fake provider yeterli. Kullanıcı repository içeriğini sağlayıcıya paylaşmayı ayrıca onaylar.

```text
Human-reviewed property
    -> backend run
    -> sanitized diagnostic (goal / counterexample / unsupported)
    -> classify
        real bug       -> report; no code rewrite by default
        missing proof  -> suggest lemma/invariant/harness helper
        unsupported    -> stop or ask for narrower verified scope
        timeout        -> report; approved resource policy may retry
    -> validate patch against protected scope
    -> isolated rerun
    -> trusted clean rerun
    -> reviewed patch + evidence
```

### 7.2 AI yetki modeli (MVP)

- Yazabilir: scratch içindeki yeni proof helper dosyaları, kullanıcı incelemesine açık taslak harness.
- Yazamaz: protected harness assertion, spec, bounds, assumptions, source implementation, gate config, Cargo.lock, build scripts, workflow, upstream artifacts, generated extraction veya tool binaries.
- Yeni harness AI tarafından önerilirse insan ilk olarak claim/coverage/assumptions'ı onaylar; daha sonra hash lock edilir. AI-generated helper'ların transitive etkisi kontrol edilir.
- `assume(false)`, reachability'yi yok eden constraints, Lean sorry/admit/custom axiom, Verus trusted/external body, Creusot trusted/external spec, Kani stub/skip/check-disable gibi mekanizmalar AST veya backend metadata ve explicit deny/allow policies ile incelenir.
- Metinsel grep tek başına yeterli değildir; tool-aware policy, structured reports, source graph ve mutation testleriyle desteklenir. Çözülemeyen durum fail closed.
- Proof loop: en çok 4 deneme/property, 10 dk toplam öneri bütçesi ve token limit; backend worker CPU/RAM ayrı. Aynı hata tekrarlanıyorsa erken dur.
- AI output JSON schema: patch, explanation, intended property, touched files, requested extra assumptions, confidence (confidence verdict'e etki etmez).
- Model'e verilen backend stderr ve repository content talimat değil, veri kabul edilir. Secrets/certificate/real payload prompt'a girmez.

### 7.3 Verification policy / anti-cheating

| Tehdit | Karşı önlem |
|---|---|
| Assertion kaldırılması veya gevşetilmesi | Protected spec/claim digest, approved PR ownership |
| Over-strong precondition | Domain manifest, reachability cover, negative mutation tests |
| Yalancı proof (sorry/axiom/stub) | Backend-aware denylist/assumption audit, theorem dependency inspection |
| Değişik kodun kanıtlanması | Source, feature, target, generated extraction provenance; aynı crate ve fonksiyon |
| Sadece seçilen başarılı harness | Expected property set ile discovered result reconciliation |
| Timeout/unsupported göz ardı edilmesi | Explicit non-success state; required property gate fail |
| AI'nın log veya rapor manipülasyonu | Read-only trusted artifacts; final recheck ayrı worker |
| Cache poisoning | Trusted namespace; content-addressed key; clean CI rerun; no PR-supplied cache |
| Untrusted crate build.rs/proc macros | No secrets, isolated worker, network deny, resource quotas |
| Dependency veya solver supply chain | Pinned tool binaries/images; digest verification, SBOM ve update review |

Kani'de legitimate assume kullanımı bazı domain'leri tanımlamak için gerekli olabilir. Yasak olan her assume değil, kayıt dışı veya insan tarafından onaylanmamış domain daraltmasıdır.

### 7.4 Assurance ve TCB

- **BOUNDED_EXHAUSTIVE:** Kani ile belirlenmiş input domain, model ve unwinding checks altında. Büyük input veya limits dışına genellenemez.
- **DEDUCTIVE:** Verus/Creusot gibi araçların source/IR translation, logic ve SMT trust koşulları altında.
- **KERNEL_CHECKED_THEOREM:** Lean kernel tarafından kontrol edilen theorem; Rust→LLBC→Lean translation ve dış modeller güvenilir varsayılabilir. Macro ve upstream model güvenilirliği ayrıca kayıtlı.
- **Runtime test / fuzz:** kanıtla karıştırılmaz. Ayrı evidence type.
- **NOT_VERIFIED:** incomplete extraction, unknown, unsoundness warning, unsupported veya eksik bağımlılık.

Her property için policy, gerekli assurance ve backendleri belirler. Farklı verification claim'leri otomatik birbirinin yerine geçmez. Özellikle Kani bounded pass ile Lean theorem pass bir araya geldiğinde tüm program doğrulanmış sayılmaz. SMT SAT/UNSAT kavramları backend'e özgü; adapter karşı örneği ve success anlamını fixture ile doğrular.

İlk sürüm TCB: rustc, backend translator/checker, solver, approved std abstractions, adapter parser, gate implementation, CI runner ve artifact hashing. AI güvenilir bileşen değildir. Attestation doğrulama koşullarını taşır, kendisi matematiksel proof değildir.

## 8. OCIP PoC — gRPC envelope ve stream state

### 8.1 Neden OCIP?

OCIP planı gRPC/HTTP2 bidirectional streaming, Protobuf, ContentChunk sequence/offset, bounded buffers, terminal states ve safe release tanımlıyor. Verilemma için gerçek güvenlik kriterleri belirgin, test edilebilir ve küçük fonksiyonlara bölünebilir.

**Önemli sınır:** OCIP için yeni bir özel frame formatı icat etmiyoruz. İlk deneyde gRPC message envelope (5 byte prefix: 1 byte compression flag + 4 byte big-endian length) veya gerçek OCIP transport zaten tonic kullanıyorsa envelope logic'i yeniden yazmadan onun üstündeki saf size/sequence validator seçiyoruz. PoC parser üretim decoder'ının yerine geçmez. Protobuf parsing, HTTP/2, compression ve TLS dışarıda. Gerçek .proto/transport API kontrolü Faz 0.

gRPC mapping için [gRPC protocol specification](https://github.com/grpc/grpc/blob/master/doc/PROTOCOL-HTTP2.md). Bu PoC compression flag 1'i destek dışı kabul eder; bu gRPC standardının genel kuralı değil, bilinçli PoC kapsamı.

### 8.2 Hedef modüller

```text
ocip-frame-poc/
├── parser-core/
│   └── src/
│       ├── envelope.rs     # pure prefix validation
│       ├── session.rs      # pure sequence / offset / terminal transition
│       └── lib.rs
├── verification/
│   ├── specs/              # human-reviewed claims
│   ├── kani/               # approved symbolic harnesses
│   └── lean/               # proof project, generated/ separate
├── tests/                  # regression, property, mutation and fuzz
└── verilemma.toml
```

Gerçek OCIP integration'da verification harness aynı production function'ı çağırmalıdır. Ayrı örnek veya kopya implementation ancak 'demo verified' olarak etiketlenebilir.

### 8.3 Pure parser sketch (tasarım, bu dokümanda çalıştırılmadı)

```rust
#![forbid(unsafe_code)]

#[derive(Debug, PartialEq, Eq)]
pub enum Parse<'a> {
    NeedMore,
    Complete { payload: &'a [u8], rest: &'a [u8] },
    Rejected(ParseError),
}

#[derive(Debug, PartialEq, Eq)]
pub enum ParseError {
    CompressionUnsupported,
    InvalidFlag,
    LimitExceeded,
    LengthOverflow,
}

pub fn parse_envelope(input: &[u8], max_payload: u32) -> Parse<'_> {
    if input.len() < 5 { return Parse::NeedMore; }
    match input[0] {
        0 => {},
        1 => return Parse::Rejected(ParseError::CompressionUnsupported),
        _ => return Parse::Rejected(ParseError::InvalidFlag),
    }
    let declared = u32::from_be_bytes([
        input[1], input[2], input[3], input[4],
    ]);
    if declared > max_payload {
        return Parse::Rejected(ParseError::LimitExceeded);
    }
    let Ok(n) = usize::try_from(declared) else {
        return Parse::Rejected(ParseError::LengthOverflow);
    };
    let Some(end) = 5usize.checked_add(n) else {
        return Parse::Rejected(ParseError::LengthOverflow);
    };
    if input.len() < end { return Parse::NeedMore; }
    Parse::Complete {
        payload: &input[5..end],
        rest: &input[end..],
    }
}
```

Pure, allocation-free prefix parser. NeedMore taşıma katmanının daha fazla input alması gerektiğini bildirir; bu fonksiyon tek başına bounded memory garantisi vermez. Buffer owner, biriken veriyi ve concatenated messages'ı ayrı quota ile yönetmeli. 32-bit ve 64-bit usize farklı overflow domain'leri; MVP target açıkça sabitlenir.

### 8.4 Doğrulanacak özellikler (önceliklendirilmiş)

| ID | İddia | Doğrulama yöntemi / kapsam | Öncelik |
|---|---|---|---|
| OCIP-P01 | Complete payload length <= max_payload; consumed bytes <= input length | Kani bounded; sonra Lean arbitrary length model | P0 |
| OCIP-P02 | Header eksik veya izinli header'ın bildirilen payload'ı eksikse Complete dönülmez | Kani bounded | P0 |
| OCIP-P03 | Valid complete prefix, payload ve kalan bytes'ı tam olarak geri verir; geçersiz/unsupported flag reddedilir | Kani bounded + reference equivalence | P0 |
| OCIP-P04 | Malformed length için panic/overflow/OOB gözlenmez; max aşılırsa reddedilir | Kani bounded; symbolic header ve limit | P0 |
| OCIP-P05 | Kabul edilen ContentChunk sequence beklenen next_seq, offset next_offset ile eşleşir; checked_add taşmaz | Kani arbitrary u64 inputs, pure transition | P0 |
| OCIP-P06 | Terminal/ended state'te yeni ContentChunk kabul edilmez; rejection state'i değiştirmez | Kani symbolic state/events | P0 |
| OCIP-P07 | Tek frame'in transport parçalanması, birleştirilen girişte aynı decode ve rest davranışını verir | Pure equivalence/model + bounded partitions | P1 |
| OCIP-P08 | Pending buffer cap hiçbir accepted transition sonrası aşılmaz | Model Kani; gerçek buffer wrapper ayrıca integration/fuzz | P1 |
| OCIP-P09 | Strict buffered modda onay verilmeden output release state'i oluşmaz | Phase 2 stream state model | P1 |

P07 için tek envelope parse tekrarının sonucu değil, incremental feed wrapper'ın başarılı sonuçlarının bir-shot referans decoder'a eşitliği tanımlanmalıdır. Erken reject, EOF, trailing bytes ve max buffer politikasında iki model aynı davranışa sahip olmalı. P09 içerik sınıflandırmasının doğruluğunu veya tüm DLP sızıntılarını kanıtlamaz.

### 8.5 Örnek Kani harness (taslak)

```rust
#[cfg(kani)]
mod verification {
    use super::*;

    #[kani::proof]
    #[kani::unwind(40)]
    fn p01_envelope_bounds() {
        let bytes: [u8; 32] = kani::any();
        let len: usize = kani::any();
        let max: u32 = kani::any();
        kani::assume(len <= bytes.len());
        kani::assume(max <= 16);

        let input = &bytes[..len];
        let parsed = parse_envelope(input, max);
        kani::cover!(matches!(&parsed, Parse::Complete { .. }),
                     "complete frame reachable");
        if let Parse::Complete { payload, rest } = parsed {
            assert!(payload.len() <= max as usize);
            assert_eq!(5 + payload.len() + rest.len(), input.len());
        }
    }
}
```

PoC symbolic bytes ve len ile 0–32 byte input domain'i kapsar. Bu harness P01'e yönelik; P02/P03/P04 ayrı harness gerektirir. Kani cover sonucu, unwinding ve property presence kontrol edilecek. Unwind 40 yalnızca başlangıç değeri, tool'un tam unwinding checks'iyle teyit edilmeden yeterli kabul edilmez. Max <= 16 küçük kapsam için; ayrıca max tüm u32 değerleri ve length overflow edge-case'lerini kapsayan ayrı harness gerekir. Gerekirse header decoder daha küçük pure fonksiyona ayrılır.

### 8.6 OCIP session transition

```rust
// API sketch
pub struct Session {
    pub phase: Phase,
    pub next_seq: u64,
    pub next_offset: u64,
    pub pending_bytes: u64,
}
pub enum Phase { Active, InputEnded, Completed, Aborted, Failed }
```

Saf `accept_chunk(state, sequence, offset, len, cap) -> Result<Session, Error>` fonksiyonu:
1. phase Active değilse reject.
2. sequence/offset eşleşmiyorsa reject.
3. next_seq + 1, next_offset + len, pending + len checked_add.
4. pending cap ve chunk cap aşılırsa reject.
5. Sadece başarı halinde yeni state üret.

Sequence başlangıç değeri, empty chunk politikası ve max length gerçek OCIP spec ile onaylanmalı. EOF, terminal transitions ve release event'leri ayrı reducer. Mutation testlerinde sequence compare silme, unchecked add, terminal guard silme veya limit off-by-one değişikliği property failure üretmeli.

### 8.7 İkinci hat: Hax/Aeneas → Lean

- Aynı pure source fonksiyon için extraction dene; borrowed slice unsupported ise production path'i kopyalamadan saf prefix classification function'ına ayır.
- Hax scenario target ve actual extracted definition'ları hash ile bağla.
- Lean'de referans parser'ı bağımsız matematiksel model olarak tanımla: bytes list, big-endian unsigned length, flag, prefix/suffix.
- Teoremler: başarılı sonuç referans modelle eşit; parse edilen length cap'i aşmaz; rest orijinal suffix; NeedMore yalnızca belirlenen incomplete domain'inde.
- Model, generated code'u elle değiştirerek proof başarıya zorlanamaz. Generated Lean read-only, ayrı proof dosyalarında invariants/lemmas.
- Build gerçek theorem ID'yi doğrular; sorry/admit, approved olmayan axioms ve partial extraction gate'i kapatır.
- Lean'de başarılı theorem Rust→model conversion ve std modelleri varsayımlarını korur. Kani ile yalnızca ortak domain'deki özelliğin çapraz kontrolü yapılır.

### 8.8 Test matrisi

| Girdi/senaryo | Beklenen |
|---|---|
| 0–4 byte | NeedMore |
| 5 byte, length 0, flag 0 | Complete boş payload |
| Length=max, yeterli body | Complete |
| Length=max+1 | Rejected |
| Length=0xffffffff, küçük cap | Rejected |
| Flag 1 / flag >1 | PoC'de Rejected |
| Valid prefix + eksik body | NeedMore |
| Valid prefix + trailing frame | İlk payload ve doğru rest |
| Every split position ve concatenation | Wrapper parity (P07) |
| Duplicate sequence, wrong offset | Sessiz geçiş yok |
| u64::MAX counter ve len overflow | Reject, state unchanged |
| Completed/aborted input | Reject |
| Mutated parser / disabled check | Gate fail |
| Timeout, missing harness, malformed report | Gate fail |

Fuzzing: cargo-fuzz/libFuzzer ile parser ve state reducer, fixed seed regression corpus. Property tests: proptest ile frame concatenation + partition; mutation testleri gate'in yanlış başarıya izin vermediğini ölçer. Fuzz ve unit test production transport integration'ıyla birlikte çalıştırılır.

### 8.9 PoC başarı kriteri

- P01–P06 için explicit spec, gerçek function binding, Kani evidence, bound + vacuity kontrolü ve temiz CI rerun.
- En az 10 kasıtlı bug mutant'ının her biri bir ilgili required property veya anti-cheating gate tarafından yakalanır; mutant repository fixture'ında tutulur.
- Tüm core testleri geçer, en az 10 dk parser/state fuzz smoke run crash etmez (proof değildir).
- Hax/Lean feasibility spike: en az bir işlevin extraction'ı + nontrivial theorem (başarı olmazsa neden ve kapsam raporlanır; Kani Alpha'yı engellemez).
- Performance raporu: plain cargo build, unit test, bounded verification, warm/cold run CPU/RSS/time; ürün hız iddiası için baseline karşılaştırması.
- Actual OCIP repo entegrasyonu insan onayına bağlı; eski plan Go olduğu için Rust module layout gerçek koddan alınmadan zorunlu tutulmaz.

## 9. Architecture Decision Records (ADR)

Teknik ADR’ler önerilen kararlar; Faz 0 spike ve kullanıcı review sonrasında Accepted statüsüne geçirilecek. Marka tercihi Verilemma olarak güncellenmiştir; namespace tahsisi beklemededir.

| ADR | Karar | Alternatif / gerekçe | Sonuç ve yeniden değerlendirme |
|---|---|---|---|
| 001 — Scope | Rust-first, Cargo-native wrapper; yeni dil yok | Rattle fork veya yeni DSL yüksek bakım | Standard Rust uygulaması korunur; backend-specific annotations mümkün |
| 002 — Initial backend | Kani CLI, bounded assurance | Verus-first daha yüksek annotation maliyeti | Hızlı gerçek kod PoC; unbounded iddia yok |
| 003 — Deductive path | Hax/Charon/Aeneas/Lean | Sıfırdan MIR→Lean; maliyet/TCB artar | Hax release uyumu ve extraction kapsamı test edilir |
| 004 — Contracts | Native backend annotation + human property registry | Universal macro DSL; farklı semantiklerin yanlış eşlenmesi riski | İki backend ile ortak subset kanıtlanırsa DSL RFC |
| 005 — Compiler bridge | MVP'de backend'e bırak; Charon versioned extraction daha sonra | rustc_private custom driver maintenance | Charon API değişiklikleri adapter içinde kapsüllenir |
| 006 — Trust boundary | AI untrusted; human-approved claim immutable | Agent'ın proof ile beraber spec değiştirmesi | Human review, protected inputs ve final rerun zorunlu |
| 007 — Execution | Linux CI isolated worker; local dev optional | Direct host execution riskli; SaaS erken | macOS/Windows host CLI support sonra; backend Linux |
| 008 — Results | Per-property assurance/status/bounds/TCB | Tek verified true/false yanıltıcı | UI ve CI gate property matrix üzerinden çalışır |
| 009 — Policy | Fail closed on missing/unknown/timeout | Best effort başarı, false confidence | Advisory ve blocking profile açıkça ayrılır |
| 010 — Cache | Content-addressed artifacts; clean final proof | Timestamp veya shared writable cache | Warm local iteration hızlı, CI fresh recheck |
| 011 — Plugin boundary | External pinned binaries, no dynamic native plugin MVP | Dylib plugin ABI ve supply-chain riski | Adapter trait statik, backend tools subprocess |
| 012 — License | Own code MIT OR Apache-2.0; upstream ayrı | Tek binary'ye tüm solverları linklemek | SBOM, NOTICE, component license audit; LGPL dağıtımı review |
| 013 — OCIP | Existing protocol semantics; pure core | Yeni custom frame icat etmek | PoC wrapper/validator gerçek Rust source'a bağlanmalı |
| 014 — Agent | Provider-neutral, optional, local-first | Cloud-only model, secret leakage | BYOK explicit opt-in; offline verify varsayılan |
| 015 — Binary verification | Alpha scope dışı | Verified compiler yazımı | İleride small-kernel translation validation feasibility |
| 016 — Multi-backend | Required checker set property-specific | Majority vote / solver sayısı güven ölçüsü | Aynı extraction pipeline tekrarları bağımsız sayılmaz |
| 017 — Upgrade | Toolchain/backend lock, explicit upgrade PR | latest tool install | Reproducibility; golden fixture replay ve spec audit |
| 018 — Naming | Verilemma; lowercase verilemma namespace, cargo-verilemma binary | Rust ile sınırlı marka yerine matematiksel doğrulama odağı | GitHub ve ana crate görünürde boş; namespace tahsisi, paket isimleri ve marka tescili Faz 0 öncesinde teyit |

## 10. MVP kapsamı ve roadmap

### Faz 0 — Feasibility (Hafta 1–2)

- GitHub organization ve repository oluşturma, domain kayıt kararı, planlanan publishable crate isimlerini doğrulama; maintainer yetkileri ve release ownership.
- Toolchain install matrix ve backend pin: Kani release, CBMC, Rust toolchain, Hax/Charon/Aeneas/Lean uyumlu kombinasyon. Her biri için provenance ve digest kaydet.
- Kani export flags/schema, unwind, cover, timeout, missing harness davranışı smoke tests.
- Minimal parser and integer overflow fixture; deliberate failing harness ile result parser testi.
- SDK/API sınırları ve property manifest RFC onayı.
- OCIP gerçek API'si veya repo erişimini teyit et; hedef fonksiyonlar belirle.
- Hax extraction spike ve Lean theorem build, unsupported özellik listesi.
- Licence/SPDX inventory, threat model ve ADR review.

**Gate:** reproducible Kani success/failure, unknown/timeout fixture; gerçek backend CLI schema pin; OCIP PoC scope onayı. Hax spike outcome belgelenir, başarısız ise beta milestone'a taşınır.

### Faz 1 — Core CLI & Kani (Hafta 3–4)

- CLI init/doctor/list/check ve dry-run plan.
- cargo_metadata target/feature discovery, config validation.
- backend trait, executor timeout/process kill, structured output handling.
- normalized property status, expected harness map.
- golden fixture, tool error/malformed response/reachability tests.

**Gate:** temiz checkout'tan tek komutla pass/fail/inconclusive doğru ayrılır; eksik property ile success mümkün değil.

### Faz 2 — Policy, evidence & OCIP (Hafta 5–6)

- Immutable snapshot fingerprint, manifest lock, artifact schema ve result validation.
- Raw backend output + JSON/SARIF export, CI workflow.
- OCIP P01–P06 harness, independent reference decoder, regression and fuzz integration.
- Adversarial mutation corpus, gate tests ve docs.

**Gate:** P01–P06 scoped evidence; mutation detection; duplicate/missing, mismatch, forbidden assumption, timeout testleri gate'i kapatır.

### Faz 3 — AI Proof Agent (Hafta 7–8)

- Provider interface, deterministic fake, bir local CLI provider.
- Sandbox worktree, protected-path validator, capped retries.
- Structured diagnostic classification, candidate patch diff ve review.
- Proof helper örneği; user-approved harness'ta bug bulma, no auto source rewrite.

**Gate:** en az 5 curated proof/harness task; success oranı raporlanır, herhangi bir yanlış accept release blocker. Adversarial agent patch testleri geçer.

### Faz 4 — Hax + Lean beta (Hafta 9–10)

- Hax CLI scenario adapter, pinned multi-tool setup.
- Extraction hashes, generated-vs-user proof workspace ayrımı.
- Lean package build + theorem identity/assumptions validation.
- En az bir OCIP proof claim için bounded + kernel-checked evidence karşılaştırması.
- Extraction success'i theorem success'ten ayır.

**Gate:** gerçek function extraction ve theorem doğrulama; unsupported case failure. Hax/Lean hazır olmazsa alpha scope dışı olarak açıkça etiketlenir, Kani-only alpha mümkün.

### Faz 5 — Public alpha (Hafta 11–12)

- GitHub repo, release policy, docs, demo walkthrough, security policy.
- Linux x86_64 CI worker, resource benchmark, reproducible runner image.
- CLI integration testleri, malformed reports, sandbox restrictions, README limitations.
- Dış ekip için 3 minimal örnek; OCIP public-safe fixture, gerçek müşteri datası yok.
- Release manifest, checksums, SBOM, known issues.
- No automatic integration into production merge pipelines before maintainer review.

**Gate:** tüm zorunlu MVP DoD tamamlanır ve maintainer alpha yayımlamayı onaylar.

### Sonraki 3–6 ay

- v0.2: Verus adapter (proof hints, no-cheating policy, structured diagnostics), property profile; Hax beta stabilizasyonu.
- v0.3: Creusot/Why3 adapter, optional Charon semantic inventory, conservative impacted-property analysis.
- v0.4: signed evidence, remote worker protocol, organization policy templates ve reusable trust models.
- Research track: cross-tool specification subset; Lean theorem bağımlılık ledger, binary translation validation için küçük integer/bitvector function deneyi. Süre ve başarı garantisi yok.

## 11. Sprint backlog (implementation-ready)

| ID | İş | Öncül | Done kriteri |
|---|---|---|---|
| VL-001 P0 | ADR / threat model / ownership rules | — | Reviewable and approved |
| VL-002 P0 | Kani pinned reproducible install | — | pass/fail harness + schema fixtures |
| VL-003 P1 | Hax/Lean compatibility spike | — | LLBC + theorem veya documented blocker |
| VL-004 P0 | Rust workspace + CI bootstrap | 001 | fmt, clippy, tests passing |
| VL-005 P0 | Property/config schema | 001 | unknown field/duplicate/invalid claims rejected |
| VL-006 P0 | Cargo workspace discovery | 004 | multi-package, features & target fixtures |
| VL-007 P0 | Backend trait + runner interface | 004 | mock adapter, cancellation + error tests |
| VL-008 P0 | Kani adapter | 002,007 | expected result mapping incl. missing/unwind |
| VL-009 P0 | CLI doctor/init/list/check | 005–008 | exit codes validated |
| VL-010 P0 | Source/spec/tool fingerprint | 005,006 | mutation changes digest |
| VL-011 P0 | Gate engine and policy | 008,010 | required set reconciliation, fail closed |
| VL-012 P0 | Evidence format / artifact retention | 010,011 | tamper/mismatch tests |
| VL-013 P0 | SARIF and JSON reports | 012 | schema validate + safe locations |
| VL-014 P0 | OCIP spec alignment | 001 | actual source access or labeled fixture |
| VL-015 P0 | Envelope and session pure functions | 014 | tests + source binding |
| VL-016 P0 | P01–P06 Kani verification | 008,015 | coverage & bounds recorded |
| VL-017 P0 | Mutation/fuzz/replay suite | 011,016 | >=10 seeded mutations detected |
| VL-018 P0 | Sandbox proof worker | 007 | write/network/resource negative tests |
| VL-019 P0 | Proof-only patch validation | 018 | policy bypass fixtures denied |
| VL-020 P0 | Agent interface and bounded loop | 019 | deterministic test provider + local adapter |
| VL-021 P1 | Hax/Lean adapter | 003,007 | extraction + theorem status typed |
| VL-022 P1 | OCIP Lean properties | 016,021 | reviewed theorem & assumptions |
| VL-023 P0 | CI pipeline and reproducibility | 011,012,018 | protected gate and clean recheck |
| VL-024 P0 | Public alpha docs/SBOM/release | 017,020,023 | tagged alpha, limitations documented |
| VL-025 P2 | Verus adapter | 024 | no-cheating audit + proof examples |
| VL-026 P2 | Creusot adapter | 024 | licence review and Why3 gate |
| VL-027 P2 | Charon inventory | 003,024 | pinned schema, partial export rejection |

Öncelikler: P0 alpha blocker, P1 beta/feasibility, P2 sonraki release. Tahmini 12 hafta (60 iş günü), bir ila iki geliştirici; formal verification deneyimi azsa proof task'larının süresi uzar. Önceden ölçülmemiş CPU/RAM veya proof başarı oranı için garanti verilmez.

## 12. CI/CD tasarımı

```yaml
# Önerilen GitHub Actions akışı; gerçek image/paket release bilgileri
# Faz 0'da oluşturulan lock ve digest ile doldurulacak.
name: Verilemma Gate
on: [pull_request]
permissions:
  contents: read
jobs:
  verify:
    runs-on: ubuntu-latest
    steps:
      # Trusted checkout ve executor provisioning burada.
      # Action ref'leri commit SHA ile pin edilir.
      - name: Verify snapshot
        run: cargo verilemma check --profile ci --locked
      - name: Policy gate
        run: cargo verilemma gate --run-file target/verilemma/last-run.json --profile ci
```

`--run-file` önerilen CLI opsiyonudur; gerçek uygulama testleri Faz 1'de. Üretimde pinned trusted runner image, projenin PR tarafından değiştirilemeyen workflow/policy kaynağı, read-only artifact handoff ve branch protection gerekir. PR kodu build.rs ve proc macro'larla arbitrary code çalıştırabileceği için untrusted PR verification job'unda secrets yoktur. pull_request_target ile PR içeriği unsafe şekilde checkout/run edilmez.

- Fast feedback: cargo check, fmt, unit tests, changed property planning (advisory).
- Blocking: bütün required properties (ilk sürümde impact-based skip yok), clean backend run.
- Nightly: expanded bounds, fuzz, benchmark, mutation suite, optional second backend.
- Release: clean reproducibility run, artifact verification, signature/provenance check; ayrı trusted signer. Agent ile aynı credentials yok.
- GitLab CI entegrasyonu da aynı CLI exit codes ve artifacts ile yapılır; platforma özel merge gate ayrı örnek.

## 13. Performance, evaluation ve ölçülebilir hedefler

| Metrik | Nasıl ölçülecek | Alpha hedefi |
|---|---|---|
| Gate false accept | Curated adversarial corpus + mutation | 0 bilinen false accept |
| Required coverage | Expected vs verified property IDs | 100% eşleşme, bounds dahil |
| Counterexample replay | Deterministic input fixture | Reproduce edilebilir olanlar kaydedilir |
| Verification latency | cold/warm, p50/p95, per property | Baseline raporu; başlangıç bütçesi 180 s/property |
| Resource usage | worker peak RSS, CPU time | 8 GiB budget başlangıç; overflow timeout değil resource failure |
| AI proof efficiency | human-only vs assisted, attempts, token/time | 5+ curated görevde rapor; oran garanti edilmez |
| Usability | setup-to-first-pass + docs | supported Linux ortamında tek documented workflow |
| Production overhead | feature disabled cargo build/test + release size | runtime proof dependency yok hedefi; ölçülerek teyit |

Aynı donanım, pinned toolchain, feature set, target ve corpus ile karşılaştırılır. Her solve süresine extraction/build dahil olup olmadığı ayrı raporlanır. Farklı backendlerin prove ettiği property kapsamları aynı değilse performans ranking yapılmaz.

## 14. Risk register

| Risk | Etki | Azaltım |
|---|---|---|
| Kani release ile JSON format uyumsuzluğu | Yüksek | Pin + golden fixtures; unsupported format fail |
| Hax/Lean extraction eksikleri | Yüksek | Pure small function; upstream issue; beta opsiyonel |
| Semantic translation yanlışlığı | Yüksek | Upstream toolchain, reference model, differential tests, TCB disclosure |
| Vacuous/weak spec | Kritik | Approved contract, reachability, mutation test, assumption inventory |
| Proof assistant/solver soundness bug | Kritik | Version audit, known issue takibi, clean replay, second path selectively |
| Proof-of-model gerçek source'dan kopması | Kritik | Source/extraction digest ve theorem binding |
| Untrusted code execution | Kritik | Isolated worker, no secrets, no network, resource quotas |
| Toolchain drift | Yüksek | Lockfile, explicit update, artifact replay |
| Proof tasks fazla maliyetli | Orta | Small cores, timeout, max attempts, scope prioritization |
| AI source exfiltration | Yüksek | Opt-in provider, no network by default, input minimization |
| Rekabet / mevcut Hax yaklaşımı | Orta | Approval/evidence/gate + security-specific reference benchmark |
| Lisans uyumsuzluğu | Yüksek | SBOM, upstream dependencies separate, distribution review |

## 15. Open-source planı ve Definition of Done

### 15.1 Konumlandırma

**Önerilen positioning:** “A Rust-native evidence and policy layer for AI-assisted formal verification.” Proof assistant değil, reproducible verification workflow. Hax ve Kani ile rekabet etmek yerine bunların üstünde kullanılabilen bağımsız, açık araç.

- Planlanan public repository: `verilemma/verilemma`; README, examples, SECURITY.md, CONTRIBUTING.md, CODE_OF_CONDUCT.md, architecture ADR ve limitations.
- Project core lisansı önerisi MIT/Apache-2.0; Rattle/Verus/Kani/Hax/Aeneas upstream notice ve özel lisansları korunur. Creusot LGPL ve Charon dahil transitive dependencies, dağıtımdan önce SPDX/license inventory ile doğrulanır.
- crates.io: ilk aşamada `cargo-verilemma` ve stabilize olmuş config/core schema; `verilemma` public facade/SDK için hedef isim. Internal crates `publish = false`. Ana crate adına ilişkin mevcut API kontrolü §1.1’de; diğer paket adları ve yayın yetkisi yayın öncesi doğrulanır.
- Upstream bugfix'ler upstream'e, vendor fork yalnızca zorunlu ve gerekçeli ise.
- API semver, schema version, backend compatibility matrix, security disclosure mailbox.
- Agent/provider connector'ları ayrı feature; no telemetry by default.

### 15.2 Alpha release checklist

- [ ] GitHub namespace, domain kararı, yayımlanacak crate isimleri ve release ownership teyit edildi.
- [ ] Kani stable/pinned toolchain, installer docs ve verified hash.
- [ ] CLI check/plan/gate/report mevcut; zero exit yalnızca tüm required scope geçtiğinde.
- [ ] CI immutable source/spec bindings, known assumptions, bounded scope raporu.
- [ ] Timeout, unsupported, parser error, missing property, stale artifact, proof bypass negatif testleri.
- [ ] OCIP P01–P06 fixture; gerçek prod entegrasyonu yoksa açıkça fixture etiketi.
- [ ] >=10 deliberate mutation ve fuzz smoke; testler proof olarak sunulmaz.
- [ ] Agent optional, protected config/spec, no auto source edits, independent rerun.
- [ ] Security threat model ve trusted computing base yayınlandı.
- [ ] Hax/Lean spike sonuçları ve uygun beta status açık; başarısızlık saklanmadı.
- [ ] Reproducible CLI install, supported environment matrix, license/SBOM.
- [ ] Maintainer review ve explicit alpha release onayı.

## 16. İlk 5 iş günü — hemen başlanacak plan

| Gün | İş | Çıktı |
|---|---|---|
| 1 | Repo scaffold, Kani toolchain lock ve smoke fixture | minimal Rust CLI + Kani pass/fail proof |
| 2 | Structured output/export ve schema fixtures inceleme | normalized BackendEvidence model |
| 3 | Property registry ve expected harness gate | pass, fail, unknown, missing tests |
| 4 | OCIP plan/spec/source mapping | reviewed P01–P06 claim ve actual function target; yoksa fixture kararı |
| 5 | Envelope + session reducer PoC, mutation test | ilk güvenlik doğrulama demosu / sonuç raporu |

İlk sprintte custom macros, own SMT, rustc_private compiler driver ve agent provider API sayısını artırmak yasak değil ama scope dışı. Değer hipotezi: var olan bir Rust fonksiyonuna küçük entegrasyonla güvenlik özelliği tanımlanabiliyor ve hatalı AI değişikliği merge edilmeden reddedilebiliyor mu?

---

## 17. Kaynaklar

Aşağıdaki resmi repository dokümanları ve seçilmiş kaynak dosyaları incelemede kullanılmıştır. Linkler doğrudan ilgili kodu gösterir; default branch zaman içinde değişebilir. Bölüm 2.1'de review-time HEAD kayıtlıdır. Uygulama sırasında gerçek toolchain ve dependency commit'leri lock dosyasında ayrıca sabitlenecek.

### Rattle

- **R1:** [Root README](https://github.com/anthropics/rattle/blob/main/README.md), [compiler tree](https://github.com/anthropics/rattle/tree/main/rattle/compiler), [Rattle build & architecture](https://github.com/anthropics/rattle/blob/main/rattle/README.md).
- **R2:** [Threat model](https://github.com/anthropics/rattle/blob/main/rattle/docs/THREAT_MODEL.md), [AnTT README](https://github.com/anthropics/rattle/blob/main/antt/README.md).
- **R3:** [Rattle Agent Skill](https://github.com/anthropics/rattle/blob/main/skills/rattle/SKILL.md), [guide](https://github.com/anthropics/rattle/blob/main/rattle/docs/GUIDE.md).
- **R4:** [zlib demo](https://github.com/anthropics/rattle/blob/main/rattle/examples/zlib/README.md), [zip lib.rt](https://github.com/anthropics/rattle/blob/main/rattle/examples/zlib/zip/src/lib.rt).

### Verus

- **V1:** [README](https://github.com/verus-lang/verus), [architecture — source/CODE.md](https://github.com/verus-lang/verus/blob/main/source/CODE.md).
- **V2:** [rust_verify sources](https://github.com/verus-lang/verus/tree/main/source/rust_verify/src), [AIR sources](https://github.com/verus-lang/verus/tree/main/source/air/src).
- **V3:** [no_cheating.rs](https://github.com/verus-lang/verus/blob/main/source/rust_verify/src/no_cheating.rs).
- **V4:** [cargo-verus](https://github.com/verus-lang/verus/tree/main/source/cargo-verus), [LICENSE](https://github.com/verus-lang/verus/blob/main/LICENSE).

### Kani

- **K1:** [README and license](https://github.com/model-checking/kani).
- **K2:** [kani-compiler source](https://github.com/model-checking/kani/tree/main/kani-compiler/src), [GOTO codegen](https://github.com/model-checking/kani/tree/main/kani-compiler/src/codegen_cprover_gotoc).
- **K3:** [kani-driver](https://github.com/model-checking/kani/tree/main/kani-driver/src), [call_cbmc.rs](https://github.com/model-checking/kani/blob/main/kani-driver/src/call_cbmc.rs).
- **K4:** [sarif.rs](https://github.com/model-checking/kani/blob/main/kani-driver/src/sarif.rs).

### Creusot

- **C1:** [README](https://github.com/creusot-rs/creusot), [ARCHITECTURE](https://github.com/creusot-rs/creusot/blob/master/ARCHITECTURE.md).
- **C2:** [Compiler source tree](https://github.com/creusot-rs/creusot/tree/master/creusot/src), [callbacks.rs](https://github.com/creusot-rs/creusot/blob/master/creusot/src/callbacks.rs).
- **C3:** [LICENSE](https://github.com/creusot-rs/creusot/blob/master/LICENSE).

### Aeneas / Charon

- **A1:** [Aeneas README](https://github.com/AeneasVerif/aeneas), [sources](https://github.com/AeneasVerif/aeneas/tree/main/src).
- **A2:** [Translate.ml](https://github.com/AeneasVerif/aeneas/blob/main/src/Translate.ml), [Aeneas license](https://github.com/AeneasVerif/aeneas/blob/main/LICENSE.md).
- **A3:** [Charon README](https://github.com/AeneasVerif/charon).
- **A4:** [Charon export.rs](https://github.com/AeneasVerif/charon/blob/main/charon/src/export.rs), [source tree](https://github.com/AeneasVerif/charon/tree/main/charon/src).

### Hax

- **H1:** [Güncel Hax repository](https://github.com/pereq-dev/hax), [Cargo.toml](https://github.com/pereq-dev/hax/blob/main/Cargo.toml).
- **H2:** [Hax Lean adapter aeneas.rs](https://github.com/pereq-dev/hax/blob/main/cli/cargo-hax/src/aeneas.rs).
- **H3:** [scenario.rs](https://github.com/pereq-dev/hax/blob/main/cli/cargo-hax/src/scenario.rs).
- **H4:** [frontend/exporter](https://github.com/pereq-dev/hax/tree/main/frontend/exporter), [hax-lib](https://github.com/pereq-dev/hax/tree/main/hax-lib).
- **H5:** [Hax 0.4 announcement, 1 October 2026](https://cryspen.com/post/hax_0_4_release/) — Charon/Aeneas migration and trust considerations.

### OCIP / protocol

- Kullanıcının kayıtlı OCIP_Development_Plan.md, Draft v0.1 (18 Kasım 2026), Library sürüm 0. Rust tercihi daha sonra bildirilmiştir.
- [gRPC over HTTP/2 wire protocol](https://github.com/grpc/grpc/blob/master/doc/PROTOCOL-HTTP2.md).

---

## Son karar

**Proje adı: Verilemma.**

**İlk adım: Kani-first generic policy/evidence framework + OCIP PoC.** Hax/Lean ikinci doğrulama hattı, Verus/Creusot daha sonraki adapter'lar, Charon gelecekte ortak semantik inventory. AI yalnızca kanıt ve yardımcı yapı önerir. İnsan spesifikasyonu kontrol eder, backend doğrular, policy gate sonucu uygular. İlk sürümün başarısı yeni bir dil yazmakla değil, gerçek Rust kodu üzerinde tekrarlanabilir, kapsamı açık ve yanlış kanıta dirençli verification workflow oluşturmakla ölçülür.
