# In App Purchases

[Алфавитный указатель](../Функции.md)

## mac_refresh_receipt_validation

`mac_refresh_receipt_validation()` → `Undefined`

**Статус** — Pure=`false`.

Это попробует подтвердить получение Mac AppStore и создаст асинковое событие системы типа receipt_validation.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This will attempt to re-validate the Mac AppStore receipt and will generate an async system event of type receipt_validation.

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ Асинковое событие автоматически включается в течение одного времени при запуске игры.
- Это вызывает Async системное событие типа "receipt_validation".

[Карточка темы](../Темы/In_App_Purchases.md#p-aa845ac9b4aa) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/In_App_Purchases/mac_refresh_receipt_validation.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/In_App_Purchases/mac_refresh_receipt_validation.htm)
