# tntos2
適当に付けた名前です

MikanOSを参考にしながらRustでOS作ります

## progress
ブートローダーは大体完成(MikanOSのブートローダーと同等の感じ)
カーネルは開発中です。現時点ではMikanOS本で言う6~8章を適当にやってます
xHCIとポーリング式USBマウスとキーボードはAIにやらせました

## 環境構築とか
まずnightlyのRust入れてください(unstable feature使ってます)  
私はとりあえず1.102.0-nightly (5df8c02af 2026-11-16)使ってます  
入れないといけないターゲットは以下です(`rustup target add ...`で追加)
- x86_64-unknown-uefi
- x86_64-unknown-none

次に[Bun](https://bun.com)入れてください  
`bun scripts/bdfload.ts`でフォントバイナリを作ります

そしてqemu入れてください  
詳しく書くのはめんどいので省略ですが[uefi-rsチュートリアルのとこ](https://rust-osdev.github.io/uefi-rs/tutorial/vm.html)とか参考になると思います

vscodeの設定ファイルは無いです、zedの設定ファイルだけ入ってます

## 著作権表記とか
- 参考書籍: ゼロからのOS自作入門
- 参考・利用コード: [uchan-nos/mikanos](https://github.com/uchan-nos/MikanOS) - Apache-2.0ライセンス、NOTICEは[/NOTICE](/NOTICE)にあります
- フォント: [東雲フォント](http://openlab.ring.gr.jp/efont/shinonome/) - Public Domain
### 利用ライブラリ
Cargo.lock見てください
