# AHC061

## 考察

- 方針
  - 他プレイヤーのパラメータをベイズ推定して、ビームサーチ or モンテカルロ

## history

- v0: ずっと初期位置でとりあえず提出(スコア: 679,617, 予測: )
- v1: 貪欲に選択

## command

- tester実行

```
cargo build
cat .\in\0000.txt | .\tester .\target\debug\ahc061.exe > .\out\0000.txt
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
