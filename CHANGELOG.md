# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added
- `SplitMix64` (`rng` module、no_std): 同じ seed からどの端末でも同じ列を出す整数の乱数 (Steele, Lea, Flood 2014 の SplitMix64、Vigna の `splitmix64.c` と同じ定数) `next_u64` と、`0..n` のどの値も同じ確率で出す `below(n)` (`(2^64 - n) mod n` 未満の出力を捨てて `mod n`、`n = 0` は `None` で状態を動かさない) 秘密には使わない 浮動小数点を使わないので関数の pin と `SEMANTICS_ID` は動かない 試験 (`tests/rng.rs`): 公表の算法から crate と別に書いた `scripts/gen_splitmix64_reference.py` の値 (5 つの seed の先頭 5 出力、7 組の `below` の先頭 8 値と捨てた数を含む引いた出力の数) と、Rosetta Code に公表された seed 1234567 の先頭 5 出力
- `Rational`: `i64` の分子と正の分母を既約で持つ厳密な分数 (`rational` module、no_std) 加減乗除・符号反転・逆数はすべて `i128` で計算して約分し、約分した値が `i64` に入らない時は `None` (丸めも wrap もしない、panic しない) 順序は `i128` の交差積、`floor` / `fract` / `mixed` (帯分数の整数部と真分数部) はユークリッド除算 整数の演算だけで浮動小数点を使わないので関数の pin と `SEMANTICS_ID` は動かない (`tests/golden.rs` の `INTEGER_MODULES`: module に `f32` / `f64` が現れたら失敗) 試験 (`tests/rational.rs`): 閉形式 (Σ1/(k(k+1)) = n/(n+1) を n ≤ 300、Σ2^-k = 2 − 2^-n を n ≤ 62)、調和数 H_10 / H_20 / H_40 を OEIS A001008 / A002805 と、順序を整数の交差積と、退化入力 (分母 0・0 での割り算・`i64::MIN`・桁あふれ) の結果を固定
- 試験: `asin64` / `acos64` の誤差を独立な 2400 bit の基準 (`scripts/gen_asin_acos64_reference.py`、fdlibm `e_asin.c` / `e_acos.c` の全分岐を通る 2136 点、両符号) と比べて「≤ 1 ulp」を確かめ、精度表に行を足した (これまで表に行が無く、上界は書かれていなかった) 分岐ごとの入力数が 20 未満なら失敗し、1 ulp ずれる行の数を分岐ごとに固定する (≤ 1 ulp の上界だけでは見えない `π/2` の下位項の欠落を検出するため) 測定: 最大 1 ulp、asin64 は 56 点・acos64 は 72 点が 1 ulp ずれ、他は正しく丸めた値と一致 変異 7 件 (係数・分岐の閾値・補正項・符号) はすべて red
- 試験: `f32` の `asin` / `acos` の誤差を `[-1, 1]` の全 `f32` 入力 (2 130 706 434 個) で、正しく丸めた値からの格子の段数として測る (`tests/exhaustive_ulp_f32.rs`、`#[ignore]`、`exhaustive-f32.yml` が `--ignored` で走らせ、`scripts/exhaustive_ulp_count.py` が関数ごとの行・入力数・上界を試験とは別に確かめる) 基準は platform の `f64` の値を 1 回丸めたもので、丸めの中間点の近くの入力は両隣と比べて大きい方を取る 精度表の「≤ 1 ulp」は標本 40 万点の測定だったのを全数の測定にした (2026-11-18 aarch64 macOS: 両関数とも 6 入力を除いて 0、最大 1、その 6 入力はすべて中間点の近く) 比較が誤差を見ることは 2 段ずらした出力で確かめる
- `floor64(x: f64)`: f64 の床関数を厳密に (musl `floor` と同じ法則、2^52 を足して引いて最も近い整数に丸め、上に丸まった時だけ 1 引く) `±0` は符号ごと、`±∞` と 2^52 以上はそのまま、NaN は正準の NaN、-1 < x < 0 は -1、0 < x < 1 は +0 no_std で `f64::floor` を呼べない crate のため `powi64` と同じく `ADDED_FUNCTIONS` の関数: 自分の `FUNCTION_PINS` の entry だけで固定し、`SEMANTICS_ID` は動かない (記録済みの値の試験が通る) 呼ぶ crate はその entry を畳む `function-paths.toml` に `floor64` / `ops::floor64` 試験 (`tests/floor64_oracle.rs`): 定義 (整数・x 以下・次の整数は x より上) を bits で、`f64::floor` を境界と全指数の 2^20 値と各整数の両隣で突き合わせる、方針の決まらない値 (符号つきの 0・無限大・各種 NaN) を bits で固定 変異 10 件のうち 9 件が red、残る 1 件 (|x| < 1 の早期 return の境界を 0.5 に下げる) は一般の経路も [0.5, 1) で正しく、等価
- CI: 他の crate の `PREVIOUS_*_SEMANTICS_IDS` は一覧全体としてだけ使える (`contains` / `len` / `is_empty`、全体を回す iterator や for、引数として丸ごと渡す) とし、添字・slice のパターン・`.first` / `next` / `take` などを拒む `scripts/upstream_previous_ids_check.py` と試験を足した (ALICE-Edge と同じ中身の共有 file) 上流は major で一覧を空にする 走査した .rs が 0 件なら失敗 (ci.yml と preflight)

- `powi64(x: f64, n: i32)`: f64 の整数の冪を `f32` の `powi` と同じ法則で (`n < 0` は先に `1 / x`、`|n|` の下位の bit から、bit が立っていれば累積に掛け、次の bit の前に底を 2 乗する、`n == 0` は NaN を含めどの底でも 1、それ以外の NaN の底は正準の NaN) `SEMANTICS_ID` を切った後に足した最初の関数 (`ADDED_FUNCTIONS`): 自分の `FUNCTION_PINS` の entry (grid の pin と IEEE の特殊値の hash) だけで固定し、`SEMANTICS_ID` は動かない (記録済みの値の試験が通る) 呼ぶ crate はその entry を畳む `function-paths.toml` に `powi64` / `double::powi64` 試験 (`tests/powi64.rs`): 2 の冪が最小の非正規化数から最大の有限値まで厳密、小さな整数の冪が厳密、特殊値 (符号つきの 0・無限大・NaN・overflow / underflow・`i32::MIN`)、掛ける順序を外部で計算した bits で固定 (`1.1^7` は左から順の積と最後の bit が違う)
- `SEMANTICS_ID_FUNCTIONS` と `ADDED_FUNCTIONS`: `SEMANTICS_ID` を切った時の関数 (63) を固定の一覧にし、その後に足す関数を別の一覧にした `SEMANTICS_ID` の fold は固定の一覧の grid の pin と集約の specials の pin だけを読む (`tests/golden.rs` の `GOLDEN` と `visit_frozen`)、後から足す関数は自分の `FUNCTION_PINS` の entry (`GOLDEN_ADDED` と `visit_added`) だけで固定する ⇒ 関数を足しても `SEMANTICS_ID` は動かず、固定の一覧の関数を変えると今までどおり動き、足した関数を変えるとその関数の pin だけが動く (0.6 の設計の記述「足した関数は識別子を動かさない」を `SEMANTICS_ID` 自身にも当てはめる) この commit で `SEMANTICS_ID` は 1 bit も変わらない (記録済みの値の試験が通る) 試験: 2 つの一覧が `FUNCTION_PINS` を分け、各 sweep がその一覧だけを訪れる / 今の `SEMANTICS_ID` は固定の一覧の fold / 固定の関数を変えると動き、足した関数は自分の pin だけを動かす
  - 利用側への注意: `SEMANTICS_ID` は `ADDED_FUNCTIONS` の関数を覆わない `ADDED_FUNCTIONS` の関数を呼ぶ crate は、その関数の `FUNCTION_PINS` の entry を自分の識別子に畳む (関数ごとの pin と `assert_function_pins`) 必要がある `SEMANTICS_ID` だけで算術を名乗る crate は、足した関数の変更を見落とす (これを機械で止める検査は ALICE-Law の fold の検査に足す)
- CI: `.github/fold-consumers.txt` と `.github/fold-wave.toml` に ALICE-CDN を足した (CDN が呼ぶ `floor64` / `powi64` / `sqrt64` の関数ごとの pin を `assert_function_pins` で畳むようになり、`fold_scan.py` が落ちる側に数える 定期の走査が 11-14 から一覧との差 1 件で失敗していた CDN の 3 つの pin は main の `FUNCTION_PINS` と一致 一覧 14 crate)
- CI: `.github/fold-consumers.txt` と `.github/fold-wave.toml` に ALICE-Space を足した (Space の Law の識別子が関数ごとの pin を畳むようになり、`fold_scan.py` が落ちる側に数える 一覧 13 crate)
- `function-paths.toml` の `[consts]`: `consts` の各定数と、その定数を法則に使う関数の pin (`consts::SIN_P` = `cos` / `sin` / `sin_cos` など) source から導く: 関数の本体か、そこから呼ぶ `single` の関数の本体が定数の名前を使えば読む (comment・文字列・method は数えない) どの公開関数も読まない定数は試験が止める JIT や shader で同じ法則を定数から出力する crate は、使う定数からこれらの pin を畳む pin と `SEMANTICS_ID` は動かない
- `assert_function_pins(pins)`: crate が記録した関数ごとの識別子の表を今の `function_pin` と比べる const fn `const _: () = alice_det_math::assert_function_pins(PINS);` で、呼ぶ関数が動くと compile が止まる 空の表も止まる
- CI: `scripts/workflow_pipefail.py` (試験 `scripts/test_workflow_pipefail.py`、他の repo と同じ中身) が pipe する `run` step が pipefail で走るかを全 workflow で確かめる `law-readme-block.yml` の該当 step は `shell: bash` にした
- CI: `scripts/check_pipe_grep_q.py` を CI と `scripts/preflight.sh` で走らせる `scripts/preflight.sh` の該当 5 行は pipe をやめて here-string で読む
- CI: 関数ごとに fold する crate (`function_pin` / `FUNCTION_PINS` への言及) も `fold_scan.py` は「落ちる」に数え、`fold_check.py` は自分が名指す関数がこの checkout に無い compile 失敗を crate の名前を出して報告する alice-det-math を定義する repository は利用者に数えず、その旨を log に出す
- `function-paths.toml`: 公開の Rust の path から `FUNCTION_PINS` の名前への表 (`[paths]`)、型からその method の pin への表 (`[types]`、`w.norm(..)` のような呼び出しは path を持たないので型を使えば全部を数える)、pin を持たない関数と理由 (`[no_arithmetic]`) 呼び出し元の source を読む道具が使う `tests/golden.rs` が source から同じ text を導いて完全一致を求めるので、行の無い公開の関数も関数の無い行も落ちる 全 pin に path があることも確かめる `simd::X` は scalar の pin `X` に対応する (前提は `tests/simd_parity.rs` の bit 一致で、kernel が scalar の pin を持ち parity で試されていることを試験で確かめる)
- 関数ごとの識別子: `FUNCTION_PINS` (公開の数値関数ごとに名前と 32 byte) と const の検索 `function_pin(name)` を足した (無い名前は const 文脈では compile で止まる) 識別子は名前、grid の pin (`<name>_dense` があれば 2 つ)、その関数自身の IEEE 特殊値の hash の fold 呼ぶ関数の分だけを fold すれば、関数の追加や呼ばない関数の変更で自分の識別子が動かない `SEMANTICS_ID` は変わらない (特殊値の関数ごとの hash `tests/golden.rs` の `FUNCTION_SPECIALS` は fold しない) `tests/golden.rs` が記録した pin から表全体を計算し直して一致を求め、特殊値の走査が訪ねる関数と名前が一致することを確かめる `sin` の符号付きゼロだけを失うと `sin` の hash だけが動く
- CI: 共有の `scripts/semver_gate.py`、`scripts/test_semver_gate.py`、`scripts/release_baseline.py`、`scripts/test_release_baseline.py` の subprocess に `encoding="utf-8"` を明示した (text mode は既定で locale の符号化で読むため)
- CI: `downstream-fold.yml` の手動 run に入力 `override` (`ALICE-X=ci/<branch>@<40 桁>[,…]`) を足した 一覧にある crate の wave file の entry をその wave branch に置き換えて build する (`scripts/fold_check.py --override` / `$FOLD_OVERRIDE`) wave file の entry と同じく、SHA が branch の先端で CI が green であることを確かめるので、通らない crate を通すことはできない 一覧に無い crate、ci/ でない branch (`ci/` だけも)、短い SHA、同じ crate を 2 度名指すのは入力の誤りとして落ちる 試験 `scripts/test_fold_check.py` (入力の規則、CI が red の branch を指すと red のまま、`plan` と `consumer` を `main()` から flag と環境変数の両方で走らせ、build に渡る entry が override の branch@SHA であること)
- CI: `.github/fold-consumers.txt` (識別子が動くと compile が落ちる crate) と新しい `.github/fold-movers.txt` (識別子を使うが compile は落ちない crate) を手で持たず、`scripts/fold_scan.py` が owner の全 public repository の `main` (既定の branch ではない) を走査して突き合わせる 依存に alice-det-math を持つ repository だけ Rust の source を取り (blobless sparse clone)、`has no row in …_BY_DET_MATH` の表と `alice_det_math::SEMANTICS_ID` を名指す compile 時の assert を「落ちる」、それ以外の使用を「動く」とし、一覧と違えば落ちる 走査が 0 件でも落ちる private repository は走査しないことを log に出す 結果は repository、main の SHA と走査の規則 (`fold_scan.py` 自身の hash) で cache する (規則が変われば main が同じ repository も走査し直す) 毎日 (`.github/workflows/fold-scan.yml`) と、consumer を build する run (`downstream-fold.yml` の scan job) で走る 走査で ALICE-Edge は落ちない (`SDF_SEMANTICS_BY_DET_MATH` は doc comment だけ) と分かり一覧から外した (8 crate) 試験 `scripts/test_fold_scan.py`
- CI: SEMANTICS_ID を動かす commit で、その識別子を自分の識別子に fold する下流の crate (`.github/fold-consumers.txt` の crate: Font / Kinematics / LLM / LOL / ML / Physics / SDF / Zip) をこの commit に向けて build する `.github/workflows/downstream-fold.yml` と `scripts/fold_check.py` を足した crate ごとに `.github/fold-wave.toml` が build するものを決める (`main` = その main に新しい識別子の行が既にある、`{ branch = "ci/…", sha = "<40 桁>" }` = その wave branch、SHA が branch の先端で CI が green であること) 下流の alice-det-math の要求をこの版に書き換え、alice-det-math の全 source をこの checkout に patch し、`cargo metadata` で解決した alice-det-math が全部この checkout であることを確かめてから `cargo check --lib` する (patch が効かず古い det-math で build して通るのを red にする) 行の欠落 (表に行が無い、または Font の `DET_MATH_GENERATION` のように記録した識別子を compile 時に確かめる assert) は crate と表の名前を出して落ちる この checkout でない alice-det-math が resolve に残る時は、それを引く package と要求 (`via <package> <版> (alice-det-math <要求>)`) を出して落ちる 一覧に無い・wave file に entry が無い・0 crate・SHA が古い・CI が green でない・要求はあるが resolve に alice-det-math が 1 つも無い (default の build が有効にしない optional / target 限定の依存) 時も落ちる 識別子が動かない commit では crate を build しない (2 つの識別子を読んで比べた件数を log に出す) 試験 `scripts/test_fold_check.py` (使い捨ての det-math と下流の crate で、行あり・行なし・patch が届かない・sibling・wave branch・古い SHA・CI が green でない・要求なし・入力の規則・tally・識別子の読み)

