# パスメッセージをコピー

## 概要
Windows標準の"パスをコピー"ボタンが微妙なので、フォーマットできるようにしました。
> 標準のボタン  
> ![alt text](image/{FE2BD438-FA33-4FC7-8697-2288813F6009}.png)  
> "(親フォルダ)\win-path-copy\target\doc\win_path_copy\index.html"

→ダブルクォーテーションマーク(``"``)は邪魔だし、できればファイル名で改行したい

> 理想的な形
> (親フォルダ)\win-path-copy\target\doc\win_path_copy
> └ index.html

手で整形すれば出来るけど、面倒なのでコピーした時点でこの理想形にするプログラムです。

## つかいかた

1.  ダウンロードする
    -   Releasesからダウンロード可能です。ダウンロードしたzipを展開してください。
2.  ショートカットを作成する
    -   ダウンロードしたファイルのうち、exeファイルをショートカットにします。
3.  作成したショートカットを配置する。
    -   Win+Rを押して``shell:sendto``を入力
    -   開いたフォルダに置けばOK!

※特にconfigの設定変更の予定などがなければ直接exeを配置してもOKです。

## 設定ファイル

### config
-   ``config.json``:設定ファイル
    ```json
    {
        "separator_string": "\\",         // 区切り文字
        "is_available_notification": true // windowsに通知するかどうか
    }
    ```
    ※不正な値がある場合は無視し、デフォルトの設定に強制されます。
### message.txt
-   ``message.txt``:メッセージフォーマットファイル
    ```txt
    [DIR_NAME]
    [FILE_NAME]
    ```
    ※不正な値がある場合は無視し、デフォルトの設定に強制されます。
    クリップボードにコピーする前に置き換えが発生します。
    -   ``[DIR_NAME]``:フォルダ名
    -   ``[FILE_NAME]``:ファイル名


