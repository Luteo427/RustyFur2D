# Visual / Miscellaneous

[Все разделы](../Темы.md)

<a id="p-bb77bf4a025c"></a>

## Miscellaneous Actions

В этой библиотеке содержатся те действия, которые не относятся ни к одной другой категории библиотек.

[Руководство](https://manual.gamemaker.io/lts/en/Drag_And_Drop/Drag_And_Drop_Reference/Miscellaneous/Miscellaneous_Actions.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/Drag_And_Drop/Drag_And_Drop_Reference/Miscellaneous/Miscellaneous_Actions.htm)

<a id="p-c8163a0f88fa"></a>

## Set Window State

С помощью этого действия вы можете установить состояние окна игры либо на полное экранирование, либо на окно. Здесь есть три варианта:

Разделы страницы — Action Syntax.

| Поле или значение | Тип из таблицы | Назначение |
| --- | --- | --- |
| State | — | Описание окна, которое должно быть установлено (опции см. выше) |

Обратите внимание, что то, как игра выглядит в режиме полного экрана будет зависеть от параметров Game Operations - Graphics для вас целевые платформы, поскольку если в игре нет механизма корректировки соотношений различных аспектов и резолюций, вы можете получить растяжение (если опция игры установлена в полноразмер), или вы можете получить черные решетки (если опция игры установлена для сохранения соответствующего соотношения).

Пример состояния окна Пример вышеупомянутого кода блока действий переключит состояние окна между полным экраном и окном каждый раз, когда нажимают ключ F4.

[Руководство](https://manual.gamemaker.io/lts/en/Drag_And_Drop/Drag_And_Drop_Reference/Miscellaneous/Set_Window_State.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/Drag_And_Drop/Drag_And_Drop_Reference/Miscellaneous/Set_Window_State.htm)

<a id="p-4096f3844231"></a>

## Show Debug Message

С помощью этого действия вы можете отладить сообщение на выход компилятора. Это сообщение может быть либо струной, либо плавающим номером, но если вы хотите использовать оба, то это число должно быть преобразовано в строку (см. действие No To String).

Разделы страницы — Action Syntax.

| Поле или значение | Тип из таблицы | Назначение |
| --- | --- | --- |
| Message | — | Сообщение, которое должно быть показано в окне Выход |

Показать сообщение Отладки Пример Вышеупомянутый код блока действий будет проверять переменную, и если он возвратит true, то в окне Выхода будет показана пара отладочных сообщений.

[Руководство](https://manual.gamemaker.io/lts/en/Drag_And_Drop/Drag_And_Drop_Reference/Miscellaneous/Show_Debug_Message.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/Drag_And_Drop/Drag_And_Drop_Reference/Miscellaneous/Show_Debug_Message.htm)
