# General Game Control

[Все разделы](../Темы.md)

<a id="p-a9d19ce60cbc"></a>

## General Game Control

На этой странице перечислены все функции и переменные, связанные с конкретными функциями игры, такие как погрузка/сбережение, возобновление и т.д.

Разделы страницы — Variable Reference, Function Reference, General Game Control, Highscores, Cursor.

Для отладки игры - они могут использоваться в качестве выходных в файл журнала в случае, например, проблем, а также для показа текущего идентификатора построения и т.д. пользователю, могут использоваться следующие встроенные переменные глобального масштаба:

Чтобы помочь вам создать и поддерживать высокие баллы для ваших игр, GameMaker создаёт глобальный массив высоких баллов из 10 мест, которые вы можете получить доступ, добавить и изменить, чтобы создать свои собственные списки высоких баллов без слишком большой суеты.

Существуют следующие функции, связанные с внутренним списком с высоким рейтингом.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/General_Game_Control/General_Game_Control.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/General_Game_Control/General_Game_Control.htm)

<a id="p-451e3eedb6a1"></a>

## cursor_sprite

Настраивая эту переменную, мы постановим GameMaker использовать в качестве курсора указанный рисунок спрайта (главным образом помещать его на текущее положение мыши x/y каждый шаг).

Значение по умолчанию является неверным идентификатором спрайта (-1), который не является спрайтным изображением для курсора, но вы можете присвоить любой спрайте из игровых активов или того, который был импортирован из внешнего ресурса.

ПРИМЕЧАНИЕ Эта переменная не заменяет курсор окна игры, и она все еще будет нарисована как нормальная. Во избежание этого вы можете использовать функцию window_set_cursor и установить ее на константу cr_none, которая сделает стандартный курсор невидимым.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/General_Game_Control/cursor_sprite.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/General_Game_Control/cursor_sprite.htm)

<a id="p-9eb1f7d5a5ef"></a>

## game_change

Эта функция заканчивается текущей игрой и запускает другую игру, которая включена в Включенные Файлы.

[Сигнатура и параметры game_change](../API/General_Game_Control.md#game_change)

Разделы страницы — Usage Notes, Argument Values Per Platform.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/General_Game_Control/game_change.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/General_Game_Control/game_change.htm)

<a id="p-2fd519a09654"></a>

## game_display_name

Это только переменная возвращает имя игры для целевой платформы, как указано в Game Operations.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/General_Game_Control/game_display_name.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/General_Game_Control/game_display_name.htm)

<a id="p-0f9b7c6d013f"></a>

## game_end

Эта функция заканчивается игрой и приводит в действие Game End Action.

[Сигнатура и параметры game_end](../API/General_Game_Control.md#game_end)

Разделы страницы — Usage Notes.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/General_Game_Control/game_end.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/General_Game_Control/game_end.htm)

<a id="p-d483b9132bcb"></a>

## game_get_speed

Функция служит для получения скорости игры либо как число игровых рам в секунду, либо как количество микросекунд на рамку игры. Обратите внимание, что это не фактическое значение текущей скорости FPS (для этого используется переменная fps_real), а скорее число рам игр (PFS), которые игра попытается поддерживать каждую секунду, или длина каждой игровой рамки в микросекундах, которую игра будет пытаться поддерживать (MPF).

[Сигнатура и параметры game_get_speed](../API/General_Game_Control.md#game_get_speed)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/General_Game_Control/game_get_speed.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/General_Game_Control/game_get_speed.htm)

<a id="p-8b0351a8e547"></a>

## game_id

Это только переменная возвращает уникальный идентификатор для игры, которую вы создали. Вы можете использовать это, если вам нужно уникальное имя файла или что-либо еще, что нуждается в идентификации только вашей игры.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/General_Game_Control/game_id.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/General_Game_Control/game_id.htm)

<a id="p-29184d60a963"></a>

## game_load

С помощью функции можно загрузить игру, которая ранее была сохранена с помощью game_save.

