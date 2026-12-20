# General Game Control

[Алфавитный указатель](../Функции.md)

## game_change

`game_change(working_directory, launch_parameters)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция позволяет закрыть текущий текущий заголовок и запустить другой заголовок, он будет работать только в VM и на некоторых платформах, он будет работать только в пакете, а не в режиме запуска/отладки.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `working_directory` | `String` | Обязательный | Каталог, в котором будет запущена новая игра. |
| `launch_parameters` | `String` | Обязательный | Параметры командной линии будут переданы на новую игру. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function allows you to close the currently running title and launch another title, it will only work in VM and on certain platforms it will only work in a package build and not in run/debug.

`working_directory` — The directory in which the new game will launch.

`launch_parameters` — Command line parameters to be passed to the new game.

</details>

**Особенности применения**

- Эта функция работает только в VM-стройких.
- IMPORTANT GameMaker именует файл .win в зависимости от того, работает ли ваша игра из IDE или из последнего исполнимого (созданного с использованием Create Explorable в Меню Постройки). При прогоне из IDE имя будет стоить " {game_project_name}.win", если не будет "data.win".
- ПРИМЕЧАНИЕ Поскольку файлы детских игр включены в файлы главной игры, они также могут быть получены с главной игры.
- Она позволяет вам иметь главную игру, из которой вы можете запустить другие игры, которые вы держите в другом GameMaker проекте.
- Функция поддерживается на платформах Windows, PCOS, PS4, PS5 и Shift.

[Карточка темы](../Темы/General_Game_Control.md#p-9eb1f7d5a5ef) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/General_Game_Control/game_change.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/General_Game_Control/game_change.htm)

## game_end

`game_end([return_code])` → `Undefined`

**Статус** — Pure=`false`.

С помощью функции можно закончить игру (и Game End Action будет запущен). Это произойдет не мгновенно, а скорее в конце текущего этапа, так что любой код, который вы имеете на том же этапе после этой функции будет все еще работать.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `return_code` | `Real` | Необязательный | Код возврата приложения будет по умолчанию равен 0. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can end the game (and the Game End Event will be triggered). This will not happen instantaneously, but rather at the end of the current step, so any code you have in the same step after this function has been called will still run.

`return_code` — The return code of the application, will default to 0.

</details>

**Особенности применения**

- Это закончится игрой, если игрок нажмёт ключ "эскап".

[Карточка темы](../Темы/General_Game_Control.md#p-0f9b7c6d013f) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/General_Game_Control/game_end.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/General_Game_Control/game_end.htm)

## game_get_speed

`game_get_speed(type)` → `Real`

**Статус** — Pure=`true`.

Функция служит для получения скорости игры либо как число игровых рам в секунду, либо как количество микросекунд на рамку игры. Обратите внимание, что это не фактическое значение текущей скорости FPS (для этого используется переменная fps_real), а скорее число рам игр (PFS), которые игра попытается поддерживать каждую секунду, или длина каждой игровой рамки в микросекундах, которую игра будет пытаться поддерживать (MPF).

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `type` | `Constant.GameSpeed` | Обязательный | Тип метода, который использовался для получения скорости игры. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to get the game speed as either the number of game frames to run per second or as the number of microseconds per game frame. Note that this is not the actual running speed FPS value (for that use the fps_real variable) but rather the number of game frames (FPS) that the game will attempt to maintain each second, or the length of each game frame in microseconds that the game will try to maintain (MPF).

`type` — The type of method used to get the game speed.

</details>

**Особенности применения**

- Так, например, если скорость игры установлена на 30 в Game Operations и вы используете FPS тип, то функция будет возвращена 30, но если вы используете MPF, то функция будет возвращена 33333.

[Карточка темы](../Темы/General_Game_Control.md#p-d483b9132bcb) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/General_Game_Control/game_get_speed.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/General_Game_Control/game_get_speed.htm)

## game_load

`game_load(filename)` → `Undefined`

**Статус** — устаревшее объявление, Pure=`false`.

Это функция наследия, которая может быть использована для загрузки игры, которая ранее была сохранена с использованием game_save(). Заметьте, что она восстановит версию игры, которая использовалась для создания сохранения, так что любые обновления, сделанные после нее, не будут видны. Дополнительная информация, прочитайте страницу на game_save().

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `filename` | `String` | Обязательный | Название файла для загрузки. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This is a legacy function that can be used to load a game that has been previously saved using game_save(). Note that it will restore the version of the game that was used to create the save, so any updates made after it will not be visible. For more info, read the page on game_save().

`filename` — The name of the file to load.

</details>

**Особенности применения**

- Вместо &amp;quot; более подробную информацию &amp;quot; читать &amp;quot; страницу game_save &amp;quot; .

[Карточка темы](../Темы/General_Game_Control.md#p-29184d60a963) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/General_Game_Control/game_load.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/General_Game_Control/game_load.htm)

## game_load_buffer

`game_load_buffer(buffer)` → `Undefined`

**Статус** — Pure=`false`.

С помощью функции можно загрузить состояние игры, которое было сохранено ранее. Игра загружается из ранее созданного буфера, и в буфере должно быть сохранено состояние игры с помощью функции game_save_buffer().

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `buffer` | `Id.Buffer` | Обязательный | Отправка буфера. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can load a game state that has been saved previously. The game is loaded from a previously created "grow" buffer and the buffer must have had a game state saved to it using game_save_buffer() function.

`buffer` — The buffer id to load from.

</details>

[Карточка темы](../Темы/General_Game_Control.md#p-ca3fcfbcbe26) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/General_Game_Control/game_load_buffer.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/General_Game_Control/game_load_buffer.htm)

## game_restart

`game_restart()` → `Undefined`

**Статус** — Pure=`false`.

С помощью функции можно возобновить игру. Это по сути то же самое, что и запуск игры в первый раз, и поэтому Game Start Action будет запущен, а также Game End Action.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can restart the game. This is essentially the same as running the game for the first time and so the Game Start Event will be triggered, as well as the Game End Event.

</details>

**Особенности применения**

- Все источники времени, созданные в call_later году, уничтожаются после возобновления игры.
- Следует отметить, что некоторые вещи не будут перезагрузлены, когда эта функция будет называться:
- Этот код возобновляет игру, когда игрок нажимает клавишу "R".

[Карточка темы](../Темы/General_Game_Control.md#p-59f44d92aff4) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/General_Game_Control/game_restart.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/General_Game_Control/game_restart.htm)

## game_save

`game_save(filename)` → `Undefined`

**Статус** — устаревшее объявление, Pure=`false`.

Это функция наследия, которая может использоваться для сохранения текущего состояния игры, и она не рекомендуется для использования больше. Используйте функции Файла вместо этого для создания системы сохранения, где вы только сохраняете и загружаете конкретные данные игры.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `filename` | `String` | Обязательный | Имя файла, чтобы сохранить игру. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This is a legacy function that can be used to save the current state of the game, and is not recommended for use anymore. Use the File functions instead to create a custom save system where you only save and load specific game data.

`filename` — The name of the file to save the game to.

</details>

**Особенности применения**

- DEPRECALED Файлы, созданные с помощью этой функции, не могут быть подкреплены обновленными версиями Runtime, поэтому замена этой функции новой системой хранения имеет важное значение для обеспечения совместимости с будущими обновлениями GameMaker и по указанным выше причинам обновления, внесенные в вашу собственную игру.
- Эта функция сохранит состояние игры, как она есть, однако она не будет сохранять какие-либо динамические ресурсы, используемые в то время, такие как структуры данных, поверхности, активы, добавленные в режиме работы и т.д.

[Карточка темы](../Темы/General_Game_Control.md#p-33446da1565e) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/General_Game_Control/game_save.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/General_Game_Control/game_save.htm)

## game_save_buffer

`game_save_buffer(buffer)` → `Undefined`

**Статус** — Pure=`false`.

Это вариант функции game_save(), поэтому, пожалуйста, прочитайте сначала ее страницу, поскольку она содержит важную информацию, касающуюся ее использования и использования этой функции.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `buffer` | `Id.Buffer` | Обязательный | Надо сохранить буфер. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This is a variant of the game_save() function, so please read its page first as it contains important information related to its use and to this function's use as well.

`buffer` — The buffer id to save to.

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ Эта функция очень ограничена, и она предназначена для того, чтобы начинающий завод мог быстро запустить систему контрольно-пропускного пункта, однако более развитые пользователи могут предпочесть кодировать свою собственную систему с использованием функций Файла, поскольку игра не позволит сохранить ни один из динамических ресурсов, таких как структура данных, поверхности, добавленные спринтные изображения и т.д.
- С помощью функции можно сохранить текущее состояние игры в ранее созданном буфере "Row" (см. Buffers), который затем может быть загружен снова в любое время с использованием функции game_load_buffer.

[Карточка темы](../Темы/General_Game_Control.md#p-c119b30dc8bb) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/General_Game_Control/game_save_buffer.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/General_Game_Control/game_save_buffer.htm)

## game_set_speed

`game_set_speed(speed, type)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция может использоваться для определения скорости игры. Вы можете установить её одним из двух способов: как рамы игры в секунду (PFS) или как микросекунды на рамку игры (MPF).

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `speed` | `Real` | Обязательный | Новая скорость игры (как FPS или MPF). |
| `type` | `Constant.GameSpeed` | Обязательный | Тип метода, использованного для определения скорости игры. |