- `tanh64` / `hypot64` (版 0.6.1、追加だけ): 決定論の `f64` の `tanh` (`|x| ≤ 0.7` は Taylor 級数 25 項 = `x + x·z·P(z)`、残りは結果の `2^-60` 未満、それより上は fdlibm `expm1` の `1 − 2/(t + 2)` で `t + 2` を two-sum にし、商の厳密な剰余と引き算の誤差を最後にまとめて足して 1 回だけ丸める、22 以上は `±1`、奇関数を bit で保つ) と `hypot` (大きい方が `2^±500` を越えると両方を `2^∓600` で拡大縮小、`x² + y²` を Dekker の積と Knuth の和で厳密な double-double にし根を Newton で 1 回補正、無限大は NaN に勝つ) 誤差は正しく丸めた値に対し両方 ≤ 1 ulp: 生成器 `scripts/gen_tanh_hypot64_reference.py` (seed 20261029、mpmath 400 bit) の表 `tests/data/tanh64_reference.txt` (6513 行) / `hypot64_reference.txt` (5251 行) で測定最大 1、同じ生成器の大きな掃引 (300513 / 262501 行) でも最大 1、真値に対しては掃引で tanh64 0.775 ulp / hypot64 0.750 ulp (表の行では 0.669 / 0.735、表は真値との差を ulp 単位で 4 列目に持ち試験が ≤ 1 を assert する) `expm1(±2x)` に基づく小さい引数の式は `expm1` が結果より 1 binade 上にあって誤差を 2 倍で運ぶので使わない ピタゴラス数は 2^-1070 から 2^1000 の倍率で正確 (`tests/tanh_hypot64_oracle.rs`) `SEMANTICS_ID` は覆う関数が増えた理由だけで `6fc214e924c53557f33775df51f1f8dfe2f246d67a9e493d6fb5837d999022f2` に動き、既存の関数の pin は 1 つも動かない ⇒ 0.6.0 の `a2a11b9b826227fa7a9ed8ab2c1ce63dbb07ad4c39aa2c46a363ddea6b47dbe9` を `PREVIOUS_SEMANTICS_IDS` に載せ、0.6.0 の pin 表と specials の掃引を凍結した写しで再現を試験する (`every_previous_identifier_is_backed_by_a_reproduced_pin_table`) `scripts/semantics_versions.toml` に `"0.6.1"` の行

- CI (ALICE-Law G11): shared-files と G11 の表の pin を ALICE-Law ba0cdcda に上げ、README の ALICE-Law の block を再生成した clippy canary の 4 file (`scripts/clippy_canary.py` と生成器と各試験) を表の目標 (ALICE-Analytics の main の bytes) にした
- 版が識別子を名指す試験: `scripts/semantics_versions.toml` に版ごとの `SEMANTICS_ID` を 1 行ずつ記録し (0.5.0 / 0.5.1 / 0.6.0)、`tests/semantics_version.rs` が crate の `SEMANTICS_ID` を自分の版の行と比べる (識別子を変えて版を変えないと落ちる、版の行が無くても落ちる) `scripts/semantics_versions_check.py` はその表を base と比べて追記だけを許す (行の変更・削除は finding、比べた行が 0 なら失敗) ci.yml の clippy job と preflight で走る
- G4: `powf64` と `erf64` の多項式の 58 段すべてに、その段を 1 回丸め (`mul_add`) にすると出力が変わる入力を `tests/contraction_goldens.rs` に固定した (`erf64` 49 件、`powf64` 9 件は両方の引数を持つ `CASES_POW`) `tools/contraction-search` に `--pow-erf` (library の source から生成した写しで全段を切り替えて抽出) と `--pow-erf-enumerate` (段の変数を走査し、入力を逆に組み立て、写しの段がその値を読む時だけ採る) を足した 抽出で 54 段、走査で `powf64` の `L4` / `L5` / `P4` と `erf64` の `SB6` `--check-pins` はこの 58 段のどれかに固定値が無いと失敗する
- `erf64` / `erf` (`src/erf.rs`): 決定論の誤差関数 `erf64` は musl `erf.c` (fdlibm `s_erf.c` 由来、|x| の 4 区間の有理近似、裾は `exp(-x² - 0.5625 + R/S)/x`、`1/0.35` の切り替えは上位語 `0x4006db6d` の値) で、指数は `exp64` を使う `erf` は `erf64` を 1 回丸める 試験 `tests/erf_accuracy.rs`: mpmath 2400 bit の正しく丸めた値 (`scripts/gen_erf_reference.py`、binary64 6492 点 / binary32 7250 点) と比べ、`erf64` は最大 1 ulp、`erf` は最大 0 ulp、分岐ごとに測った点を数え 0 の分岐と短い表は失敗 erf を tanh 近似の形 (GELU の tanh 形) に替える変異は 6004 ulp で失敗する
- `clamp64` (`f64` の `clamp`、同じ規則)、`argmax` / `argmin` (slice の中で NaN でない要素の G2 の最大 / 最小に等しい最初の要素の位置、NaN は選ばない、`+0` は `-0` より上、等しい値は先のものを残す、空と NaN だけは `None`) と、payload を持つ値の流れに同じ規則で選ぶ `Select<T>` (`greatest` / `least` / `offer` / `into_inner`) 試験 `tests/clamp_argmax_law.rs` (規則から書いた期待値、特殊値の 3 つ組の全 343 通りで slice と流れの形が一致)、7 関数の固定値を `tests/golden.rs` と `specials` に足した

- G4: exp64 の `P4 + t * P5` と ln64 の `LG5 + w * LG7` の段を見分ける入力を `tests/contraction_goldens.rs` に pin した (計 47 件) 抽出では届かない (1 入力あたり約 2^-42) ので、`tools/contraction-search --enumerate STEP LO HI` が段の変数を 1 binade たどり、段の和が丸めの境目から積の 1 ulp 以内にある値だけを訪れる (残差 (K·n + V0·K) mod G を Lefèvre の再帰で解く、総当たりと比べる試験付き) 倍精度の kernel の多項式の段はすべて見分ける入力があるか出力で等価と示されたので、conformance の G4 を fail-known から pass にした
- `law_bits` module: `f32_bits` / `f64_bits` は Law の識別子や digest を作る元の浮動小数のビットを返し、既定の NaN (`CANONICAL_NAN_F32_BITS` = `0x7FC0_0000` / `CANONICAL_NAN_F64_BITS` = `0x7FF8_0000_0000_0000`) 以外の NaN を `NonCanonicalNan` (そのビット付き) で拒む (読み替えない) 判定はビットの整数比較だけで、どの target でも同じ 試験は f32 の NaN のビットの並びを全て (2 × (2^23 − 1)) と f64 の NaN の符号・quiet bit・payload の各ビットを比べる
- CI: `scripts/release_baseline.py` (と試験): 公開を凍結した repo の比較の基準を、main で `[package].version` を変えた最も新しい第 1 親の commit の直前の commit から求める (workspace の版、改名を辿る、版を変えうる commit だけを読む、読めない manifest は error、基準の commit に crate が無い時に introduced (比べるものが無い) とするのは、そこの manifest が別の名前の package を持たず、それまでの第 1 親の line のどの Cargo.toml もその名前を持たなかった時だけで、移した manifest や base-package の無い改名は error) `scripts/semver_gate.py` に `baseline = registry / bump / auto` と改名の前の名前 `base-package` を足した: bump はその commit を `--baseline-rev` で比べ、step をその commit の版から決め、HEAD の版がその commit の版以下なら拒む、auto は crates.io と bump の基準の新しい方と比べる、読めない基準は通さない `release_baseline.py` と試験は semver-checks の workflow の paths (`.github/paths/semver-checks.txt` と `on.pull_request.paths`) に入り、試験は workflow と preflight で走る どちらも ALICE-Law の共有の file の移動 (21cbc8d) の owner の写しで、`.github/shared-files-pin` を ALICE-Law c19f2ea (計画した行をこの版の bytes に計画し直した表) に移した
- `semantics::check_semantics_against(stored, current, previous) -> SemanticsCheck` (const fn) / `semantics::verify_semantics_against` (`Result<SemanticsCheck, SemanticsMismatch>`) / `semantics::SemanticsMismatch` (`stored` と `expected`、Display、`std` で `Error`): 保存された 32 byte の識別子を、呼び出し側が渡す自分の現在の識別子と以前の識別子で分類する ALICE の crate が自分の識別子で同じ比較をそれぞれ書いていた (Zip / ML / Edge / Sync / SDF / Kinematics) ものを 1 つにする `check_semantics` はこの関数をこの crate の識別子で呼ぶ形にした (結果は同じ) 試験 `tests/semantics_against.rs` (3 つの結果、以前の一覧の全位置と逆順、現在の識別子が一覧にもある時は Verified、全 byte の 1 bit 違い、自分の識別子では `check_semantics` と一致、const の文脈、Err の値と message の形、`std::error::Error`) `scripts/api_boundary.toml` に 2 関数を local として足した (境界の列挙 3 件) 版を 0.5.2 にした (追加のみ、crates.io への公開はしない)
- CI (ALICE-Law G7 / G8): 公開 API の境界を rustdoc JSON から列挙して判断表と照合する `scripts/api_boundary.py` (試験 `scripts/test_api_boundary.py`、ALICE の他の crate と同じ中身の file) と判断表 `scripts/api_boundary.toml` を足し、ci.yml の clippy job と preflight で走らせる 列挙は 1 件 (`semantics::check_semantics`、local) で、bytes / text の読み書き・非 Rust ABI・serde / FromStr / Read の impl は 0 件 G7 / G8 の `n/a` の根拠をこの検査と実測した変異 (bytes を返す関数・bytes を読む関数・FromStr・extern "C" を 1 つ足すと失敗) に置き換えた 共有 file の検査の pin (`.github/shared-files-pin`) を ALICE-Law `20a895c` に進めた (新しい写しを表が載せる前の段階を許す検査器) 挙動の変更なし
- 試験 (ALICE-Law G4): 倍精度の多項式の内側の段 (`exp64` の P2 / P3、`atan64` の AT[4]〜AT[8]、`asin64` の PS4、`ln64` の LG3 / LG4) で積和が 1 回の丸めに縮約されると変わる入力の出力 bit を `tests/contraction_goldens.rs` に 25 点足した (計 45 点、debug と release) 入力は新しい `tools/contraction-search` (独自の workspace) で探した: 段の変数が最大の帯から入力を引き、段を 1 回の丸めにした値と 2 回の丸めの値が違うもの、さらに多項式の値が違うものに絞り、残りだけを両方の版で評価する (写しの kernel は評価した全入力で library と bit で比べ、違えば失敗) 再生成の command は試験の冒頭にある CI の test job と preflight に `--check-pins` の検査を足し、tool が模す段の pin がその段を見分けることを毎回確かめる (確かめた数が 0、または tool が模さず先頭項の一覧にも無い段の名前なら失敗、tool 自身の試験も走らせる) `exp64` の P4 と `ln64` の LG5 には入力が見つからず、G4 は fail-known のまま (測定は `alice-law-conformance.toml`) 挙動の変更なし
- CI: text の file の行末の検査 `scripts/check_eol.py` (試験 `scripts/test_check_eol.py`) と `.github/workflows/eol.yml` を足した `git ls-files --eol` で text の file が index か working tree で CRLF / 混在なら失敗 (`-text` と binary は除く、比べた数を出し 0 件は失敗)、workflow は ubuntu / macos / windows で走り、preflight にも同じ検査を足した (ALICE の crate で同じ中身の file)
- 試験 (ALICE-Law G4): `exp64` / `atan64` / `asin64` / `acos64` / `ln64` / `log10_64` の多項式の先頭項で積和が 1 回の丸めに縮約されると変わる入力の出力 bit を固定する試験を追加 (20 点、debug と release の両方) 挙動の変更なし
- ALICE-Law G4: `k_sin64` / `k_cos64` (f32 `tan` の倍精度 kernel) を `src/double.rs` から f32 `tan` の関数本体の中へ移し、`tan` 以外から呼べないことを compiler が保証するようにした 2 つ目の呼び出し元は、その経路の積和の縮約を見分ける golden が先に要る (f32 `tan` の出力では最終の組み合わせの縮約が全入力で等価なことを確かめた) 出力の bit は変わらない

