# AHC061

## 考察

- 方針
  - 他プレイヤーのパラメータをベイズ推定して、ビームサーチ or モンテカルロ
- ローカルで実行できるようにJudgeを実装したけど、乱数のところ違う。。。toolsの実装を見ればいいが。。。
  - とりあえずtesterで実行できるようにした

## history

- v0: ずっと初期位置でとりあえず提出(スコア: 679,617, 予測: )
- v1: 自分の行動の価値の獲得or攻撃を評価関数として貪欲に選択(スコア: 8,112,190, 予測: 8,514,252)

## command

- tester実行

```
cargo build --release
cat .\in\0000.txt | .\tester .\target\release\ahc061.exe > .\out\0000.txt
```

- 1テストケース実行

```
cargo build
cat .\in\0000.txt | .\target\debug\ahc061.exe > .\out\0000.txt
```

- 一括実行

```
cargo build
python .\simulator.py
```