Подсказка имён компилятора — `game_set_speed(value,type)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to set the game speed. You can set this in one of two ways: as game frames per second (FPS) or as microseconds per game frame (MPF).

`speed` — The new game speed (as either FPS or MPF).

`type` — The type of method used to set the game speed.

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ по поводу Android, если скорость обновления устройства не может быть установлена на требуемую скорость игры, GameMaker установит ее до целого множества требуемой скорости игры. Если не имеется кратных значений, то используется самая высокая скорость обновления, и рамки пропущены.
- TIP Используйте display_set_timing_method с tm_systemtiming, если вы хотите удалить предел скорости рам из вашей игры.
- Так, например, скорость игры 30 кадров в секунду будет составлять 3333 микросекунды на рамку игры, которая затем будет выражаться этой функцией как:

[Карточка темы](../Темы/General_Game_Control.md#p-16eebf7f0783) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/General_Game_Control/game_set_speed.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/General_Game_Control/game_set_speed.htm)

## highscore_add

`highscore_add(str, numb)` → `Undefined`

**Статус** — Pure=`false`.

С помощью функции можно добавить имя и счёт во внутренний глобальный список высоких баллов. Нет необходимости проверять значение, чтобы убедиться, достаточно ли оно высоко для включения в список баллов, поскольку GameMaker будет хранить только те значения, которые больше, чем десятое место, хранящееся в списке.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `str` | `String` | Обязательный | Строка (название) для присвоения счёта |
| `numb` | `Real` | Обязательный | Количество (счёт) добавить. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can add a name and a score to the internal global high score list. There is no need to check the value to see if it is high enough to enter into the score list as GameMaker will only store those values that are greater than the tenth position stored.

`str` — The string (name) to attribute the score to

`numb` — The number (score) to add.

</details>

[Карточка темы](../Темы/General_Game_Control.md#p-70de43c9fce3) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/General_Game_Control/highscore_add.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/General_Game_Control/highscore_add.htm)

## highscore_clear

`highscore_clear()` → `Undefined`

**Статус** — Pure=`false`.

С помощью функции можно очистить внутренний глобальный список с высоким рейтингом, перезагрузив все имена в значение по умолчанию "неизвестный" и все баллы до значения по умолчанию 0.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>



</details>

[Карточка темы](../Темы/General_Game_Control.md#p-111036513f0c) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/General_Game_Control/highscore_clear.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/General_Game_Control/highscore_clear.htm)

## highscore_name

`highscore_name(place)` → `String`

**Статус** — Pure=`true`.

С помощью функции можно получить строки имени, которая была записана в списке с высоким рейтингом в данном положении. Если имя не было введено, строка "Неизвестна" будет возвращена.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `place` | `Real` | Обязательный | Место на столе (1-10). |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can retrieve the name string that has been stored in the high score list at the given position. If no name has been entered, the string "Unknown" will be returned.

`place` — The place on the table (1-10).

</details>

[Карточка темы](../Темы/General_Game_Control.md#p-c41c8f950ce4) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/General_Game_Control/highscore_name.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/General_Game_Control/highscore_name.htm)

## highscore_value

`highscore_value(place)` → `Real`

**Статус** — Pure=`false`.

С помощью функции можно получить значение, которое было заложено в список с высоким рейтингом в данной позиции. Если не был введён счёт, функция возвратит 0.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `place` | `Real` | Обязательный | Место на столе (1-10). |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can retrieve the score value that has been stored in the high score list at the given position. If no score has been entered, the function will return 0.

`place` — The place on the table (1-10).

</details>

[Карточка темы](../Темы/General_Game_Control.md#p-c4580f105e31) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/General_Game_Control/highscore_value.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/General_Game_Control/highscore_value.htm)
