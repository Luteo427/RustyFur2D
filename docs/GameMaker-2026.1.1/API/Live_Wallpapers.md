# Live Wallpapers

[Алфавитный указатель](../Функции.md)

## wallpaper_set_config

`wallpaper_set_config(default)` → `Undefined`

**Статус** — флаг `rollback`, Pure=`false`.

Настроить конфигурацию для бумажек

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `default` | `Any` | Обязательный | Конфиг |

Подсказка имён компилятора — `wallpaper_set_config(config)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

Set config for live wallpaper

`default` — Config

</details>

**Особенности применения**

- Диапазон должен иметь следующий формат:
- Каждая запись в этом массиве является либо секцией, либо опцией.
- Раздел struct требует следующего формата:

[Карточка темы](../Темы/Live_Wallpapers.md#p-ee8ad8bca956) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Live_Wallpapers/wallpaper_set_config.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Live_Wallpapers/wallpaper_set_config.htm)

## wallpaper_set_subscriptions

`wallpaper_set_subscriptions(default)` → `Undefined`

**Статус** — флаг `live_wallpaper_subscription`, Pure=`false`.

Подписка на обои в прямом эфире

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `default` | `Any` | Обязательный | Подписные издания |

Подсказка имён компилятора — `wallpaper_set_subscriptions(subscriptions)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

Set subscriptions for live wallpaper

`default` — Subscriptions

</details>

**Особенности применения**

- IMPORTANT Смотрите это руководство для создания базового Live Wobs и (факультативно) для создания приложения Companion на Windows.
- Водители графических данных должны быть в курсе на целевом компьютере, с тем чтобы показатели ГПС могли работать правильно.
- ПРИМЕЧАНИЕ Каждый звонок к этой функции отменяет любую ранее активную подписку, так что только те, которые включены в последний звонок, остаются в активе.

[Карточка темы](../Темы/Live_Wallpapers.md#p-eb511eaa3430) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Live_Wallpapers/wallpaper_set_subscriptions.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Live_Wallpapers/wallpaper_set_subscriptions.htm)