- CI (ALICE-Law G9): `scripts/id_move_check.py` (ALICE の識別子を持つ crate で共有、ALICE-Zip と同じ file) を追加 最新の release tag の公開版と作業 tree で `SEMANTICS_ID` の値を読み、以前の識別子の一覧に残す移動は `previous-tests` (pin table を再計算する試験) がそのままでは通り旧値を抜くと落ちることを、それ以外の移動は破壊的な版を求め、どちらでも CHANGELOG に両方の値を求める (ci.yml の clippy job と preflight)
- CI (ALICE-Law G11 (c)): 他の crate と同じ bytes で持つ file を ALICE-Law の表 (`conformance/shared-files.toml`) と照らす `scripts/shared_files.sh` を足した 表と検査器 `scripts/shared_files_check.py` は `.github/shared-files-pin` の revision で ALICE-Law から取り、両方の SHA-256 を照らす commit された tree (`git archive HEAD`、Windows の改行変換を受けない) の写し 82 件が表と一致すること (pending の行は variant の 1 つであること)、表の path が在るのに列挙も exempt もされていないこと、比較 0 件を失敗にする docs-lint job (3 OS) と preflight で実行し、`scripts/test_shared_files.py` で 1 byte の反転・誤った SHA-256・壊れた pin が失敗することを確かめる `alice-law-conformance.toml` の G11 の (c) を検査に載せた (pending の 10 行が uniform になるまで fail-known、残りは gate ごとの 3 点の揃い)
- CI: README の ALICE-Law 節の検査 (law-readme-block.yml) を preflight でも同じに走らせる `scripts/law_readme_block_check.py` と試験 `scripts/test_law_readme_block_check.py` を足した (ALICE-DB と同じ中身の共有 file、workflow の check の引数と節の pin の生成器を使い、比較 0 件・件数の行なし・pin が無い・fetch の失敗は失敗、未 commit の入力は検査していないと表示) 試験は CI と preflight で走る
- ALICE-Law G4 / G5: release の試験を CI の test job の全 runner (aarch64 は macos-latest と ubuntu-24.04-arm) に足し、`signed_zero` / `exact_cancellation` / `golden` / `dense_golden` を `run_tests.sh` で名前と件数を指定して必須にした `tests/exact_cancellation.rs` (IEEE 754 / C99 F.10 で厳密になる 12 + 9 の結果を bit で固定) と `tests/dense_golden.rs` (27 関数を各約 2^21 点で固定) を足した `tests/exhaustive_f32.rs` と新しい `.github/workflows/exhaustive-f32.yml` で f32 の単項 12 関数 (sin cos tan exp ln log2 log10 atan asin acos tanh cbrt) を全 2^32 入力で固定し、release で x86_64 と aarch64 の各 native runner で実行する (source・manifest・toolchain・検査自身の変更時と毎週、`scripts/exhaustive_count.py` が関数ごとの入力数 2^32 を確かめ、0 件や不足で失敗する) `alice-law-conformance.toml` の G5 を pass にし、G4 は覆う範囲 (f32 の単項 12 関数・dense で見える 6 kernel・f64 の 5 kernel の最外段) と残り (k_sin64 / k_cos64、f64 の 5 kernel の先頭項、f32 の 2 引数関数) を書いた fail-known にした
- ALICE-Law G2: f32x8 の Law の最大・最小 `simd::max` / `simd::min` を足し (IEEE maximumNumber / minimumNumber、`-0 < +0`、正準 NaN、scalar の `max` / `min` と lane ごとに同じ bit)、`simd::exp` の指数の clamp をそれに通した (出力の bit は変わらない) `clippy.toml` で `f32` / `f64` の `max` / `min` / `clamp` と `wide::f32x8` の `max` / `min` / `fast_max` / `fast_min` を禁止し (canary 18 行)、test の 7 箇所を helper に した `tests/simd_parity.rs` に全ての特殊値の組と tie の試験を足した
- CI (ALICE-Law G13): `clippy.toml` で `HashMap` / `HashSet` を禁止し (canary 8 行)、`src/` に thread・並列の iterator・hash の集合が無いことを確かめる `tests/no_unspecified_order.rs` を足した (CI は `run_tests.sh no_unspecified_order=2` で件数も見る) `alice-law-conformance.toml` の G13 を pass にした
- CI (ALICE-Law G3): fma の結果全体を negate する形の検査を追加 (ALICE-LOL と同一の構文木の前段検査 `tools/no-outer-fneg-of-fma` を `--locked` で、最適化後の LLVM IR の検査 `scripts/fneg_fma_ir_check.py` と試験 `scripts/test_fneg_fma_ir_check.py`、47 個の probe `tools/fneg-fma-ir-probes/`) この crate の source に fma の呼び出しは無いので、`scripts/no-outer-fneg-of-fma-allowlist.toml` に `expected-fma-calls = 0` / `expected-src-fma-calls = 0` と IR の下限 0 を宣言し、最初の呼び出しは件数で、negate する形は形で失敗する 構文木の検査は test job と preflight、IR の検査は新しい `.github/workflows/g3-ir.yml` が x86_64 と aarch64 (C の build script を持つ依存が無いので両方 ubuntu-latest で cross) で source・manifest・toolchain・検査自身の変更時と毎週実行 `alice-law-conformance.toml` の G3 を fail-known から pass にした
- CI (ALICE-Law G14): 浮動小数点の結果を変える build の flag を静的と動的の 2 段で検査する (ALICE-DB と同一の `scripts/build_config_guard.py` / `scripts/build_flags_check.py` と test) 静的は target/ 以外の設定・script・Rust を comment を除いて読み、`target-cpu=native`、素の literal でない target-cpu / target-feature / llvm-args の値、command や file から取った RUSTFLAGS、fast-math 系の flag、sse / sse2 を外す target-feature を検出する simd-paths job の native leg と preflight の同じ行は試験の build なので `scripts/build_config_allowlist.toml` に行の完全一致で許可した 動的は新しい target dir で `cargo check -v` を走らせ、cargo が rustc に実際に渡した flag を読む 静的は docs-lint job (ubuntu / macOS / Windows)、動的は新しい build-flags job (ubuntu / macOS、default / all-features / no-default) と preflight で実行
- `tests/float_environment.rs` (ALICE-DB と同一): round-to-nearest-even と subnormal が flush されないことを実行時に確かめる test test job (5 OS) の debug と release で `scripts/run_tests.sh float_environment=2` を通して実行 (2 本とも通らなければ失敗) `alice-law-conformance.toml` の G14 を fail-known から pass にした
- `scripts/run_tests.sh` (+ `scripts/test_run_tests.py`、ALICE-DB / ALICE-Analytics / ALICE-Edge / ALICE-Zip と同一): 名前を挙げた test binary の通過件数が足りなければ失敗する (`name=N` で最低件数を指定) (ignore や cfg で消えた test が空の成功にならない) docs-lint job で script 自身の試験も実行

