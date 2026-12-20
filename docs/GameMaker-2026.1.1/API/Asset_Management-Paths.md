# Asset Management / Paths

[Алфавитный указатель](../Функции.md)

## path_add

`path_add()` → `Asset.GMPath`

**Статус** — Pure=`false`.

С помощью функции можно создать путь в GameMaker без использования редактора.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can create a path in GameMaker without using the path editor.

</details>

**Особенности применения**

- Эта функция возвращает ссылку на путь, который должен храниться в переменной и использоваться в других функциях пути.
- Просьба обратить внимание на то, что созданный путь пуст, т.е. он не имеет очков, поэтому вам придется использовать другие имеющиеся функции для добавления точек к тропе или использования MP-сетей для создания пути.
- Как только вы закончите использовать путь, или хотите создать новый и сохранить его ссылку в той же переменной, вы должны сначала удалить старый путь с path_delete, чтобы предотвратить утечку памяти, которая в конечном итоге может разрушить вашу игру.

[Карточка темы](../Темы/Asset_Management-Paths.md#p-f37acdb8d4a6) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Paths/Path_Manipulation/path_add.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Paths/Path_Manipulation/path_add.htm)

## path_add_point

`path_add_point(index, x, y, speed)` → `Undefined`

**Статус** — Pure=`false`.

С помощью функции можно добавить точку к заданному пути и установить коэффициент скорости.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `index` | `Asset.GMPath` | Обязательный | Индекс пути для добавления точки. |
| `x` | `Real` | Обязательный | Х координаты новой точки. |
| `y` | `Real` | Обязательный | Координаты y новой точки. |
| `speed` | `Real` | Обязательный | Коэффициент скорости точки (значение по умолчанию составляет 100). |

Подсказка имён компилятора — `path_add_point(ind,x,y,speed)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can add a point to the specified path and set its speed factor.

`index` — The index of the path to add the point to.

`x` — The x coordinate of the new point.

`y` — The y coordinate of the new point.

`speed` — The speed factor of the point (default value is 100).

</details>

**Особенности применения**

- Если использовать на трассе от Asset Browser, заметьте, что функция изменит фактический актив, и это навсегда повлияет на то, как этот путь используется всеми объектными примерами в игре с момента использования функции до конца игры.

[Карточка темы](../Темы/Asset_Management-Paths.md#p-cbac08c19c2a) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Paths/Path_Manipulation/path_add_point.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Paths/Path_Manipulation/path_add_point.htm)

## path_append

`path_append(index, path)` → `Undefined`

**Статус** — Pure=`false`.

С помощью функции можно прикрепить один путь к другому, эффективно соединив их вместе.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `index` | `Asset.GMPath` | Обязательный | Новый индекс пути. |
| `path` | `Asset.GMPath` | Обязательный | Индекс пути, который будет приложен к "индексу". |

Подсказка имён компилятора — `path_append(ind,path)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can append one path onto another one, effectively joining them together.

`index` — The new index of the path.

`path` — The index of the path that will be appended to "index".

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ Это не удалит путь, приложенный к игре. Он все еще там, только сейчас в нем нет очков, и если вы больше не хотите использовать его, вы должны удалить его с функцией path_delete.
- Для того чтобы это сработало, необходимо, чтобы оба пути существовали ранее.

[Карточка темы](../Темы/Asset_Management-Paths.md#p-65cb8ffef766) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Paths/Path_Manipulation/path_append.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Paths/Path_Manipulation/path_append.htm)

## path_assign

`path_assign(index, path)` → `Undefined`

**Статус** — Pure=`false`.

С помощью функции можно копировать данные о пути с одного пути на другой. Путь, который копируется для первой очистки (если у него есть точки пути), будет полностью перезаписан путем копирования.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `index` | `Asset.GMPath` | Обязательный | Индекс пути, который будет переписаны. |
| `path` | `Asset.GMPath` | Обязательный | Индекс пути, который перезапишет "индекс". |

Подсказка имён компилятора — `path_assign(ind,path)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can copy the path data from one path to another. The path being copied to will be cleared first (should it have any path points) and be completely overwritten by the path being copied from.

`index` — The index of the path to be overwritten.

`path` — The index of the path that will overwrite "index".

</details>

[Карточка темы](../Темы/Asset_Management-Paths.md#p-87877dfa043a) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Paths/Path_Manipulation/path_assign.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Paths/Path_Manipulation/path_assign.htm)

## path_change_point

`path_change_point(index, n, x, y, speed)` → `Undefined`

**Статус** — Pure=`false`.

С помощью функции можно изменить положение и/или коэффициент скорости любой точки, ранее определенной для пути).

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `index` | `Asset.GMPath` | Обязательный | Индекс пути изменения точки. |
| `n` | `Real` | Обязательный | Определяющая точка для изменения атрибутов. |
| `x` | `Real` | Обязательный | Новая координата x (относительно пути) точки. |
| `y` | `Real` | Обязательный | Новая y координирует (относительно пути) точки. |
| `speed` | `Real` | Обязательный | Новый коэффициент скорости точки. |

Подсказка имён компилятора — `path_change_point(ind,n,x,y,speed)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can change the position and/or the speed factor of any point previously defined for a path).

`index` — The index of the path to change a point of.

`n` — The defining point to change the attributes of.

`x` — The new x coordinate (relative to the path) of the point.

`y` — The new y coordinate (relative to the path) of the point.

`speed` — The new speed factor of the point.

</details>

[Карточка темы](../Темы/Asset_Management-Paths.md#p-8cc2bc7e8bcb) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Paths/Path_Manipulation/path_change_point.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Paths/Path_Manipulation/path_change_point.htm)

## path_clear_points

`path_clear_points(index)` → `Undefined`

**Статус** — Pure=`false`.

С помощью функции можно удалить все определения точек с пути, фактически сделав "пусто" путь.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `index` | `Asset.GMPath` | Обязательный | Индекс пути к очистке. |

Подсказка имён компилятора — `path_clear_points(ind)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can remove all point definitions from a path, effectively making an "empty" path.

`index` — The index of the path to clear.

</details>

[Карточка темы](../Темы/Asset_Management-Paths.md#p-f516347be8a1) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Paths/Path_Manipulation/path_clear_points.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Paths/Path_Manipulation/path_clear_points.htm)

## path_delete

`path_delete(index)` → `Undefined`

**Статус** — Pure=`false`.

Вы можете использовать этот код, чтобы удалить путь из памяти.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `index` | `Asset.GMPath` | Обязательный | Указатель пути удаления. |

Подсказка имён компилятора — `path_delete(ind)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

You can use this code to remove a path from memory.

`index` — The index of the path to delete.

</details>

[Карточка темы](../Темы/Asset_Management-Paths.md#p-8f6930493d93) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Paths/Path_Manipulation/path_delete.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Paths/Path_Manipulation/path_delete.htm)

## path_delete_point

`path_delete_point(index, n)` → `Undefined`

**Статус** — Pure=`false`.

С помощью функции можно удалить точку с указанного пути.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `index` | `Asset.GMPath` | Обязательный | Индекс пути удаления точки. |
| `n` | `Asset.GMPath` | Обязательный | Определяющая точка исключить. |

Подсказка имён компилятора — `path_delete_point(ind,n)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can remove a point from the specified path.

`index` — The index of the path to delete a point from.

`n` — The defining point to delete.

</details>

[Карточка темы](../Темы/Asset_Management-Paths.md#p-90912531437f) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Paths/Path_Manipulation/path_delete_point.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Paths/Path_Manipulation/path_delete_point.htm)

## path_duplicate

`path_duplicate(index)` → `Asset.GMPath`

**Статус** — Pure=`false`.

Эта функция берет путь и копирует его в новый путь.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `index` | `Asset.GMPath` | Обязательный | Индекс существующей схемы дублирования. |

Подсказка имён компилятора — `path_duplicate(ind)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function takes a path and copies it into a new path.

`index` — The index of the existing path to duplicate.

</details>

[Карточка темы](../Темы/Asset_Management-Paths.md#p-6b7295ffef79) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Paths/Path_Manipulation/path_duplicate.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Paths/Path_Manipulation/path_duplicate.htm)

## path_end

`path_end()` → `Undefined`

**Статус** — Pure=`false`.

Эта функция заканчивает текущий путь, по которому следует объект, как установлено при названии функции path_start.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function ends the current path that the instance is following, as set when the function path_start was called.

</details>

**Особенности применения**

- Эта функция должна быть вызвана из области объекта. Ошибка будет выброшена, если нет.

[Карточка темы](../Темы/Asset_Management-Paths.md#p-c6aac8c09a65) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Paths/path_end.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Paths/path_end.htm)

## path_exists

`path_exists(index)` → `Bool`

**Статус** — Pure=`true`.

Эта функция возвращает, существует ли путь с данным индексом или нет.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `index` | `Asset.GMPath` | Обязательный | Индекс пути, на который нужно проверить. |

Подсказка имён компилятора — `path_exists(ind)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function returns whether a path with the given index exists or not.

`index` — The index of the path to check for.

</details>

**Особенности применения**

- Обратите внимание, что если вы проверите существование пути через переменную, которая еще не была объявлена, это вызовет ошибку.
- Этот код проверяет, хранит ли указанная переменная индекс пути, и если он есть, то путь удаляется из памяти.

[Карточка темы](../Темы/Asset_Management-Paths.md#p-7ae600d45637) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Paths/Path_Manipulation/path_exists.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Paths/Path_Manipulation/path_exists.htm)

## path_flip

`path_flip(index)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция берет все точки пути и переворачивает их по горизонтальной оси, меняя фактический элемент пути.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `index` | `Asset.GMPath` | Обязательный | Индекс пути к перевороту. |

Подсказка имён компилятора — `path_flip(ind)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function takes all the path points and flips them along the horizontal axis, changing the actual path asset.

`index` — The index of the path to flip.

</details>

**Особенности применения**

- Поскольку эта функция меняет фактический параметр пути, она будет постоянно влиять на то, как этот путь используется всеми объектными примерами в игре с момента использования функции до конца игры.
- Это перевернет путь, индексированный в переменной мипат вдоль горизонтальной оси.

[Карточка темы](../Темы/Asset_Management-Paths.md#p-49e96e3c64b9) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Paths/Path_Manipulation/path_flip.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Paths/Path_Manipulation/path_flip.htm)

## path_get_closed

`path_get_closed(index)` → `Bool`

**Статус** — Pure=`true`.

Эта функция может использоваться для возвращения, независимо от того, установлен ли путь закрытым (true) или открытым (false), т.е.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `index` | `Asset.GMPath` | Обязательный | Индекс пути проверки. |

Подсказка имён компилятора — `path_get_closed(ind)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to return whether the path is flagged as closed (true) or open (false), i.e. whether the path loops or if it has a definitive beginning and end.

`index` — The index of the path to check.

</details>

**Особенности применения**

- По умолчанию вновь созданный путь закрыт (true).
- В зависимости от закрытого состояния трассы, индексируемой в "pth_Patrol", будет установлен "состояние" до true или false.

[Карточка темы](../Темы/Asset_Management-Paths.md#p-65b5cb11c61b) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Paths/path_get_closed.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Paths/path_get_closed.htm)

## path_get_kind

`path_get_kind(index)` → `Bool`

**Статус** — Pure=`true`.

Эта функция может использоваться для выяснения того, гладкий ли (правда) данный путь (ложный).

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `index` | `Asset.GMPath` | Обязательный | Индекс пути проверки. |

Подсказка имён компилятора — `path_get_kind(ind)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to find out whether the given path is smooth (true) or not (false).

`index` — The index of the path to check.

</details>

**Особенности применения**

- Путь может быть гладким или прямым (путем, который гладок для определения точки), а прямой путь - прямым.
- Это позволит установить переменную "path_kind" до true или false в зависимости от того, какой путь является данный индекс пути.

[Карточка темы](../Темы/Asset_Management-Paths.md#p-757ba6eeb63e) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Paths/path_get_kind.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Paths/path_get_kind.htm)

## path_get_length

`path_get_length(index)` → `Real`

**Статус** — Pure=`true`.

Вы можете использовать эту функцию, чтобы получить точную длину пути в пикселях. Это не приблизительная длина от точки до точки, а точная длина вдоль формы пути, даже если путь гладкий с высокой изогнутой точностью.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `index` | `Asset.GMPath` | Обязательный | Индекс пути измерения. |

Подсказка имён компилятора — `path_get_length(ind)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

You can use this function to get the exact length of a path in pixels. this is not an approximate length from point to point, but rather an exact length along the shape of the path, even when the path is smooth with a high curved precision.

`index` — The index of the path to measure.

</details>

**Особенности применения**

- Это будет устанавливать "path_len" на общую длину пути, индексируемого в "pth_AI" в пикселях.

[Карточка темы](../Темы/Asset_Management-Paths.md#p-be8add626d79) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Paths/path_get_length.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Paths/path_get_length.htm)

## path_get_name

`path_get_name(index)` → `String`

**Статус** — Pure=`true`.

Эта функция возвращает имя пути, на который сделана ссылка как на строку.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `index` | `Asset.GMPath` | Обязательный | Индекс пути проверки. |

Подсказка имён компилятора — `path_get_name(ind)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will return the name of the path that is referenced as a string.

`index` — The index of the path to check.

</details>

**Особенности применения**

- Это будет устанавливать "path_name" на имя пути, индексируемого в данном массиве в позиции 0.

[Карточка темы](../Темы/Asset_Management-Paths.md#p-4c671db4850e) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Paths/path_get_name.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Paths/path_get_name.htm)

## path_get_number

`path_get_number(index)` → `Real`

**Статус** — Pure=`true`.

Эта функция может использоваться для возвращения числа точек на пути.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `index` | `Asset.GMPath` | Обязательный | Индекс пути проверки. |

Подсказка имён компилятора — `path_get_number(ind)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to return the number of points on a path.

`index` — The index of the path to check.

</details>

[Карточка темы](../Темы/Asset_Management-Paths.md#p-b86acd2191c9) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Paths/path_get_number.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Paths/path_get_number.htm)

## path_get_point_speed

`path_get_point_speed(index, n)` → `Real`

**Статус** — Pure=`true`.

С помощью функции можно получить скорость точки (как она определена в редакторе пути или когда вы динамическо добавляете точку пути с использованием path_add_point()), выраженную в процентах.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `index` | `Asset.GMPath` | Обязательный | Индекс пути проверки. |
| `n` | `Real` | Обязательный | Идентификацию очков проверить. |

Подсказка имён компилятора — `path_get_point_speed(ind,n)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can get the speed of the point (as defined in the Path Editor or when you dynamically add a path point using path_add_point()) expressed as a percentage.

`index` — The index of the path to check.

`n` — The point identity to check.

</details>

[Карточка темы](../Темы/Asset_Management-Paths.md#p-f15b1a45109b) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Paths/path_get_point_speed.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Paths/path_get_point_speed.htm)

## path_get_point_x

`path_get_point_x(index, n)` → `Real`

**Статус** — Pure=`true`.

Эта функция возвращает x положение (в координатах комнаты) точки, в которую вы введите путь, который вы индексируете. Если точка находится вне диапазона пути (т.е. путь имеет 8 точек и вы запрашиваете x положение точки 10), то значение 0 будет возвращено.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `index` | `Asset.GMPath` | Обязательный | Индекс пути проверки. |
| `n` | `Real` | Обязательный | Идентификацию очков проверить. |

Подсказка имён компилятора — `path_get_point_x(ind,n)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will return the x position (in room coordinates) of the point that you input for the path that you index. If the point is outside of the range of the path (i.e.: a path has 8 points and you ask for the x position of point 10) then a value of 0 will be returned.

`index` — The index of the path to check.

`n` — The point identity to check.

</details>

[Карточка темы](../Темы/Asset_Management-Paths.md#p-0b6b6acf72e3) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Paths/path_get_point_x.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Paths/path_get_point_x.htm)

## path_get_point_y

`path_get_point_y(index, n)` → `Real`

**Статус** — Pure=`true`.

Эта функция возвращает положение y (в координатах комнаты) точки, в которую вы введите для пути, который вы индексируете. Если точка находится вне диапазона пути (т.е. путь имеет 8 точек и вы запрашиваете положение y точки 10), то значение 0 будет возвращено.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `index` | `Asset.GMPath` | Обязательный | Индекс пути проверки. |
| `n` | `Real` | Обязательный | Идентификацию очков проверить. |

Подсказка имён компилятора — `path_get_point_y(ind,n)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will return the y position (in room coordinates) of the point that you input for the path that you index. If the point is outside of the range of the path (i.e.: a path has 8 points and you ask for the y position of point 10) then a value of 0 will be returned.

`index` — The index of the path to check.

`n` — The point identity to check.

</details>

[Карточка темы](../Темы/Asset_Management-Paths.md#p-035ae1c0ab49) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Paths/path_get_point_y.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Paths/path_get_point_y.htm)

## path_get_precision

`path_get_precision(index)` → `Real`

**Статус** — Pure=`true`.

Эта функция возвращает точность, с которой данный путь был "упрощен", и будет представлять собой целое значение от 1 до 8. Хотя вы можете получить (и установить) это значение для линейного пути, он не будет иметь влияния на то, как объект использует этот путь, поскольку он актуален только в том случае, когда тип пути установлен для "узкого".

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `index` | `Asset.GMPath` | Обязательный | Индекс пути проверки. |

Подсказка имён компилятора — `path_get_precision(ind)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function returns precision with which the given path has been "smoothed", and will be an integer value from 1 to 8. Although you can get (and set) this value for a straight-line path it will have no influence over how an instance uses the path as it is only relevant when the path kind is set to "smooth".

`index` — The index of the path to check.

</details>

[Карточка темы](../Темы/Asset_Management-Paths.md#p-eb76956ec462) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Paths/path_get_precision.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Paths/path_get_precision.htm)

## path_get_speed

`path_get_speed(index, pos)` → `Real`

**Статус** — Pure=`true`.

Эта функция возвращает коэффициент скорости любой конкретной позиции на траектории. Это положение должно быть значением между 0 и 1 (вы можете использовать path_position, если вам нужно текущее положение объекта).

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `index` | `Asset.GMPath` | Обязательный | Индекс пути проверки. |
| `pos` | `Real` | Обязательный | Как далеко от пути проверки. Между 0 (начало) и 1 (конец) может быть десятичным. |

Подсказка имён компилятора — `path_get_speed(ind,pos)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function returns the speed factor of any given position on a path. The position should be a value between 0 and 1 (you can use path_position if you need the current position of the instance).

`index` — The index of the path to check.

`pos` — How far through the path to check. Between 0 (start) and 1 (end), can be decimal.

</details>

**Особенности применения**

- Это установит скорость вызова объекта на коэффициент скорости точки точно на полпути по заданной траектории, разделённой на 20.

[Карточка темы](../Темы/Asset_Management-Paths.md#p-9c6de31253bc) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Paths/path_get_speed.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Paths/path_get_speed.htm)

## path_get_x

`path_get_x(index, pos)` → `Real`

**Статус** — Pure=`true`.

С помощью функции можно получить координаты x позиции на любом заданном пути.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `index` | `Asset.GMPath` | Обязательный | Индекс пути проверки. |
| `pos` | `Real` | Обязательный | Как далеко пройти путь проверки. Между 0 (начало) и 1 (конец). |

Подсказка имён компилятора — `path_get_x(ind,pos)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can get the x coordinate of a position on any given path.

`index` — The index of the path to check.

`pos` — How far through the path to check. Between 0 (start) and 1 (end).

</details>

**Особенности применения**

- Это установит х вызова объекта на координаты х точки точно на полпути по заданному пути.

[Карточка темы](../Темы/Asset_Management-Paths.md#p-842235c1d71b) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Paths/path_get_x.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Paths/path_get_x.htm)

## path_get_y

`path_get_y(index, pos)` → `Real`

**Статус** — Pure=`true`.

С помощью функции можно получить координаты y позиции на любом заданном пути.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `index` | `Asset.GMPath` | Обязательный | Индекс пути проверки. |
| `pos` | `Real` | Обязательный | Как далеко пройти путь проверки. Между 0 (начало) и 1 (конец). |

Подсказка имён компилятора — `path_get_y(ind,pos)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can get the y coordinate of a position on any given path.

`index` — The index of the path to check.

`pos` — How far through the path to check. Between 0 (start) and 1 (end).

</details>

**Особенности применения**

- Это задаст вызов объекту y на координаты y точки точно на полпути по заданному пути.

[Карточка темы](../Темы/Asset_Management-Paths.md#p-fa852afa284c) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Paths/path_get_y.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Paths/path_get_y.htm)

## path_insert_point

`path_insert_point(index, n, x, y, speed)` → `Undefined`

**Статус** — Pure=`false`.

С помощью функции можно вставить новую точку в путь. Эта точка будет добавлена в путь перед точкой "n", которая указана в функции.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `index` | `Asset.GMPath` | Обязательный | Индекс пути включения точки. |
| `n` | `Real` | Обязательный | Определяющая точка для включения новой точки БЕЕЕ. |
| `x` | `Real` | Обязательный | Х координирует (относится к пути) новой точки. |
| `y` | `Real` | Обязательный | У координирует (относится к пути) новую точку. |
| `speed` | `Real` | Обязательный | Коэффициент скорости точки. |

Подсказка имён компилятора — `path_insert_point(ind,n,x,y,speed)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can insert a new point into a path. The point will be added into the path before the point "n" that is specified in the function.

`index` — The index of the path to insert the point into.

`n` — The defining point to insert the new point BEFORE.

`x` — The x coordinate (relative to the path) of the new point.

`y` — The y coordinate (relative to the path) of the new point.

`speed` — The speed factor of the point.

</details>

**Особенности применения**

- Это вставит точку в самом начале пути, индексируемой в переменной "мипат" в точке (50,50) с коэффициентом скорости 100%.

[Карточка темы](../Темы/Asset_Management-Paths.md#p-6549fb057fc9) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Paths/Path_Manipulation/path_insert_point.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Paths/Path_Manipulation/path_insert_point.htm)

## path_mirror

`path_mirror(index)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция берет все точки пути и отражает их по вертикальной оси, меняя фактический элемент пути.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `index` | `Asset.GMPath` | Обязательный | Индекс пути к зеркалу. |

Подсказка имён компилятора — `path_mirror(ind)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function takes all the path points and mirrors them along the vertical axis, changing the actual path asset.

`index` — The index of the path to mirror.

</details>

**Особенности применения**

- Поскольку эта функция меняет фактический параметр пути, она будет постоянно влиять на то, как этот путь используется всеми объектными примерами в игре с момента использования функции до конца игры.
- Это будет отражать путь, индексированный в переменной мипат вдоль вертикальной оси.

[Карточка темы](../Темы/Asset_Management-Paths.md#p-a5ba67005372) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Paths/Path_Manipulation/path_mirror.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Paths/Path_Manipulation/path_mirror.htm)

## path_rescale

`path_rescale(index, xscale, yscale)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция может использоваться для изменения масштабации данной дороги по (или либо) вертикальной и горизонтальной оси, в основном перемещая каждую из точек пути в новое положение, соответствующее этой шкале вокруг центра пути.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `index` | `Asset.GMPath` | Обязательный | Индекс пути к масштабу. |
| `xscale` | `Real` | Обязательный | Что умножить нынешнюю горизонтальную шкалу на. По умолчанию это 1. |
| `yscale` | `Real` | Обязательный | Что умножить нынешнюю вертикальную шкалу на. По умолчанию это 1. |

Подсказка имён компилятора — `path_rescale(ind,xscale,yscale)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to re-scale the given path along both (or either) the vertical and horizontal axis, basically moving each of the path points to a new position corresponding to this scale around the centre of the path.

`index` — The index of the path to scale.

`xscale` — What to multiply the current horizontal scale by. Default scale is 1.

`yscale` — What to multiply the current vertical scale by. Default scale is 1.

</details>

**Особенности применения**

- Это позволит пересмотреть размер данного пути до трехкратного его первоначального размера.

[Карточка темы](../Темы/Asset_Management-Paths.md#p-543a19d5a4d7) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Paths/Path_Manipulation/path_rescale.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Paths/Path_Manipulation/path_rescale.htm)

## path_reverse

`path_reverse(index)` → `Undefined`

**Статус** — Pure=`false`.

С помощью функции можно изменить порядок, в котором нумерованы отдельные точки пути, так что, например, если путь имеет 5 точек, точка 0 становится пунктом 4, точка 1 не будет изменяться, а точка 2 не изменится. Фактическое положение точек остается неизменным, только порядок обработки данных изменяется.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `index` | `Asset.GMPath` | Обязательный | Индекс пути к переменам. |

Подсказка имён компилятора — `path_reverse(ind)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can reverse the order in which the individual path points are numbered, so, for example, if the path has 5 points, point 0 would become point 4, point 1 would be point 3 and point 2 would not be changed. The actual position of the points remains the same, only the order in which they are processed is changed.

`index` — The index of the path to change.

</details>

**Особенности применения**

- Это изменит порядок обработки всех точек на данном пути.

[Карточка темы](../Темы/Asset_Management-Paths.md#p-141a1a26497e) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Paths/Path_Manipulation/path_reverse.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Paths/Path_Manipulation/path_reverse.htm)

## path_rotate

`path_rotate(index, angle)` → `Undefined`

**Статус** — Pure=`false`.

Вы можете использовать эту функцию, чтобы повернуть определенный путь вокруг его центра.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `index` | `Asset.GMPath` | Обязательный | Индекс пути к перевороту. |
| `angle` | `Real` | Обязательный | Угол поворота. |

Подсказка имён компилятора — `path_rotate(ind,angle)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

You can use this function to rotate a given path around its center.

`index` — The index of the path to flip.

`angle` — The angle of rotation degrees.

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ После того, как путь был присвоен объектному случаю с использованием функции path_start(), вы можете использовать path_orientation переменную для изменения вращения пути тоже.
- Это поворачивается по часовой стрелке.

[Карточка темы](../Темы/Asset_Management-Paths.md#p-e01a316434f0) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Paths/Path_Manipulation/path_rotate.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Paths/Path_Manipulation/path_rotate.htm)

## path_set_closed

`path_set_closed(index, closed)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция может использоваться для обозначения данного пути как открытого (ложного) или закрытого (настоящее). Закрытая дорога имеет свою исходную точку, соединенную с конечной точкой, образуя петлю, и открытый путь имеет окончательный, не подключенный старт и финиш.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `index` | `Asset.GMPath` | Обязательный | Индекс пути к переменам. |
| `closed` | `Bool` | Обязательный | Закрыт ли путь (true) или нет (false). |

Подсказка имён компилятора — `path_set_closed(ind,closed)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to flag a given path as being open (false) or closed (true). A closed path has its start point connected to its end point, forming a loop, and an open path has a definitive, unconnected start and finish.

`index` — The index of the path to change.

`closed` — Whether the path is closed (true) or not (false).

</details>

**Особенности применения**

- Эта функция изменяет фактический параметр пути, и поэтому будет постоянно влиять на то, как этот путь используется для всех объектов в игре с момента использования функции до конца игры.
- Если это не то, что вам нужно, то вы должны использовать функцию path_duplicate(), чтобы создать копию пути сначала, затем назовите эту функцию на дублируемом активе (не забудьте позвонить path_delete() на актив, когда он больше не требуется).

[Карточка темы](../Темы/Asset_Management-Paths.md#p-856be921b7c6) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Paths/Path_Manipulation/path_set_closed.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Paths/Path_Manipulation/path_set_closed.htm)

## path_set_kind

`path_set_kind(index, val)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция может использоваться для установления того пути, каким вы хотите быть конкретно указанным активом. Это может быть либо прямой путь (назначить 0), либо гладкий путь (настроить на 1), который учитывает точность пути.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `index` | `Asset.GMPath` | Обязательный | Индекс пути к переменам. |
| `val` | `Real` | Обязательный | Тип пути, 0 для прямой или 1 для гладкой. |

Подсказка имён компилятора — `path_set_kind(ind,kind)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to set the kind of path that you wish the specified asset to be. This can be either a straight line path (set to 0) or a smoothed path (set to 1) which takes into account the path precision.

`index` — The index of the path to change.

`val` — The kind of the path, 0 for straight or 1 for smooth.

</details>

**Особенности применения**

- Это задаст определенный путь, чтобы быть "хорошо" путем.

[Карточка темы](../Темы/Asset_Management-Paths.md#p-5141cb3b4809) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Paths/Path_Manipulation/path_set_kind.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Paths/Path_Manipulation/path_set_kind.htm)

## path_set_precision

`path_set_precision(index, prec)` → `Undefined`

**Статус** — Pure=`false`.

С помощью функции можно изменить "гибкость" пути. Это значение должно быть между 1 и 8 с низким значением, создавая более прямые края с более острыми кривыми между точками, в то время как большее значение будет округлять точки и делать путь гораздо более "извилистым".

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `index` | `Asset.GMPath` | Обязательный | Индекс пути к переменам. |
| `prec` | `Real` | Обязательный | Точность пути должна быть целой между 1 и 8. |

Подсказка имён компилятора — `path_set_precision(ind,prec)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can change the "smoothness" of a path. This value must be between 1 and 8, with a low value creating straighter edges with sharper curves between points, while a higher value will round the points and make the path a lot more "curvy".

`index` — The index of the path to change.

`prec` — The precision of the path. Must be an integer between 1 and 8.

</details>

**Особенности применения**

- Это позволит установить точность данного пути до 2.

[Карточка темы](../Темы/Asset_Management-Paths.md#p-13c4e1ea78e2) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Paths/Path_Manipulation/path_set_precision.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Paths/Path_Manipulation/path_set_precision.htm)

## path_shift

`path_shift(index, xshift, yshift)` → `Undefined`

**Статус** — Pure=`false`.

С помощью функции можно переместить путь по горизонтальной и вертикальной оси.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `index` | `Asset.GMPath` | Обязательный | Индекс пути к переменам. |
| `xshift` | `Real` | Обязательный | Количество горизонтальных пикселей, чтобы сдвинуть путь. Отрицательное = левое, положительное = верно. |
| `yshift` | `Real` | Обязательный | Количество вертикальных пикселей, чтобы сдвинуть путь. Отрицательное = вверх, положительное = вниз. |

Подсказка имён компилятора — `path_shift(ind,xshift,yshift)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can shift a path along the horizontal and vertical axis.

`index` — The index of the path to change.

`xshift` — The number of horizontal pixels to shift the path. Negative=left, positive=right.

`yshift` — The number of vertical pixels to shift the path. Negative=up, positive=down.

</details>

[Карточка темы](../Темы/Asset_Management-Paths.md#p-4690b85952ac) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Paths/Path_Manipulation/path_shift.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Paths/Path_Manipulation/path_shift.htm)

## path_start

`path_start(path, speed, endaction, absolute)` → `Undefined`

**Статус** — Pure=`false`.

Данная функция говорит вызову объекту, чтобы начать выбранный путь. Путь, запущенный объектом, хранится в переменной path_index.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `path` | `Asset.GMPath` | Обязательный | Начнем с индекса пути. |
| `speed` | `Real` | Обязательный | Скорость которой, чтобы следовать по пути в пикселях на шаг, отрицательное значение идет назад. |
| `endaction` | `Constant.PathAction` | Обязательный | Что делать, когда дойдет до конца пути? |
| `absolute` | `Bool` | Обязательный | Должен ли случай вызова объект следовать абсолютному пути, как он находится в редакторе (true), или относительно пути к его нынешнему положению (false). |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function tells the calling instance to start the given path. The path started by the instance is stored in the variable path_index.

`path` — The path index to start.

`speed` — The speed of which to follow the path in pixels per step, negative meaning going backwards.

`endaction` — What to do when the end of the path is reached.

`absolute` — Whether the calling instance should follow the absolute path as it is in the editor (true) or a relative path to its current position (false).

</details>

**Особенности применения**

- Эта функция должна быть вызвана из области объекта. Ошибка будет выброшена, если нет.
- ПРИМЕЧАНИЕ При движении по пути позиция объекта обновляется после события Step, так что во время события Step его положение x и y будет таким же, как и его xprevious и y previous (если только оно не изменено вручную в Begin Step или Step событиях).
- Путь создается из ряда определяющих точек, которые связаны друг с другом и затем используются для планирования движения объекта.
- Как видно из приведенного выше изображения, два случая объекта идут по одному и тому же пути, начавшемуся с path_start, но один из примеров объекта идет по абсолютному пути, а другой идет по относительному пути.
- Константы, используемые для определения поведения объекта, когда он достигает конца пути, приводятся на этой странице.

[Карточка темы](../Темы/Asset_Management-Paths.md#p-19f65eabf8a5) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Paths/path_start.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Paths/path_start.htm)
