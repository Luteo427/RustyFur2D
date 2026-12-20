# Visual / Game

[Все разделы](../Темы.md)

<a id="p-eedace901f4e"></a>

## Exit Game

С этим действием вы можете закончить игру, срабатывая на другом этапе игры. Обратите внимание, что это происходит не в момент вызова действия, а скорее в конце текущего события или сценария, так что любые действия, которые вы имеете после этого действия будут продолжаться до конца события/списка.

Разделы страницы — Action Syntax.

Просьба отметить, что в этой связи существуют следующие ограничения:

Пример игры Выход Вышеупомянутый блок-код будет проверять глобальную переменную, и если она возвратит true, игра будет выведена из игры.

[Руководство](https://manual.gamemaker.io/lts/en/Drag_And_Drop/Drag_And_Drop_Reference/Game/Exit_Game.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/Drag_And_Drop/Drag_And_Drop_Reference/Game/Exit_Game.htm)

<a id="p-b7b71a5efa06"></a>

## Game Actions

Библиотека игровых действий связана с тем, что влияет на основной цикл игр и имеет следующие действия:

[Руководство](https://manual.gamemaker.io/lts/en/Drag_And_Drop/Drag_And_Drop_Reference/Game/Game_Actions.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/Drag_And_Drop/Drag_And_Drop_Reference/Game/Game_Actions.htm)

<a id="p-a7f3b68411e1"></a>

## Load Game

Это действие загрузит игру, которая ранее была сохранена с помощью игры Sea Game.

Разделы страницы — Action Syntax.

| Поле или значение | Тип из таблицы | Назначение |
| --- | --- | --- |
| Timeline | — | Время, которое можно отправить объектному случаю |

Вы даете имя файла для загрузки (как строки, включая расширение), и игра будет загружаться и продолжать работать из сохраненной точки.

Пример игры Вышеупомянутый код блока действий будет проверять глобальную переменную и если она меньше или равна 0, то она загрузит ранее сохраненную игру.

Более всеобъемлющий подход к загрузке и сохранению данных игры см. в File Actions and Buffer Actions.

[Руководство](https://manual.gamemaker.io/lts/en/Drag_And_Drop/Drag_And_Drop_Reference/Game/Load_Game.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/Drag_And_Drop/Drag_And_Drop_Reference/Game/Load_Game.htm)

<a id="p-73ef879846c6"></a>

## Restart Game

С таким действием вы можете возобновить игру. Это похоже на первый запуск игры, и поэтому будет запущено событие Other - Game Start, а также событие Other - Game End.

Разделы страницы — Action Syntax.

Повторить игру Пример Вышеупомянутый блок-код будет проверять на кнопку контроллера игры, и если одна из них обнаружена, то она возобновит игру.

[Руководство](https://manual.gamemaker.io/lts/en/Drag_And_Drop/Drag_And_Drop_Reference/Game/Restart_Game.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/Drag_And_Drop/Drag_And_Drop_Reference/Game/Restart_Game.htm)

<a id="p-8acffecb98f2"></a>

## Save Game

Это действие сделает основную часть игры для данного файла.

Разделы страницы — Action Syntax.

| Поле или значение | Тип из таблицы | Назначение |
| --- | --- | --- |
| Filename | — | Имя - как струна и с расширением - для сохранения файла (если файл уже существует, он будет переписаны) |

Вы даете имя файла (как струна и включая расширение), и действие будет выполнять ограниченное сохранение из текущего состояния игры.

Сохранить игру Пример Вышеупомянутый код блока действий будет проверять на столкновение с другим примером объекта, и если один из них найден, то он проверяет переменную объекта.

Более всеобъемлющий подход к загрузке и сохранению данных игры см. в File Actions and Buffer Actions.

[Руководство](https://manual.gamemaker.io/lts/en/Drag_And_Drop/Drag_And_Drop_Reference/Game/Save_Game.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/Drag_And_Drop/Drag_And_Drop_Reference/Game/Save_Game.htm)