### Changed
- CI (ALICE-Law G11): `.github/shared-files-pin` と `.github/g11-table-pin` を ALICE-Law 01ed6777 に、`.github/public-text-pin` を新しい `scripts/public_text.sh` が求める ALICE-Law a5824065 (持ち主の ALICE-Audit と同じ) に進め、共有の写しを表が移行先とする各持ち主の main の bytes にした: `scripts/id_move_check.py` と試験、`scripts/fneg_fma_ir_check.py` と試験、`scripts/test_shared_files.py` (ALICE-Analytics)、`.github/workflows/public-text.yml` / `scripts/public_text.sh` / `scripts/test_public_text.py` (ALICE-Audit) README の ALICE-Law block を同じ rev で作り直した
- CI (fold scan): 自分の manifest で alice-det-math を 1 つの release (`=x.y.z`) に固定する crate の中で識別子を使う file は、`.github/fold-frozen.txt` が宣言していれば凍結した generator として表に出し、動くものとは数えない (宣言の無いものは動くもの、宣言したのに見つからないものは差) ALICE-Edge の `scripts/gen_db_fixture` (alice-det-math 0.4.0 の fixture を書く) を宣言し、関数ごとの pin を持つ ALICE-Edge を fold-consumers に移した
- CI (共有の写し): `scripts/id_move_check.py` と試験、`scripts/entropy_guard.py` と試験を ALICE-Law 99dd3df4 が計画した ALICE-Analytics の bytes にした (entropy_guard の許可は repo ごとの `scripts/entropy_guard.toml`、この repo は許可 0 件なので file を置かない)
- CI (ALICE-Law G11 (c)): `.github/shared-files-pin` と `.github/g11-table-pin` を ALICE-Law 99dd3df4 (release_baseline / test_id_move_check / entropy_guard の目標をこの版の bytes に付け替えた表) に上げ、README の ALICE-Law の節をその版で生成し直した
- CI (共有 `scripts/release_baseline.py`): `bump_baseline` は push した commit (merge-base..HEAD の first-parent) を main にあるものとして先に読む そこで版が変わる最新の commit の親が base で、早送りで着地した後に main が出す base と同じになる (ci/** の版上げは main にまだ無いので、main の線だけを読むと着地の前と後で base が違った) 版の変化が無ければ従来どおり merge-base から main の線を読む `scripts/id_move_check.py` と `scripts/semver_gate.py` が使う
- CI: wasm32-wasip1 の job の wasmtime を v49.0.2 に固定し、配布物を SHA-256 (a4d6e9e3…、release の digest と手元の再計算で一致) で照合して retry 付きで取り、binary を cache する 配布元が落ち続けた時は同じ版の wasmtime-cli を crates.io から `cargo install --locked` で作る `wasmtime --version` が動かなければ fail (setup action は latest を選び、配布元の HTTP 504 で job が落ちていた)
- CI (`downstream-fold.yml`): `SEMANTICS_ID` が動かない push でも、`.github/fold-consumers.txt` / `.github/fold-wave.toml` の変更で加わった crate と entry が変わった crate を build する (これまでは識別子が動くか手動の force の時だけ build し、一覧の変更で加えた crate は 1 度も build されなかった) `fold_check.py plan --base <ref>` がその crate を `changed` に書き、`tally --expect` は対象が 0 件か、どれかが通らないと fail 試験 `scripts/test_fold_check.py` (一覧の追加・wave branch への変更・削除だけ・override・base に一覧が無い・base の一覧が読めない、と `--expect` の 0 件・一覧に無い名前)
- CI: `.github/fold-consumers.txt` に ALICE-Analytics、ALICE-DB、ALICE-Ephemeris を足し、`.github/fold-movers.txt` から ALICE-Analytics と ALICE-Ephemeris を外した 3 crate の main は det-math の識別子ごとの行を持つ fold の表を持つようになり、知らない識別子で compile が止まる (`scripts/fold_scan.py check` が 5 件の違いを出していた、今は 0 件)
- CI (ALICE-Law G11): `.github/shared-files-pin` と `.github/g11-table-pin` を ALICE-Law 1ee24039 (`scripts/test_libm_dependency_guard.py` の新しい bytes を計画した表) に上げる
- CI: `scripts/test_libm_dependency_guard.py` と `scripts/test_entropy_guard.py` は試験用の tree を 1 つの一時 dir の下に作り、試験の終わりに消す 以前は tree ごとに作った一時 dir が残っていた 子 process で試験を専用の一時 dir で走らせ、何も残らないことを確かめる試験を足した
- `assert_function_pins` の doc: 置き場を top-level の `const _` と書いた `cargo check` は fn 内の `const { .. }` と未使用の関連 const を評価しない
- CI (ALICE-Law G9 / G11): 識別子の移動の検査器 (`scripts/id_move_check.py` と試験) を共有の新しい bytes にし、新しく足した associated const を受けるようにした 他の共有の file も ALICE-Law 40973a8a の表が計画した bytes にし、shared-files と G11 の表の pin を上げた

- 版を 0.6.0 にした: 0.6.0 が `SEMANTICS_ID` `a2a11b9b826227fa7a9ed8ab2c1ce63dbb07ad4c39aa2c46a363ddea6b47dbe9` を名指す 0.5.2 は crates.io に公開されず、git の rev をまたいで 2 つの識別子 (`a2e46794…` の後 `a2a11b9b…`) を持っていた 版を変えずに識別子が動くと、版で識別子を引く表 (消費者の既知の識別子の一覧) が引けない
- CI: 共有の写し 6 件を ALICE-Law 5f6679d6 の表が計画する bytes (ALICE-Analytics の main) にした: `.github/workflows/eol.yml` と `.github/workflows/public-text.yml` (`actions/checkout` v5.1.0 → v7.0.1、`actions/setup-python` v6.3.0 → v7.0.0、手順は不変)、`scripts/gen_clippy_canary_calls.py` と試験 (生成する `clippy_canary_calls.tsv` は不変)、`scripts/id_move_check.py` と試験 `scripts/preflight.sh` に CI の G11 self-check を足した
- CI (ALICE-Law G11): `scripts/shared_files.sh` は `.github/shared-files-pin` の `visibility private` 行を検査器の `--private` として渡す (非公開の repo は表に載らないので、表の path を持つ写しを各行と比べる、行の無い pin は public で従来どおり) `.github/shared-files-pin` と `.github/g11-table-pin` を ALICE-Law 5f6679d6 に上げ、README の ALICE-Law の節を 5f6679d6 から作り直した (節の revision は shared-files-pin と同じでなければならない、`--private` を持つ検査器と、`shared_files.sh` / `test_shared_files.py` の新しい bytes を target にした表、共有の写し 96 件を比べて 0 件の不一致)
- **Breaking:** `SEMANTICS_ID` が `a2e46794a49b62730d8eb75d10e6dbfdd59d6562a985ae94c716fc637a57e3cf` から `a2a11b9b826227fa7a9ed8ab2c1ce63dbb07ad4c39aa2c46a363ddea6b47dbe9` に動く (公開済みの 0.5.1 の `85e0884623b154a3b2b264374907b6cbac09307ca3f9a08339e48c567d3cb315` から見ると、この [Unreleased] 全体で `a2a11b9b826227fa7a9ed8ab2c1ce63dbb07ad4c39aa2c46a363ddea6b47dbe9` に動く) `sin` / `cos` / `sin_cos` (`|x| ≥ 2¹³`)、`powf` (負の底)、`powf64` (fdlibm `e_pow.c`)、`hypot` (両方 subnormal) の bit が変わり (下の Fixed)、`erf` / `erf64` が表に加わった (公開数値関数は 59 から 61、固定値は 63 から 65) `PREVIOUS_SEMANTICS_IDS` は空のまま: `a2e46794…` は `Mismatch` になり、`tests/golden.rs` が `a2e46794…` の固定値の表 (`GOLDEN_A2E46794`) を持ち、`the_a2e46794_identifier_is_rejected_because_exactly_these_functions_changed` が動いた固定値がちょうど `sin` / `cos` / `sin_cos` / `powf` / `hypot` / `powf64` / `specials` であることを示す 0.4.0 と 0.5 の表から動いた固定値の組もこの分だけ増える `tests/dense_golden.rs` の `sin` / `cos` / `powf64` の digest と `tests/exhaustive_f32.digests` の `sin` (`5dbb9864b2587a59`) / `cos` (`15f9e88bd57b4b6d`) の全 2^32 入力の digest も記録し直した (x86_64 と aarch64 で一致) 版は 0.5.2 のまま (crates.io への公開を凍結している間は版を動かさない) 消費者は git の rev を移す時にこの変更を受け取る
- **Breaking:** `metric::clamp` と `simd::clamp` が ALICE-Law G2 の規則に従う: この crate の `max` / `min` による `min(max(x, lo), hi)` で、NaN の `x` は既定の NaN 等しい 0 の組は G2 の順 (`clamp(-0, +0, 1)` は `+0`)、NaN の境界は境界にならない (`clamp(1, NaN, 2)` は `1`、これまでは NaN)、逆転した境界では上限が勝つ (`clamp(5, 3, 1)` は `1`、これまでは `3`) 試験 `tests/clamp_argmax_law.rs` (規則から書いた bit の表、scalar / f64 / f32x8)、`tests/nan_in_nan_out.rs` は NaN の `x` だけを NaN の位置として見る `SEMANTICS_ID` が `85e0884623b154a3b2b264374907b6cbac09307ca3f9a08339e48c567d3cb315` から `a2e46794a49b62730d8eb75d10e6dbfdd59d6562a985ae94c716fc637a57e3cf` に動く (`clamp` の bit が変わり、下の 7 関数が表に加わった、公開数値関数は 52 から 59、固定値は 56 から 63) `PREVIOUS_SEMANTICS_IDS` は空になる: 0.5.0 (`135c407d…`) と 0.5.1 / 0.5.2 (`85e08846…`) の識別子は `Mismatch` になり、`tests/golden.rs` の `the_0_5_identifiers_are_rejected_because_exactly_clamp_changed` が両方の固定値の表から動いた固定値がちょうど `clamp` と `specials` であることを示す 版は 0.5.2 のまま (crates.io への公開を凍結している間は版を動かさない) 消費者は git の rev を移す時にこの変更を受け取る
- Licence: `Apache-2.0` → `LicenseRef-Proprietary`
- CI (ALICE-Law G11): `.github/shared-files-pin` と `.github/g11-table-pin` を ALICE-Law 9cb423c9 に上げた (self-check が pin と crate の tree を commit した bytes で読み、subprocess の出力を UTF-8 で読むので、Windows の checkout でも検査する) 共有の写しの bytes は同じ
- CI (ALICE-Law G11): ci.yml の clippy job に ALICE-Law の `scripts/g11_self_check.py` (`.github/shared-files-pin` の revision の checkout) で表・行・写し・manifest を照らす step を足した `scripts/id_move_check.py` と試験が表の目標の bytes になり、目標から外れた写しが 0 件になったので `alice-law-conformance.toml` の G11 を fail-known から pass にした
- 試験: digest を固定する試験は浮動小数の bit を `tests/support/digest_bits.rs` (`law_bits` module を呼ぶ) からだけ読む (`bits32` / `bits64` / `out32` / `out64` は既定の NaN `0x7FC0_0000` / `0x7FF8_0000_0000_0000` 以外の NaN を拒む、bit の並びから作った入力は `pattern32` / `pattern64` でそのまま読む) `tests/dense_golden.rs` と `tests/exhaustive_f32.rs` は NaN を既定の NaN に読み替えてから hash していたので、関数が演算の NaN をそのまま返しても digest が変わらなかった 今は試験が落ちる 固定した digest は変わらない `scripts/law_bits_check.py` が digest を計算する試験 file (SHA-256 / BLAKE3 / FNV-1a) の `to_bits` を見つける (digest の試験が 0 件なら失敗) CI の docs-lint と preflight で走る
- 試験: `tests/golden.rs` の pin の入力 (grid32 / grid64 / dense64 / 2 引数・3 引数の組の index / `SPECIALS32` / `SPECIALS64`) を bit の SHA-256 と件数で固定した (`reference_inputs_are_frozen`) pin は `SEMANTICS_ID` に畳まれるので、入力の編集は算術の変更と同じに pin と識別子を動かしていた 固定した値は入力の定義から独立に作り直した値 (Python、f32 の演算は f64 で計算して f32 に丸める) dense の格子と組の index の式を関数にして、pin を作る code とこの試験が同じものを使う 出力 bit と `SEMANTICS_ID` は変わらない
- CI: `scripts/run_tests.sh` と試験 `scripts/test_run_tests.py` を ALICE-LLM と同じ bytes にし、`.github/shared-files-pin` を ALICE-Law の新しい版に移す 名前 `lib` を library の単体試験として数えるようになったが、この repository は `lib` を名指さないので各段の試験の名前と件数は変わらない 試験 `scripts/test_public_text.py` を ALICE-SDF と同じ版にした (公開する text の検査を pin の checker で走らせ、置いた note link を tree と commit message で検出すること、pin の 3 行目 `config-sha256` が設定を承認することを確かめる、network を使う) `scripts/public_text.sh` と public-text の pin は変えないので検査の結果は変わらない
- CI: `.gitattributes` に `* text=auto eol=lf` を置き、text の file を保存も checkout も全 OS で LF にした (共有 file は ALICE-Law の表と byte で比べるので、Windows の CRLF の checkout ではずれになる) binary と既存の行はそのまま、`git add --renormalize` で commit 済みの中身は変わらない
- CI (ALICE-Law G3): `tools/no-outer-fneg-of-fma` と `scripts/fneg_fma_ir_check.py` (と試験) を ALICE-LOL と同じ新しい版にした `expected-src-fma-calls` は src/ の library code の fma 呼び出し数 (`#[test]` と test の時だけ成り立つ cfg の下の item と文、test-only の `mod y;` で読み込む file とその子は数えず、test-only の数を別に表示する) この repository の数は変わらない IR 検査は library の source に fma が無いのに IR に fma がある時を失敗にし、library の fma が 0 の時は共有の probe を target ごとに compile して判定を確かめる (0 件実行は失敗) tool は独自の workspace なので repository 全体の format 検査に入っていなかった CI と preflight に tool の format の検査を足した 共有 file の照合の pin (`.github/shared-files-pin`) を、配布中の行を計画された行として持つ ALICE-Law 46a07cc3 に上げた (前の pin の表ではこの新しい中身がずれに見える) `.gitattributes` で `*.sh` を全 OS で LF にした (新しい pin の表は scripts/shared_files.sh も byte で比べ、Windows の checkout の CRLF ではずれになっていた)
- CI: `scripts/test_shared_files.py` の 1 byte を変える試験は、`scripts/run_tests.sh` / `scripts/build_config_guard.py` のうち先に在る共有 file を使う (`scripts/run_tests.sh` を持たない crate でも同じ bytes で走る)

- ALICE-Law G13 を pass に戻した `clippy.toml` で `std::thread::spawn` / `std::thread::scope` (disallowed-methods) と `std::thread::Builder` (disallowed-types) を禁止した (canary 21 行、G2 の行を含む、generic 関数を turbofish 付きで植える生成器で) clippy は path を解決するので、改名した import・`use std as s` 経由・文字列の後ろの呼び出しのどれも lint error になる src/ の tokenizer 検査は 2 段目として残す
- ALICE-Law G13 を pass から fail-known に戻した `src/` の文字列検査は改名した import (`use std::{thread as t}`、`use std as s; s::thread::...`) と、`//` を含む文字列の後ろの呼び出しを見逃していた (行を最初の `//` で切っていた) 検査を tokenizer にして識別子で照合するようにし (comment・文字列・raw string・byte string・文字の literal を除く)、3 つとも失敗するのを確かめた path を解決する clippy の禁止 (`std::thread::spawn` / `scope` / `Builder`) は共有の canary 生成器の更新を待つ
- CI: clippy の canary の表の生成器 `scripts/gen_clippy_canary_calls.py` が generic 関数 (`std::thread::spawn` / `scope` / `Builder::spawn` / `spawn_scoped`) を turbofish 付きで植えるようにした (素の path では型が決まらず compile できないため) 他の行は byte 一致で、この repo の表は変わらない 共有 file の協調更新 (ALICE-Analytics などと同じ中身)
- 試験: `MetricWeights::lipschitz` の拡縮範囲の下端 2^-60 を `tests/metric_degenerate.rs` の `the_lower_end_of_the_unscaled_range_is_pinned` で固定した `s = w1 + winf` が下端の近くで `w1 < 2^-63.5` の時、拡縮しない式の `2·w1²` が非正規数に丸まり拡縮した式と 1 ulp 違う (どちらも閉形式から 1 ulp 以内) ため、下端の位置が出力の bit を決めている 下端を 2^-50 または 2^-63 に動かす変異は従来の試験を全部通っていたが、この試験で red になる 上端 2^60 は bit を決めない (2^50 / 2^63 に動かしても 2·10⁷ 件の無作為入力で bit 一致、拡縮が厳密で `w1²` が `s²` の最下位 bit より小さいため) ことを試験の doc に記載 値・`SEMANTICS_ID` は変わらない
- CI: wasm32 (wasmtime) leg で `metric_degenerate` / `pow_ieee_one` / `accuracy_trig_zeros` / `analytic_metric` も走らせる (preflight も同じ一覧)
- doc: `PIO2_1` 〜 `PIO2_4` の説明を実測に合わせた 旧文の「`|k| < 2^24` で約 24 bit 余分」は全域で相対精度があるように読めたが、400 bit 参照で `sin` / `cos` が 1.4 ulp 以内なのは `|x| ≤ 8192` で、`8192 < |x| ≤ 2^24` では `sin` / `cos` の零点の近くで相対精度が無い (決定論は保たれる)
- CI: 公開 API の互換性の検査を `.github/workflows/semver-checks.yml` (`scripts/semver_gate.py`、ALICE-Law / ALICE-DB / ALICE-Analytics / ALICE-Edge / ALICE-Zip と同一) に置き換えた crates.io の最新の alice-det-math を baseline にし、既定・既定なし・全 feature の 3 組で cargo semver-checks を走らせる 版が公開済みの 0.5.1 と同じ間は次の最小の版 0.5.2 として検査する 旧 job (security-audit.yml、`std,simd` の 1 組を宣言どおりと `--release-type patch` の 2 回、後者は比較件数だけを見ていた) は外した
- CI: 公開する文面の検査の pin を ALICE-Law 5de698e (checker sha256 4b3d9542…) に進めた 新しい版で HEAD の全 file に指摘 0 件
- CI: `scripts/libm_dependency_guard.py` (試験 `scripts/test_libm_dependency_guard.py`) を追加 clippy は `libm::sin` のような libm の自由関数を clippy.toml に path で書いた時だけ止めるので、`libm` を直接依存に足すと G1 の禁止に穴が開く この crate は現在 libm に直接依存せず穴は届かないが、全 Cargo.toml の依存表 (dependencies / dev / build と旧綴り、target 別、workspace.dependencies、patch、replace、`package = "libm"` の改名) のどこかに libm が現れた時点で、clippy.toml (root と配下の全 clippy.toml) が `libm::` の path を 1 つ以上禁止していることと `scripts/libm_ban_check.py` があることを要求する tomllib の解析と行の走査が食い違えば通さず報告し、manifest を 1 つも読めなければ exit 2 CI (docs-lint job、全 OS) と preflight で走る file は他の ALICE-\* crate へ byte 一致で写す前提で、repo 固有の名前を含まない
- CI: 公開する文面の検査の pin を ALICE-Law f9b9000 (checker sha256 84226ec7…) に進めた 新しい版で HEAD の全 file に指摘 0 件
- CI: `scripts/semver_gate.py` が cargo-semver-checks の出力を読む parser であることを `CARGO_OUTPUT_PARSER = True` で宣言し、`scripts/test_semver_gate.py` は module を `import semver_gate` で読むようにした (色の付いた出力を試験する検査器が parser とその試験を見つけられる形 実行時は従来どおり `CARGO_TERM_COLOR=never` と escape の除去) 共有 file の中身を揃える変更で、検査の挙動は変わらない
- CI: clippy の禁止一覧の canary (`scripts/clippy_canary.py`) を追加した 植える呼び出しの表 `scripts/clippy_canary_calls.tsv` は `scripts/gen_clippy_canary_calls.py` が `clippy.toml` から 1 entry 1 行で生成し、CI が再生成して byte で比べる この repo は 6 件 (`disallowed-methods` 5 件と `disallowed-types` 1 件、すべて植える) `scripts/clippy_canary.py` / `scripts/test_clippy_canary.py` / `scripts/gen_clippy_canary_calls.py` / `scripts/test_gen_clippy_canary_calls.py` は ALICE-DB と同じ中身
- CI: 公開する文面の検査の pin を ALICE-Law 779fa44 (checker sha256 e439fdd7…) に進めた 新しい版で HEAD の全 file に指摘 0 件

### Fixed
- `scripts/ci_base.py` (共有 file) と `scripts/test_ci_base.py`: git の出力を UTF-8 で読む (`encoding="utf-8"`) これまでは locale の code page で decode していたので、Windows (cp1252) では git の出力やエラー文に非 ASCII があると UnicodeDecodeError で止まるか別の文字になった 試験は UTF-8 mode を外し locale を cp1252 にした子 interpreter で非 ASCII の commit 件名を読む (encoding の無い対照が化けることも確かめる)

- CI の wasm32-wasip1 の lane と preflight: 手書きの一覧 (10 file) をやめ、lib と全ての test target (27) を wasmtime で実行する `scripts/wasm_tests_check.py` が `cargo metadata` の test target と cargo の log を照合し、走って通らなかった target、`scripts/wasm_test_exclusions.toml` に理由の無い除外、wasm で skip された `#[should_panic]` の試験 (panic=abort) で一覧に無いもの、何も走らなかった run を失敗にする 除外は 0 target、should_panic は 17 件 (digest の helper が NaN で panic することを確かめる試験、拒否そのものは `law_bits` の試験が wasm で走る) repository の file を読む試験のため package の root を同じ path で wasmtime に渡す `tests/semantics_version.rs` の `rows()` は panic でなく `Err` を返し、wasm でも同じく確かめる
- CI の wasm32-wasip1 の lane と preflight: test binary を `target/` から `find | head -1` で選ばず、`CARGO_TARGET_WASM32_WASIP1_RUNNER=wasmtime` で cargo が今 build した binary を実行する (directory の順で選んでいたので、手元に古い version や toolchain の binary が残っていると、それを実行して通ることがあった) 各 test file と lib の unit test は 1 件以上 passed を報告しないと失敗する preflight はこれまで wasmtime が無いと skip していたが、必須にした
- 版の表の append-only 検査の比較先: main への push では push 前の main (`github.event.before`) と比べる (これまでは HEAD の 1 つ前の commit と比べていたので、複数 commit を一度に main へ載せると、同じ push の途中の commit (main に載ったことの無い行) を基準にして誤って失敗した) `before` が無い・全 0・この clone に無い・HEAD の祖先でない時は比較せずに失敗する ci/ と pull request は従来どおり origin/main との merge-base、毎回 比較先の SHA と決め方 (before / merge-base / HEAD~1) を出力する 比較先の決め方は `scripts/ci_base.py` (他の ALICE crate と同じ bytes で共有する file、`semantics_versions_check.py --ci` が使う) に置く (試験 `scripts/test_ci_base.py` と `scripts/test_semantics_versions_check.py` は一時の git repository で、main に載った行の書き換えは失敗・同じ push の中で足して直した行は通る・届かない before は失敗、を確かめる)
- `powf64`: fdlibm `e_pow.c` (FreeBSD msun) の移植に置き換えた (`src/double/pow.rs`) これまでの `exp64(y·ln64 x)` は `x` が 1 の 1 ulp 以内で `|y|` が大きいと指数が 2 重になり (`x = 1 − 2⁻⁵³`、`y = 1e15` で 0.79556、真値 0.89492)、文書の範囲 (`x ∈ [1e-3, 1e3]`、`|y| ≤ 8`) の内でも最大 13 ulp だった 新しい実装は `log2 x` と `y·log2 x` を拡張精度で持ち、有限のすべての組で 1 ulp 以内 特殊値は IEEE 754 `pow` (C99 Annex F.10.4.4) で `powf` と同じ規則 (負の底は整数の指数で符号を偶奇から、非整数の指数で NaN) NaN は canonical な NaN すべての `powf64` の出力が変わりうる (例: `powf64(3, 2.5)` は `0x402f_2d4a_4563_563d` (2.76 ulp ずれ) から正しく丸めた `0x402f_2d4a_4563_5640` に) 試験: `tests/data/powf64_reference.txt` を `x` が 1 の隣で `|y|` が 1e18 まで、負の底、overflow の境目、subnormal の結果、`x ∈ [1e-300, 1e300]` に広げ (6987 組、mpmath 2400 bit)、上限を 16 ulp から 1 ulp にした (最大 1 ulp)
- `sin` / `cos` / `sin_cos` (`f32`、`f32x8` も): `|x| ≥ 2¹³` の引数の精度 単精度の範囲縮小は `|k| < 2¹³` でしか厳密でなく、`sin(1e6)` は 976629 ulp (絶対 2.9e-2)、`cos(131072)` は 448 ulp ずれていた `|x| ≥ 2¹³` は `sin64` / `cos64` (`2^20·π/2` から上は Payne–Hanek) を 1 回丸めて求める (`sin64` が 1 ulp 以内なので結果は `0.5 + 2^-29 < 1` ulp) `f32x8` はその lane を scalar の関数で求め直し、lane ごとに scalar と bit で一致する `|x| < 2¹³` の bit は変わらない 試験 `tests/sin_cos32_large.rs`: `2¹³` の両側から `f32::MAX` までの 10240 点 (`k·π/2` に最も近い値 2000 点を含む) を mpmath 600 bit の正しく丸めた値 (`scripts/gen_sin_cos32_large_reference.py`) と比べて最大 0 ulp、`sin_cos` が単独の呼び出しと一致、`f32x8` の lane が切り替えの両側と非有限の lane の混在で scalar と一致
- `powf`: 負の底を IEEE 754 `pow` (C99 Annex F.10.4.4) の規則にした これまでは負の底をすべて NaN にしていた (偶数の指数でも `powf(-2, 2)` が NaN) 整数の指数は `|x|` の値に奇数なら負の符号を付け (`powf(-2, 3) = -8`)、有限の非整数の指数は NaN、`pow(-1, ±inf) = 1`、`±0` と `-inf` は奇数の整数の指数で符号を保つ (`powf(-0, -3) = -inf`、`powf(-inf, 3) = -inf`) `|y| ≥ 2²⁴` は偶数の整数 正の底の bit は変わらない 試験 `tests/pow_negative_base.rs`: Annex F の特殊値 42 件を bit で、負の底と整数の指数 6264 組を mpmath 400 bit の正しく丸めた値 (`scripts/gen_powf_negbase_reference.py`) と比べて最大 1 ulp (6258 組は一致)、整数の指数の値が正の底の値と bit で一致し符号が偶奇に従うことを約 10 万組で見る
- `hypot`: 両方の引数が subnormal の時に +0 を返していた (`hypot(2⁻¹⁴⁹, 2⁻¹⁴⁹)` は正しく丸めると `2⁻¹⁴⁹`) 2⁶⁴ の倍率でも 2 乗が underflow するため、この場合だけ `f64` で求める (subnormal の 2 乗は `f64` で厳密、和と `sqrt64` と `f32` への丸めが各 1 回) それ以外の入力の bit は変わらない 試験 `tests/hypot_subnormal.rs`: 整数だけの oracle (正しく丸めた bit は √(a² + b²) に最も近い整数そのもの) で約 420 万組と端の値、符号の組み合わせを比べ、比べた組が 400 万を超えない時は失敗

## [0.5.1] - 2026-10-15

### Added

- `max` / `min` / `max64` / `min64` を追加 `f32::max` / `f32::min` (と `f64` 版) は等しい大きさの ±0 の組の符号を規定せず、target ごとに違う (AArch64 のハードウェア命令は既に +0/-0 を返す、IEEE 754-2019 の `maximumNumber`/`minimumNumber` と同じ、x86_64 の命令はどちらかの引数をそのまま返すため `0.0f32.max(-0.0)` はそこで `-0.0` になる) 他の ALICE-\* crate が内部に private で持っていた同じ比較だけの式をこの crate の公開 API として 1 箇所に集約した 両オペランドが NaN の時はこの crate の既存の canonical-NaN 方針 (`tests/nan_policy.rs`) どおり常に canonical NaN を返す (どちらかの payload をそのまま通さない) oracle: ±inf / ±1 / ±subnormal / ±0 / NaN の 9 値格子の全組 (両 width、324 件) を規則から計算した期待値と bit 一致で比較、加えて異なる payload を持つ NaN の全組合せ (f32 36 件 / f64 25 件) が canonical NaN を返すことを別途比較 変異試験: platform の `f32::max`/`min` がこの実装と x86_64 (Rosetta 経由の build で確認) では食い違うが aarch64 (ハードウェアが既に一致) では食い違わないことを確認、また canonical 化を外すと両方の変異で red になることを確認 `SEMANTICS_ID` が `135c407d4249c1c200e4d1be79a12e848ce5c355fc3a918da965849e697ef000` から `85e0884623b154a3b2b264374907b6cbac09307ca3f9a08339e48c567d3cb315` に動く (公開数値関数の数が 48 から 52 に増えた、既存の関数の bit は変わっていない) 0.5.0 の識別子 (`135c407d…`) は `PREVIOUS_SEMANTICS_IDS` に残し、0.5.0 が保存した data は `check_semantics` で読める状態を維持した `specials` 集約 pin (関数の集合全体を畳み込む hash) は release ごとに関数が増えると現行の `specials` pin とはそもそも比較できなくなるため、0.5.0 の sweep を凍結した再計算 (`tests/golden.rs` の `specials_v0_5_0` module) を別途用意し、その再計算が 0.5.0 の保存済み hash に一致することを検査するよう `every_previous_identifier_is_backed_by_a_reproduced_pin_table` を拡張した (契約は `src/semantics.rs` に記載、以後の release が関数を追加するたびに同じ凍結を 1 つ足す形)

### Changed

- CI: 上限の無かった 18 job に `timeout-minutes` を付けた (止まった step は共有 runner を GitHub の上限の 6 時間まで占有しうる) 値は直近の成功した run 12 本の所要時間の最大の 2 倍・中央値の 4 倍の大きい方を 5 分単位に切り上げ、cargo を使う job は最低 15 分 (cache が外れた build のため)、他は最低 10 分 既に上限のある job は変えていない `scripts/workflow_timeouts.py` (試験 `scripts/test_workflow_timeouts.py`、ALICE-LOL と byte 一致) が全 job の上限を検査し、job を 1 つも読めなければ失敗する CI (actionlint job) と preflight で走る
- CI: fuzz と security-audit の paths の判定を `changes` job (`scripts/changed_paths.py`) に移した on.push の paths は新しい branch で既存の commit しか持たない時に比較の対象が空になり、`ci/**` の push で走らないことがあった 各 workflow に `Gate` job を置き、走るべき時に重い job が skip / cancel / 失敗なら red にする pattern は `.github/paths/<workflow>.txt` (pull_request の paths と同じ、`changed_paths.py sync` で突合)
- CI: `changed_paths.py sync` が、各 workflow の `Gate` job の needs に `changes` と他の全 job が入っているかを検査する (後から足した job が Gate の外で失敗・skip しても気付かない状態を防ぐ、Gate が 0 個・2 個以上・検査する job が無い場合も fail) `.github/paths/*.txt` の見出しを「結果を変えうる file を全て載せる」に改めた
- CI: `scripts/workflow_concurrency.py` と `scripts/test_workflow_concurrency.py` の冒頭に、ALICE-LOL / ALICE-SDF / ALICE-DetMath で同じ内容 (byte 一致) に保つ旨を書いた 検査の動作は変わらない
- CI: 公開する文面の検査 (`Public text` workflow、`scripts/public_text.sh`) を追加 ALICE-Law の `scripts/public_text_check.py` を `.github/public-text-pin` の revision で取得し、SHA-256 が一致した時だけ使って、HEAD の全 tracked file (path と本文) と送った commit (message・追加行・追加 path) を読む 何も比較できなければ失敗する preflight でも走る `.public-text.toml` は文書の linter とその試験が意図して持つ語を、種類ごとの行数で許可する (行数が変われば失敗)
- CI: 決定論ゲート (G10) を追加 `clippy.toml` の `disallowed-methods` (`Instant::now` / `SystemTime::now` / `RandomState::new`) に加えて `scripts/entropy_guard.py` が `src/**/*.rs` の production code (test module 外) を同じ語彙 (`getrandom` / `OsRng` / `thread_rng` / `rand::random` / `from_entropy` / `UNIX_EPOCH` / `Uuid::new_v4` を含む) で走査する 何も比較できなければ失敗する CI と preflight でも走る 現状は該当なし (0 problems)

### Fixed

- CI (`clippy.toml`、G10): `std::time::Instant::elapsed` / `std::time::SystemTime::elapsed` を disallowed-methods に追加 どちらも `::now()` と同じく wall clock を読むが、どちらの層も検査していなかった (`.elapsed(` の字面検査は `elapsed` という名の値全般を拾い過ぎるため、型解決する clippy 側だけに持たせた) `duration_since` はすでに保持した値どうしの引き算で clock を読まないため対象外 非 test code の `.elapsed()` 呼び出しは 0 件 canary: clippy.toml にこの 2 entry があることを確認する test
- CI (`scripts/entropy_guard.py`、G10): 2 つの穴を修正 (1) `RandomState::new` だけを検査しており `RandomState::default()` (同じ OS 乱数シードのハッシャーに届く) を素通りさせていた `RandomState` の裸の語を検査する形に変更 (clippy 側の `disallowed-methods` は `Default::default` をトレイトメソッドとして実装型だけでは指せないため、この script が唯一の検査層だったので `disallowed-types` で型そのものを ban する層も追加、`HashMap::new` 内部の無名使用は非該当のまま確認済) (2) `#[cfg(test)]` module 判定のブレース深さ計算が文字列しか除去しておらず、`'{'` のような char literal がブレース深さを狂わせて test module 判定が早期終了し、直後の production code を見逃す経路があった 文字列・raw string・char literal・ブロックコメントを 1 pass で正しく除去する sanitizer に置換 (3) `<std::time::Instant>::now()` のような qualified-self 呼び出しが `Instant::now` のパターンに `>` を挟むため素通りしていた (`as Trait` を挟む形も含む) 型名と `::method` の間に `>` / `as Trait` を許容するよう正規表現を拡張 canary test 6 本追加 (元の script に対して赤を確認) 比較件数は変わらず 8 file / 10 pattern / 0 problems

## [0.5.0] - 2026-10-11

**破壊的変更:** `SEMANTICS_ID` が 0.4.0 の
`d2209b30f6f1f45baa1b638bcdfee34ac64773b2e63b9c083b2e77afc691398e` から
`135c407d4249c1c200e4d1be79a12e848ce5c355fc3a918da965849e697ef000` に変わる 理由は 2 つ (1) 下に挙げる関数の出力 bit が変わる (scalar と `simd` の両方) (2) 識別子が覆う関数が 37 から 48 に増えた (`metric` module の 11 本、下の Fixed) `PREVIOUS_SEMANTICS_IDS` は空で、0.4.0 の識別子は `check_semantics` で `Mismatch` になる (0.4.0 で記録した残差・law の識別子・snapshot を、この版の算術で黙って再利用しない) 識別子を自分の識別子に混ぜている消費者は再記録が要る 開発中の main に一時記録した `a6fe7dc833d2a35012fc11eaf8e253eca6bfdb76db2931f056132f44bf79d6af` は公開していない

- `sin` / `cos` / `sin_cos`: 零点 `k·π/2` の近くの引数還元 (下の Fixed)
- `sin` / `sin_cos` / `tan`: `-0` に `-0` を返す (従来は `+0`)
- NaN の出力はすべて正準 NaN (`f32::NAN` = `0x7FC0_0000`、`f64::NAN` = `0x7FF8_0000_0000_0000`) NaN の引数を payload ごと返していた `round` / `round64` / `cbrt` / `metric::clamp` / `metric::smoothstep` / `metric::norm_l1` / `metric::norm_linf` / `MetricWeights::axis_extent` / `MetricWeights::euclidean_radius` (と `simd` の `round` / `clamp` / `smoothstep`) が変わる
- 多引数の関数は、どの位置の引数が NaN でも正準 NaN を返す (IEEE 754 の特例 `pow(+1, NaN) = 1`、`pow(NaN, ±0) = 1`、`hypot(±inf, NaN) = inf` を除く) 従来は `metric::norm_linf` が先頭 2 つの位置の NaN を落とし (`norm_linf([NaN, 1, 1]) = 1`)、`metric::clamp` が NaN の境界を、`metric::smoothstep` が NaN の端を無視していた (`simd` の `clamp` / `smoothstep` も同じ)
- `MetricWeights::lipschitz`: 重みが小さい (`w1 + winf < 2^-60`) か大きい (`> 2^60`) 時も閉形式どおり `MetricWeights::new` は Lipschitz 定数が正規数でない重みを `MetricError::Degenerate` で拒否する (従来は `(0, 0, 2^-149)` 等を受け付け、`normalised` が `0/0` を返した)
- `powf` / `powf64`: `x = 1` は `y` によらず `1` (IEEE 754、`y` が NaN・無限大・`f64::MAX` でも)

golden の pin は新設の `specials` を加えて 52 本 0.4.0 の pin table と比べて動くのは `sin` / `cos` / `sin_cos` / `round` / `round64` / `cbrt` / `smoothstep` / `metric_lipschitz` の 8 本で、残る 32 本は同じ bit (`tests/golden.rs` が検査する) `specials` は 0.4.0 の table に無い新しい pin で、旧 pin を動かさない

### ライセンス

- `MIT OR Apache-2.0` から **`Apache-2.0` のみ**に変えた (0.5.0 から) `LICENSE-MIT` を削除し、`LICENSE-APACHE` に加えて `NOTICE` (著作権表示と Cephes / fdlibm / musl の出典) と `TRADEMARK_NOTICE` (ALICE の名称の扱い、ライセンスとは独立) を置いた 0.4.0 までの公開版は `MIT OR Apache-2.0` のまま 依存する側が `alice-det-math` を permissive として扱う点は変わらない (Apache-2.0 は MIT / Apache / AGPL の crate から引ける) `scripts/license_check.py` が `Cargo.toml` の宣言・同梱 file・`cargo package --list`・README の記載の一致を検査する (CI と preflight、検査 0 件で失敗)

### Added

- `PREVIOUS_SEMANTICS_IDS` / `SemanticsCheck` / `check_semantics`: 保存したデータの識別子を照合する 結果は 3 値 (`Verified` / `VerifiedPrevious(id)` / `Mismatch`) で、過去の識別子を黙って同じとみなさない 用途ごとに 2 つの述語: `is_reproducible()` (保存した残差・law の識別子・snapshot を読む側) と `is_current()` (識別子を key として比べる側と書き手、書き手は常に `SEMANTICS_ID` を押す) 過去の識別子は、その版の pin table を `tests/golden.rs` に置き、table がその識別子に畳まれることと全 pin がこの版で再現されることを試験が示した時だけ足す (識別子の数と table の数の一致も検査) この版は上の関数の bit を変えたので、0.4.0 の識別子は入れない (空) `tests/golden.rs` は 0.4.0 の pin table をそのまま持ち、この版と違う pin がちょうど上の関数のものであることを示す module は浮動小数点の値を計算せず、float が現れると試験が落ちる 変異 5 種 (どちらかの table の hash の変更、table の無い識別子の追加、module 内の float、改名の取りこぼし) が red
- `consts::PIO2_4` と `consts::SPLIT_MASK` (JIT / shader などで同じ法則を出力する生成器向け) 3 片の還元を自前で出力している生成器は、この版の bit と一致しなくなる
- golden の pin `specials`: 全公開 scalar 関数 48 本を IEEE の特殊値 13 個 (`±0`、`±` 最小の非正規数、`±` 最小の正規数、`±1`、`±` 最大の有限値、`±inf`、NaN、2 引数は全対、3 引数は全 3 組) で評価した出力の hash 従来の格子は `+0` を通るが `-0` を通らず、他の特殊値には偶然しか当たらなかった 符号付きゼロ・非正規数・非有限値・NaN の bit がこの pin で識別子に入る 評価の列挙は `tests/common/specials.rs` で、公開関数の一覧と一致することを検査する (関数を足すとここにも足す必要がある) aarch64 と x86_64 で同じ hash (`2a9c0afc…`) を確認した
- `tests/nan_policy.rs`: 上の正準 NaN の規則を、全公開関数の特殊値・payload 付き NaN の引数・`simd` の各 lane・ゼロ重みの metric の `0·inf` で検査する
- `tests/nan_in_nan_out.rs`: 多引数の全公開関数 (scalar / `f64` / `simd`) で NaN を各位置に置き、他の引数を特殊値で振って正準 NaN を検査する
- `tests/signed_zero.rs` / `tests/pow_ieee_one.rs` / `tests/metric_degenerate.rs`: 上の各変更の検査 (どれも修正前の code で red を確認済)

### Changed

- The coverage check reads the `pub fn` / `pub const fn` definitions out of
  every source file the crate compiles, rather than the re-export lists, and
  asserts the surface size (48) and the pin count (52: one per function plus
  `specials`) exactly, so a parser
  that stopped seeing the surface fails instead of comparing nothing. A new
  test asserts that every module the crate declares is one the parser reads,
  which is what let the `metric` module stay outside until now. Measured
  against six mutations, all red: a reordered sum in `norm_l1`, a reciprocal
  multiply in `axis_extent`, the other spelling of `lerp`, an unpinned new
  `pub fn`, an unparsed new module, and a deleted SIMD parity test.
- The SIMD kernels are stated as covered by parity rather than by pins, and a
  test enforces it: all 21 `pub fn` in `src/simd.rs` are exercised by
  `tests/simd_parity.rs`. Folding them into `SEMANTICS_ID` would make the
  identifier depend on the feature set, which would defeat its purpose.
- The golden pin `metric_norm_mix` is renamed `metric_norm`, so that the pin
  for a method is `<module>_<method>` throughout. Its hash is unchanged.
- The documented contract is corrected: the identifier changes when any
  function's bits change *or* when the set of functions it covers grows. The
  old wording ("and only then") did not admit the second case, which this
  release is.
- CI: branch への push で走る workflow (ci / security-audit) の concurrency を fuzz と同じ形にした main では commit ごとに group を分けて run を取り消さず、取り消すのは branch の古い run だけ (以前は main への後の push が main の run や待機中の run を取り消し、結果が cancelled のまま残りえた) `scripts/workflow_concurrency.py` (試験 `scripts/test_workflow_concurrency.py`) が全 workflow をこの形か確かめ、CI と preflight で走る
- CI: fuzz の time-boxed run を gate にした (`continue-on-error` を外した) crash も、1 件も入力を実行しなかった run も red になり、target ごとの実行回数・秒数・結果を job summary に出す (`scripts/fuzz_runs.py`、試験 `scripts/test_fuzz_runs.py` を fuzz job で走らせる) crash の入力は artifact に残し、直したら `fuzz/seeds/<target>/` に置いて replay の gate に加える branch では同時 2 target まで、job に上限時間 45 分を付けた
- CI: branch (`ci/**`) への push でも 3 workflow (ci / security-audit / fuzz) を走らせる main に入れる前に同じ検査を branch で通すため
- CI: wasm32-wasip1 を wasmtime で実行する lane で、`nan_policy` / `nan_in_nan_out` / `signed_zero` の試験も走らせる (正準 NaN と符号付きゼロの規則を wasm でも検査する)
- CI: fuzz の workflow の token の権限を `contents: read` に絞った `scripts/fuzz_runs.py` は AddressSanitizer / LeakSanitizer の報告 (`==N==ERROR: AddressSanitizer` / `SUMMARY: AddressSanitizer: … leaked`) も crash として読む (以前は libFuzzer の行だけを見て、`Done N runs` の行があれば ok としていた) `scripts/workflow_concurrency.py` は、全 job が 1 台の self-hosted runner で走る workflow に限り、理由の comment がある時だけ ref ごとの group を認める (この repo の workflow には該当が無い)

### Fixed

- `sin` / `cos` / `sin_cos` が零点 `k·π/2` の近くで誤差 2 ulp の保証を外れていた 文書化した定義域 `|x| ≤ 100` で最大 14 ulp (`cos(-4.712389)`、`sin(-75.398224)`)、`|x| ≤ 8192` では `sin` 478 ulp / `cos` 974 ulp (scalar と `simd` は同じ bit) 原因は引数還元 `x − k·π/2` の 3 片目 `k·PIO2_3` の丸め誤差と、π/2 を 3 片で打ち切った残り (零点の近くでは結果 `±sin(r)` の相対誤差がそのまま還元の相対誤差になる) 多項式は無関係 (正確な `r` を与えると 0.22 ulp)
  - `k·PIO2_3` を Dekker の two-product で正確に作り (fused multiply-add は使わない、分割は bit mask で overflow しない)、4 片目 `PIO2_4 = π/2 − (PIO2_1 + PIO2_2 + PIO2_3)` を引く scalar と `simd` は同じ演算を同じ順で行い bit 一致
  - 変わる出力は 9,000,000 入力 (`[-100, 100]` 4M / `[-1, 1]` 1M / `[-8192, 8192]` 4M の等間隔) のうち 672 (0.007%) この修正で動く golden の pin は `sin` / `cos` / `sin_cos` の 3 つだけ
  - `tests/accuracy_trig_zeros.rs`: `|k| ≤ 63` (`|x| ≤ 100`) と `|k| ≤ 5215` (`|x| ≤ 8192`) の全零点の前後 64 ulp を scalar / `sin_cos` / `simd` で 2 ulp 以内と検査 (修正前の code で red を確認済) fuzz の seed 3 件 (`fuzz/seeds/fuzz_accuracy/`) も修正前の code で 14 / 6 / 14 ulp を出す
  - 定義域の表記は `|x| ≤ 100` のまま `|x| ≤ 8192` までは実測で最大 2 ulp
- `sin` / `sin_cos` / `tan` が `-0` に `+0` を返していた Cephes の多項式 `r + p` で `p` の符号が `-(+0)(-0) = +0` になり、`-0 + +0 = +0` になっていた fdlibm / musl と同じく `±0` は引数をそのまま返す (0 以外の入力の bit は変わらない) fuzz_accuracy は奇関数の `±0` の符号を検査する (ulp の比較は `-0 == +0` を区別できない) seed `fuzz/seeds/fuzz_accuracy/sin_neg_zero`
- `MetricWeights::lipschitz` の根号 `(w1 + winf)^2 + 2 w1^2` が `w1 + winf < 2^-63` で非正規数化・`0` になり、`2^64` 超で overflow していた 閉形式と比べて 2 ulp を超えて外れる入力は格子 300,003 点で 92,673 点 範囲 `[2^-60, 2^60]` の外では重みを `2^±100` 倍して評価し戻す (2 の冪の拡縮は積と `sqrt` と交換し正確) 範囲内は従来の式のまま bit 一致 (格子・乱数 200 万・両端の前後 64 ulp で検査) 精度は範囲内と同じ 2 ulp
- `MetricWeights::normalised` / `powf64(1, ±f64::MAX)` が算術の NaN (符号が aarch64 と x86_64 で異なる) を返していた 上の 2 つの変更で、どちらも target によらない bit になる 新設の `specials` pin を両 target で計算して見つかった
- `SEMANTICS_ID` now covers the whole public numeric surface. It covered 37
  functions out of 48: the check behind it read only the
  `pub use <module>::{ … }` lists in `src/lib.rs`, so it saw the 34 names
  re-exported at the crate root, while the `metric` module reaches callers as
  `pub mod metric` with no re-export. Eleven entry points —
  `metric::{norm_l1, norm_l2, norm_linf, lerp, clamp}` and
  `MetricWeights::{new, weights, minimum, axis_extent, euclidean_radius,
  normalised}` — therefore had no pin, and their output bits could change
  without the identifier moving. Each one now has a pin in `tests/golden.rs`,
  and the `metric_weights` pin folds in `MetricWeights::{L1, L2, LINF}` and
  `Default` as well, so the three named metrics are covered too.
- crate の doc の精度表で、code span の中の `|x|` / `|y|` が表の区切りとして読まれ、nightly の rustdoc (docs.rs が使う) では定義域の列が捨てられていた 表の行の code span 内の `|` を `\|` に直した (stable の rustdoc は警告しないので CI の doc job では見えなかった)
- `SEMANTICS_ID` の doc の text block (docs.rs に出る値) が、公開していない途中の値 `a6fe7dc…` のままで定数 `135c407d…` と違っていた 値を直し、`tests/semantics_id_doc.rs` が doc block の値と定数の一致を検査する (修正前の source で red を確認済)

## [0.4.0] - 2026-10-07

**Breaking:** `atan64` and `atan2_64` return different bits than 0.3.x for
some inputs, because a mistranscribed coefficient was corrected (below).
Anything that pins their output — a golden hash, a recorded simulation, a
stored signed-distance field — has to be re-recorded against this version.
`SEMANTICS_ID` changes with them, which is what it is for: a consumer mixing
it into an identifier sees the arithmetic change rather than silently
inheriting it. No API changed, and no other function's bits changed (the
`f32` `atan` has its own coefficients and is unaffected).

### Changed
- `cargo semver-checks` runs twice in CI and in `scripts/preflight.sh`, and
  the gate is the number of comparisons rather than the exit code. The first
  run selects its lints by the bump already declared, so with Cargo.toml a
  major (or 0.x minor) ahead of crates.io it decides every lint is unnecessary
  and compares nothing — measured on this release: `0 checks: 0 pass,
  254 skip`, printed as `no semver update required` with exit 0. The second
  run asks for a patch release, which exercises the major and minor lints
  (223 of them here), and both files fail if the count is absent or zero.
  Exit 100 stays an acceptable outcome: it is how a genuinely breaking release
  reports its list.
- `SEMANTICS_ID` and `tests/golden.rs` document the order a re-pin has to
  follow: the per-function hashes first, the identifier second. The fold reads
  the table as written in the source, so recomputing the identifier before the
  table is updated reproduces the old value and reads as though it had failed
  to notice the change.

### Fixed
- `atan64`: `AT[2]`, the third coefficient of the fdlibm `s_atan.c`
  polynomial, was mistranscribed as `1.42857142759371231480e-01` where the
  source has `1.42857142725034663711e-01` — a relative error of 2.4e-10 in a
  term of the polynomial. Just below the `0.4375` branch threshold this left
  the result **1898 ulp** from correctly rounded, against a documented bound
  of 1 ulp: at `x = 0.4374999999999999` it returned `4.12410441597281852e-01`
  where the correctly rounded value is `4.12410441597387212e-01`. The error
  grows as the fourth power of the argument inside that branch, so it was
  invisible at small `|x|` and absent from the other four branches, where the
  coefficient's contribution is negligible. The other ten `AT` coefficients
  and all eight `ATANHI` / `ATANLO` entries match the source exactly, checked
  value by value. With the correction every branch is within 1 ulp.
- The `atan64` accuracy test could not have caught it. It swept
  `-1e6 + 2e6·(i/200000)`, a step of 10, so all 200001 points had
  `|x| >= 2.4375`: one of the five branches of the reduction was measured and
  four were not, while the assertion read `<= 1 ulp` and passed. It now runs
  over the committed reference and **counts how many inputs reach each
  branch, failing if any branch is unmeasured**, so narrowing the inputs
  cannot quietly recreate the blind spot.

### Added
- `log2` / `log10` (`f32`) and `log2_64` / `log10_64` (`f64`): deterministic
  base-2 and base-10 logarithms. The exponent split of fdlibm `e_log10.c`
  gives `x = m·2^y` with `m` kept below 1 when `y` is negative, so there is no
  cancellation around `x = 1`; the fraction comes from `ln64` and is converted
  with `log10(2)` split high / low (base 10) or `1/ln 2` split into a 24-bit
  head and a tail (base 2). A power of two returns its exponent exactly, down
  to the last subnormal. The `f32` entry points are the `f64` kernels rounded
  once, as `asin` / `acos` / `powf` already are. Measured against the platform
  libm: `log2_64` ≤ 2 ulp, `log10_64` ≤ 1 ulp; `log2` / `log10` are within
  0 ulp of the correctly rounded `f32` over a 200 000-point log-spaced sweep.
  Domain edges follow `ln`: `-inf` at either zero, the canonical NaN below it
  and for a NaN input, `inf` at `inf`.
- `tan64`: `f64` tangent over every finite argument, a port of musl `tan.c`
  with the fdlibm `k_tan.c` kernel, reusing the Cody–Waite and Payne–Hanek
  reduction already used by `sin64` / `cos64`. Only IEEE 754 basic operations
  in the source's order, no `mul_add`. `tan(±0) = ±0`, subnormals return `x`,
  `±inf` and NaN return the canonical NaN. Within 1 ulp of correctly rounded
  at 76 reference points (independent 2400-bit evaluation, 21 of them above
  `1e9` so the Payne–Hanek path is covered); the platform libm is itself up to
  3 ulp off at several of those points.
- `tests/accuracy.rs`: the logarithms against the correctly rounded reference
  and against every power of two, both logarithms' domain edges and the
  tangent's behaviour at the nine `f64` nearest to the first poles (large and
  finite, sign flipping across the pole), `tan64` against the 76-point
  reference table and against `sin64 / cos64`, and the new functions in the
  canonical-NaN check.