[Сигнатура и параметры game_load](../API/General_Game_Control.md#game_load)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/General_Game_Control/game_load.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/General_Game_Control/game_load.htm)

<a id="p-ca3fcfbcbe26"></a>

## game_load_buffer

Эта функция загружает состояние игры, которое было сохранено ранее. Игра загружается из ранее созданного буфера "Row" (см. Buffers), и буфер должен был иметь состояние игры, сохраненное к ней с помощью функции game_save_buffer.

[Сигнатура и параметры game_load_buffer](../API/General_Game_Control.md#game_load_buffer)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/General_Game_Control/game_load_buffer.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/General_Game_Control/game_load_buffer.htm)

<a id="p-1b689a09d4a8"></a>

## game_project_name

Это только переменная возвращает название вашего проекта GameMaker.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/General_Game_Control/game_project_name.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/General_Game_Control/game_project_name.htm)

<a id="p-59f44d92aff4"></a>

## game_restart

Эта функция возобновляет игру.

[Сигнатура и параметры game_restart](../API/General_Game_Control.md#game_restart)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/General_Game_Control/game_restart.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/General_Game_Control/game_restart.htm)

<a id="p-33446da1565e"></a>

## game_save

Это функция наследия, которая может использоваться для сохранения текущего состояния игры, и она не рекомендуется для использования. Используйте функции файла или буферные функции вместо этого для создания системы сохранения, в которой вы только сохраняете и загружаете конкретные данные игры.

[Сигнатура и параметры game_save](../API/General_Game_Control.md#game_save)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/General_Game_Control/game_save.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/General_Game_Control/game_save.htm)

<a id="p-c119b30dc8bb"></a>

## game_save_buffer

Это вариант функции game_save, поэтому, пожалуйста, прочитайте ее страницу сначала, поскольку она содержит важную информацию, касающуюся ее использования и этой функции.

[Сигнатура и параметры game_save_buffer](../API/General_Game_Control.md#game_save_buffer)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/General_Game_Control/game_save_buffer.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/General_Game_Control/game_save_buffer.htm)

<a id="p-6dbb6d414c39"></a>

## game_save_id

Это только переменные точки к площади местного хранилища, которая зарезервирована для вашей игры на устройстве цели. Смотрите Save Pacients.

Как правило, вам не нужно использовать это для записи или чтения файлов в сохранном районе, поскольку GameMaker автоматически решает пути к сохранному району при прочтении/написании файлов.

Этот справочник может быть или не быть виден другим приложениям в зависимости от платформы.

ПРИМЕЧАНИЕ к цели HTML5: она возвращает пустую строку.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/General_Game_Control/game_save_id.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/General_Game_Control/game_save_id.htm)

<a id="p-16eebf7f0783"></a>

## game_set_speed

Эта функция может использоваться для определения скорости игры. Вы можете установить её одним из двух способов - либо как игровые рамки в секунду (PFS), либо как микросекунды на рамку игры (MPF) - с использованием одной из следующих двух постоянных:

[Сигнатура и параметры game_set_speed](../API/General_Game_Control.md#game_set_speed)

| Поле или значение | Тип из таблицы | Назначение |
| --- | --- | --- |
| gamespeed_fps | — | Устанавливает скорость игры с использованием рам в секунду. |
| gamespeed_microseconds | — | Устанавливает скорость игры с использованием микросекунд на раму. |
| speed | Real | Новая скорость игры (как FPS или MPF). |
| type | Game Speed Constant | Тип метода, использованного для определения скорости игры (см. константы выше). |

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/General_Game_Control/game_set_speed.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/General_Game_Control/game_set_speed.htm)

<a id="p-70de43c9fce3"></a>

## highscore_add

С помощью функции можно добавить имя и счёт во внутренний глобальный список высоких баллов. Нет необходимости проверять значение, чтобы убедиться, достаточно ли оно высоко для включения в список баллов, поскольку GameMaker будет хранить только те значения, которые больше, чем десятое место, хранящееся в списке.

[Сигнатура и параметры highscore_add](../API/General_Game_Control.md#highscore_add)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/General_Game_Control/highscore_add.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/General_Game_Control/highscore_add.htm)

<a id="p-111036513f0c"></a>

## highscore_clear

С помощью функции можно очистить внутренний глобальный список с высоким рейтингом, перезагрузив все имена в значение по умолчанию "неизвестный" и все баллы до значения по умолчанию 0.

[Сигнатура и параметры highscore_clear](../API/General_Game_Control.md#highscore_clear)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/General_Game_Control/highscore_clear.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/General_Game_Control/highscore_clear.htm)

<a id="p-c41c8f950ce4"></a>

## highscore_name

С помощью функции можно получить строки имени, которая была записана в списке с высоким рейтингом в данном положении. Если имя не было введено, строка "Неизвестна" будет возвращена.

[Сигнатура и параметры highscore_name](../API/General_Game_Control.md#highscore_name)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/General_Game_Control/highscore_name.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/General_Game_Control/highscore_name.htm)

<a id="p-c4580f105e31"></a>

## highscore_value

С помощью функции можно получить значение, которое было заложено в список с высоким рейтингом в данной позиции. Если не был введён счёт, функция возвратит 0.

[Сигнатура и параметры highscore_value](../API/General_Game_Control.md#highscore_value)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/General_Game_Control/highscore_value.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/General_Game_Control/highscore_value.htm)