- `tests/golden.rs`: `log2`, `log10`, `log2_64`, `log10_64`, `tan64`, and a
  dense grid over `[−10, 10]` for the tangent, which covers both sides of the
  kernel's `0.6744` branch in both quadrant parities.
- `tests/data/tan64_reference.txt`: correctly rounded `tan` at the 6234 inputs
  of the sine / cosine reference (1964 of them in the Payne–Hanek range),
  from the same independent 2400-bit evaluation, with
  `scripts/gen_tan64_reference.py` to regenerate it. `tan64` is within 1 ulp
  of it, measured max 1.
- `SEMANTICS_ID`: a `[u8; 32]` that identifies this crate's numeric behaviour.
  It is the SHA-256 of the per-function bit pins in `tests/golden.rs`, folded
  in ascending order of function name, each as the name's length in four
  big-endian bytes, then the name, then its 32-byte pin — so it changes
  exactly when some function would return different bits for the same input,
  and nothing outside this crate (no platform `libm`, no environment) enters
  it. A caller deriving an identifier from a formula and its parameters can
  mix it in so the identifier also covers how the arithmetic was evaluated.
  Available in `no_std`. `tests/golden.rs` recomputes it from the pins, reads
  the public numeric functions out of `src/lib.rs` and fails if any of them
  has no pin, checks that perturbing any single pin moves the value, that the
  fold does not depend on the written order, that the name length is part of
  the input (with the pair of tables that would otherwise collide), and that
  an empty, duplicated, non-ASCII or malformed table is rejected rather than
  folded.

### Changed
- `powf64` documents that outside its domain (`x ∈ [1e-3, 1e3]`, `|y| ≤ 8`)
  the result can be wrong rather than merely less accurate, with the mechanism
  and a measured case: the residual step `l_lo = x·exp64(−l_hi) − 1` collapses
  to `x − 1` when `x` is within one ulp of 1, because `exp64(−l_hi)` rounds to
  exactly 1, so `y·l_lo` adds a second copy of `y·ln x` and the exponent is
  doubled. At `x = 1 − 1 ulp`, `y = 1e15` it returns `7.9556e-1` against a
  correctly rounded `8.9492e-1`. Inside the domain the duplicated term is
  below half an ulp and the bound holds, so this is a documentation change:
  no behaviour changed.
- No `f64` accuracy bound is asserted against a platform libm any more.
  `exp64`, `ln64`, `log2_64`, `log10_64` and `powf64` join `tan64` in being
  measured against committed tables of correctly rounded values
  (`tests/data/exp64_reference.txt`, `log64_reference.txt`,
  `powf64_reference.txt`, from the new `scripts/gen_exp64_reference.py`,
  `gen_log64_reference.py` and `gen_powf64_reference.py`). Measured against
  the true value the errors are smaller than the libm comparison suggested:
  `exp64` 1 ulp, `ln64` 1, `log2_64` 1 (the libm comparison said 2, one of
  which was the libm's own), `log10_64` 1, `powf64` 13. The bounds are
  unchanged; the distance from the platform libm is printed, not asserted.
  `atan64` is the one `f64` function still measured against the libm.
- The `log2`/`log10` identity check takes its inputs from the committed table
  instead of a `powf`-generated sweep, so the points it measures at no longer
  depend on the platform either.
- `tan64`'s accuracy test no longer asserts against the platform libm. The
  libm disagrees with the correctly rounded value by ~1.0e5 ulp at
  `x = 0x6404c96c11134d36` on one platform and by 2 ulp on another, so a
  bound on that difference passed or failed according to which machine ran
  it. The assertions are now against the committed reference above; the
  difference from the platform libm is printed, not asserted.

## [0.3.2] - 2026-10-07

Additive: no existing function changes its bits (every previously recorded
golden hash is unchanged).

### Added
- `sin64` / `cos64` / `sin_cos64`: `f64` sine and cosine over every finite
  argument, a line-by-line port of musl `sin.c` / `cos.c` with the fdlibm
  kernels `__sin` / `__cos`, the Cody–Waite reduction of `__rem_pio2` up to
  `2^20·π/2` and the Payne–Hanek reduction of `__rem_pio2_large` (2/π to
  1584 bits) above it. Only IEEE 754 basic operations in the source's order,
  no `mul_add`; `±inf` and NaN return the canonical NaN, `±0` and subnormals
  return `x` (sine) and `1` (cosine). `sin_cos64` reduces once and is
  bit-identical to the two separate calls.
- `tests/data/sin_cos64_reference.txt`: correctly rounded `sin` / `cos` at
  6234 inputs (small, medium, every reduction-branch threshold, near multiples
  of π/2, the input closest to a multiple of π/2 in every third binade, and
  log-uniform values up to `f64::MAX`), generated by
  `scripts/gen_sin_cos64_reference.py` with `mpmath` at 2400 bits — not by a
  libm. `sin64` / `cos64` are within 1 ulp of it (measured max 1 ulp).
  `sin64(−x) = −sin64(x)` and `cos64(−x) = cos64(x)` are checked bitwise.
- `tests/golden.rs`: `sin64`, `cos64`, `sin_cos64`, and a dense grid over
  `[−10, 10]` for the first reduction cases.
- `README_JP.md`: the Japanese README, with the same sections and identical
  code blocks.

### Changed
- README: installation with `cargo add` (no version pinned in the text), the
  first example is the crate doctest, `sin64` / `cos64` / `sin_cos64` in the
  feature list, a note on what the crate is not for, and sections for
  `no_std`, MSRV and building. Related projects: ALICE-LOL added; ALICE-Zip
  removed from the list of users, since it does not depend on this crate.
- CI: `scripts/docs_lint.py` (with its tests in `scripts/test_docs_lint.py`)
  runs on Linux, macOS and Windows and in `scripts/preflight.sh`. It checks
  the public documents and every tracked file for development-process
  vocabulary and private names (hashed, not listed), the CHANGELOG heading
  structure, and that the README's first example equals the crate doctest;
  a check that compares nothing fails. Comments that it flagged were reworded.

## [0.3.1] - 2026-09-27

### Added
- `MetricWeights::axis_extent` — the half-width along each axis of the ball
  `{x : g(x) ≤ r}`, exactly `r / (w₁ + w₂ + w∞)`. It is deliberately *not*
  `euclidean_radius`: a cube-metric ball of radius `r` is the cube
  `[−r, r]³` (half-width `r`) even though it reaches `√3·r` along its
  diagonal. The first is the tight box of a ball, the second is what a
  *clearance* measured in the metric guarantees in Euclidean space, and
  using one where the other belongs is either a missed pair (too small) or a
  box three times too big. Checked against a brute-force sweep.

## [0.3.0] - 2026-09-27

Additive: no existing function changes its bits (the goldens for every
previously recorded function are unchanged).

### Added
- `metric` module: the kernels a distance field needs when the metric itself
  becomes a value — `lerp` / `clamp` / `smoothstep` (one canonical operation
  order for every port to copy), `norm_l1` / `norm_l2` / `norm_linf`, and
  `MetricWeights`, a norm built as a non-negative combination of the three
  bases. `MetricWeights::new` rejects a negative weight (the unit ball stops
  being convex, so it is not a metric) and the two extremes over the
  Euclidean unit sphere are exact closed forms, not estimates:
  `lipschitz() = √((w₁+w∞)² + 2w₁²) + w₂` and
  `minimum() = min_k (k·w₁ + w∞)/√k + w₂` — the second gives
  `euclidean_radius()`, the factor an axis-aligned bound must grow by
  (`√3` for the cube metric). Checked against a brute-force sweep in
  `tests/analytic_metric.rs` (17 tests).
- `simd`: `lerp`, `clamp`, `smoothstep`, `metric_norm` and `MetricWeightsX8`,
  lane-for-lane bit-identical to the scalar versions over the special values
  and sprays (`tests/simd_parity.rs`). `‖·‖∞` is a mask + blend rather than
  `f32x8::max`, whose NaN behaviour differs between the SSE and NEON backends.
- `tests/golden.rs`: `smoothstep`, `metric_norm_mix` and `metric_lipschitz`
  hashes, so the new kernels are pinned across every CI target too.

### Fixed
- `metric`: a NaN raised by arithmetic (`inf/inf` in `smoothstep`, `0·inf` in
  `lerp` and `MetricWeights::norm`) kept the hardware's default sign — `+NaN`
  on aarch64 / wasm32, `−NaN` on x86_64 — which splits the golden hash
  between targets. Caught by the x86_64 leg of `scripts/preflight.sh` before
  the first commit: 293 of 8000 special-value triples differed. Generated
  NaNs are now canonicalised, as `sqrt` already did; an *input* NaN still
  passes its payload through, which every target does identically.

### Changed
- README / lib.rs の全称 claim を実態に限定し、各 claim 行に `<!-- claim-test: fn -->` で検証 test を紐付け (strict-eval 検査 1、2026-09-17)

## [0.2.0] - 2026-09-17

Results change in the last ulp for some inputs (the law changed, see below);
every consumer re-pins its goldens: alice-physics 1.4.0, alice-sdf 3.1.0.

### Changed

- Range reduction (`sin`, `cos`, `sin_cos`, `exp`): the nearest integer is
  `trunc(t + (t < 0 ? -0.5 : 0.5))` (three basic operations) instead of the
  exact `round` (musl `roundf`, ~20 operations). It differs from `round` only
  within an ulp of an exact tie, where either neighbour is a valid reduction;
  accuracy bounds are unchanged (`tests/accuracy.rs`).
- `atan` / `atan2`: fdlibm's single-precision `s_atanf.c` / `e_atan2f.c`
  (≤ 1 ulp) instead of the double-precision kernel rounded once — ~3× faster
  per lane; the `f64` kernels `atan64` / `atan2_64` are unchanged.
- `simd`: the kernels are written with float arithmetic, compares + blends
  and lane shifts only, and every constant is a `const` vector. With wide 0.7
  on aarch64, `f32x8::splat` compiles to a `memset_pattern16` *call* per
  constant and the integer / bitwise lane ops have no NEON path; the previous
  version paid 27 calls per `sin_cos` (~90 ns / `f32x8`, now ~25 ns — on par
  with `wide`'s own `sin_cos`). Bit-identical to the scalar functions as
  before (`tests/simd_parity.rs`).
- `#[inline]` on every public function (cross-crate inlining without LTO).

## [0.1.1] - 2026-09-16

### Added

- `consts` module: the `f32` kernel constants (`SIN_P`, `COS_P`, `PIO2_*`,
  `EXP_P`, `LG*`, …) for code generators that emit the same law elsewhere
  (alice-sdf's Cranelift JIT) and are checked against these functions bit
  for bit.

## [0.1.0] - 2026-09-16

Extracted from `alice-physics` 1.2.0 `det_math` (bit-for-bit: the pins in
`tests/accuracy.rs::bit_exact_pins` are the 1.2.0 values).

### Added

- `f32`: `sin`, `cos`, `sin_cos`, `exp`, `ln`, `powf`, `powi`, `cbrt`, `hypot`,
  `atan`, `atan2`, `asin`, `acos`, `tan`, `tanh`
- `f64`: `atan64`, `atan2_64`, `asin64`, `acos64`, `exp64`, `ln64`, `powf64`
- `ops`: `round`, `round64` (musl formula, bit-identical to `f32::round`) and
  `sqrt`, `sqrt64` (hardware with `std`, correctly rounded software root
  without — same bits), so the crate is `no_std` on bare-metal targets
- `simd` feature: `wide::f32x8` `sin`, `cos`, `sin_cos`, `exp`, `ln`, `round`,
  `sqrt`, lane-for-lane bit-identical to the scalar functions, plus per-lane
  wrappers for the `f64`-kernel functions
- `tests/golden.rs`: SHA-256 pins of every function over a libm-free input
  grid, reproduced by CI on 5 native platforms, wasm32, the SSE2-only SIMD
  fallback, AVX2 + FMA, and `no_std`
- `tests/simd_parity.rs`, `tests/accuracy.rs` (≤ 1–2 ulp oracle against the
  correctly rounded reference, NaN canonicalisation), 3 fuzz targets

### Changed (vs `alice-physics` 1.2.0 `det_math`)

- `asin64` / `acos64` / `powi`: a NaN input returns the canonical NaN instead of
  propagating through arithmetic (whose payload / sign rules differ between
  aarch64, x86 and wasm — found by the wasm32 golden lane). Non-NaN inputs are
  unchanged.
- `sin` / `cos` / `sin_cos` / `tan`: for `|x| > 2^24` (beyond the reduction)
  a NaN produced by the arithmetic is replaced by the canonical NaN — the
  platform default NaN's sign differs between x86 (negative) and AArch64
  (positive). Finite results are unchanged.
- `cbrt`: inputs above 2^96 are scaled down by 2^24 before the Newton steps
  (`y³` overflowed near `f32::MAX` and produced `inf / inf`); results that
  were finite before are bit-identical, `cbrt(f32::MAX)` is now correct.
- `asin64` / `acos64` are public (they were private kernels).

[0.5.1]: https://github.com/ext-sakamoro/ALICE-DetMath/compare/v0.5.0...v0.5.1
[0.5.0]: https://github.com/ext-sakamoro/ALICE-DetMath/compare/v0.4.0...v0.5.0
[0.4.0]: https://github.com/ext-sakamoro/ALICE-DetMath/compare/v0.3.2...v0.4.0
[0.3.2]: https://github.com/ext-sakamoro/ALICE-DetMath/compare/v0.3.1...v0.3.2
[0.3.1]: https://github.com/ext-sakamoro/ALICE-DetMath/compare/v0.3.0...v0.3.1
[0.3.0]: https://github.com/ext-sakamoro/ALICE-DetMath/compare/v0.2.0...v0.3.0
[0.2.0]: https://github.com/ext-sakamoro/ALICE-DetMath/compare/v0.1.1...v0.2.0
[0.1.1]: https://github.com/ext-sakamoro/ALICE-DetMath/compare/v0.1.0...v0.1.1
[0.1.0]: https://github.com/ext-sakamoro/ALICE-DetMath/releases/tag/v0.1.0
