# Data Structures

[Алфавитный указатель](../Функции.md)

## ds_exists

`ds_exists(ind, type)` → `Bool`

**Статус** — Pure=`true`.

Эта функция проверяет наличие структуры данных данного типа с указанным индексом.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `ind` | `Any` | Обязательный | Изменяющийся индекс для проверки структуры данных |
| `type` | `Constant.DsType` | Обязательный | Тип структуры данных для проверки |

Подсказка имён компилятора — `ds_exists(id, type)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function checks if a data structure of the given type with the given index exists.

`ind` — The variable index to check for the data structure

`type` — The type of data structure to check for

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ: Вы не можете использовать эту функцию для проверки типа структуры данных, поскольку один и тот же номер индекса может использоваться несколькими структурами данных различных типов.
- Вы предоставляете ссылку на ДС (в виде переменной) и тип ДС, который может быть любой из констант, перечисленных ниже, и функция возвращает true, если структура данных существует, и false в ином случае.

[Карточка темы](../Темы/Data_Structures.md#p-b56435dcd6cb) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/ds_exists.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/ds_exists.htm)

## ds_grid_add

`ds_grid_add(index, x, y, val)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция может использоваться для добавления определенного значения (реального или струна) к значению данной клетки в рамках сетки.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `index` | `Id.DsGrid` | Обязательный | Индекс сетки. |
| `x` | `Real` | Обязательный | Положение клетки в сети. |
| `y` | `Real` | Обязательный | Положение Y клетки в сети. |
| `val` | `ArgumentIdentity` | Обязательный | Цена, которую нужно добавить в клетку. |

Подсказка имён компилятора — `ds_grid_add(id,x,y,val)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to add a given value (real or string) to the value of the given cell within the grid. The value to be added must be the same type as that held within the grid cell.

`index` — The index of the grid.

`x` — The x position of the cell in the grid.

`y` — The y position of the cell in the grid.

`val` — The value to add to the cell.

</details>

**Особенности применения**

- Это добавит 6 к данной клетке в рамках сетки ДС, на которую ссылается переменная "grid".

[Карточка темы](../Темы/Data_Structures.md#p-55ff235c9c6c) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Grids/ds_grid_add.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Grids/ds_grid_add.htm)

## ds_grid_add_disk

`ds_grid_add_disk(index, xm, ym, r, val)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция может использоваться для добавления определенного значения (реального или струна) ко всем значениям клеток, обнаруженным в определенной области диска сетки.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `index` | `Id.DsGrid` | Обязательный | Индекс сетки. |
| `xm` | `Real` | Обязательный | Положение диска на сетке. |
| `ym` | `Real` | Обязательный | Положение у диска на сетке. |
| `r` | `Real` | Обязательный | Радиус диска на сетке. |
| `val` | `ArgumentIdentity` | Обязательный | Значение для добавления в клетки внутри диска. |

Подсказка имён компилятора — `ds_grid_add_disk(id,xm,ym,r,val)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to add a given value (real or string) to all the values of the cells found within the defined disk area of a grid. The value to be added must be of the same type as that held within the grid cells.

`index` — The index of the grid.

`xm` — The x position of the disk on the grid.

`ym` — The y position of the disk on the grid.

`r` — The radius of the disk on the grid.

`val` — The value to add to the cells within the disk.

</details>

**Особенности применения**

- Это добавит 2 к всем значениям, содержащимся в ячейках в определенной области диска в сетке ДС, на которую ссылается переменная "связь".

[Карточка темы](../Темы/Data_Structures.md#p-3704124646a2) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Grids/ds_grid_add_disk.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Grids/ds_grid_add_disk.htm)

## ds_grid_add_grid_region

`ds_grid_add_grid_region(index, source, x1, y1, x2, y2, xpos, ypos)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция может использоваться для добавления всех значений всех клеток, обнаруженных в исходный район сетки, к значениям в рамках координатной сетки.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `index` | `Id.DsGrid` | Обязательный | Индекс координатной сетки. |
| `source` | `Id.DsGrid` | Обязательный | Индекс источников. |
| `x1` | `Real` | Обязательный | Слева от зоны клеток, чтобы копировать из истоков. |
| `y1` | `Real` | Обязательный | Верхнее положение области клеток, чтобы копировать из истоков. |
| `x2` | `Real` | Обязательный | Правильное расположение области клеток для копирования из истоков. |
| `y2` | `Real` | Обязательный | Нижнее положение области клеток для копирования из истоков сетки. |
| `xpos` | `Real` | Обязательный | Положение x на координатной сети для добавления в нее региона источника. |
| `ypos` | `Real` | Обязательный | Положение y на сети назначения, к которой добавить исходный регион. |

Подсказка имён компилятора — `ds_grid_add_grid_region(id,source,x1,y1,x2,y2,xpos,ypos)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to add all the values of all the cells found within the source area of a grid to the values within the destination grid.

`index` — The index of the destination grid.

`source` — The index of the source grid.

`x1` — The left position of the region of cells to copy from the source grid.

`y1` — The top position of the region of cells to copy from the source grid.

`x2` — The right position of the region of cells to copy from the source grid.

`y2` — The bottom position of the region of cells to copy from the source grid.

`xpos` — The x position on the destination grid to add the source region to.

`ypos` — The y position on the destination grid to add the source region to.

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ Вы также можете использовать эту функцию на одной и той же сетке для добавления значений из одного района сетки в те, которые хранятся в другом (см. пример кода ниже).

[Карточка темы](../Темы/Data_Structures.md#p-18648882d9fd) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Grids/ds_grid_add_grid_region.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Grids/ds_grid_add_grid_region.htm)

## ds_grid_add_region

`ds_grid_add_region(index, x1, y1, x2, y2, val)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция может использоваться для добавления определенного значения (реального или струна) ко всем значениям клеток, обнаруженным в определенной зоне сетки.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `index` | `Id.DsGrid` | Обязательный | Индекс сетки. |
| `x1` | `Real` | Обязательный | x положение левой части региона в сети. |
| `y1` | `Real` | Обязательный | Положение y верхней части региона в сети. |
| `x2` | `Real` | Обязательный | x положение справа от региона в сети. |
| `y2` | `Real` | Обязательный | Положение y нижней части региона в сети. |
| `val` | `ArgumentIdentity` | Обязательный | Ценность, которую следует использовать для добавления региональных клеток. |

Подсказка имён компилятора — `ds_grid_add_region(id,x1,y1,x2,y2,val)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to add a given value (real or string) to all the values of the cells found within the defined area of a grid. The value to be added must be of the same type as that held within the grid cells.

`index` — The index of the grid.

`x1` — The x position of the left of the region in the grid.

`y1` — The y position of the top of the region in the grid.

`x2` — The x position of the right of the region in the grid.

`y2` — The y position of the bottom of the region in the grid.

`val` — The value to add to the region cells.

</details>

**Особенности применения**

- Это добавит "" ко всем струнам, содержащимся в клетках в пределах определенной области сетки ДС, на которую ссылается переменная "grid".

[Карточка темы](../Темы/Data_Structures.md#p-bff4666dcf2b) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Grids/ds_grid_add_region.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Grids/ds_grid_add_region.htm)

## ds_grid_clear

`ds_grid_clear(index, val)` → `Undefined`

**Статус** — Pure=`false`.

Функция служит для очищения данной сетки DS до конкретного значения. Затем все клетки в рамках сетки будут содержать это значение, которое может быть плавучим номером или струной.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `index` | `Id.DsGrid` | Обязательный | Этот индекс сетки очистить. |
| `val` | `ArgumentIdentity` | Обязательный | Новое значение для всех клеток сетки. |

Подсказка имён компилятора — `ds_grid_clear(id,val)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to clear a given DS grid to a specific value. All cells within the grid will then contain this value, which can be a real number or a string.

`index` — This index of the grid to clear.

`val` — The new value for all grid cells.

</details>

[Карточка темы](../Темы/Data_Structures.md#p-623b9badb603) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Grids/ds_grid_clear.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Grids/ds_grid_clear.htm)

## ds_grid_copy

`ds_grid_copy(destination, source)` → `Undefined`

**Статус** — Pure=`false`.

С помощью функции можно копировать содержимое одной сетки в другую. Обе сетки должны были быть созданы ранее с использованием функции ds_grid_create().

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `destination` | `Id.DsGrid` | Обязательный | Этот индекс сетки, чтобы скопировать. |
| `source` | `Id.DsGrid` | Обязательный | Этот индекс сетки, который можно скопировать. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can copy the contents of one grid into another one. Both grids must have been created previously using the ds_grid_create() function.

`destination` — This index of the grid to copy to.

`source` — This index of the grid to copy from.

</details>

**Особенности применения**

- Это изменит размер сети назначения, с тем чтобы она была такой же, как и исходная.
- Наконец, он очищает старую сетку, чтобы все клетки имели значение -1.

[Карточка темы](../Темы/Data_Structures.md#p-33614f1c0751) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Grids/ds_grid_copy.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Grids/ds_grid_copy.htm)

## ds_grid_create

`ds_grid_create(w, h)` → `Id.DsGrid`

**Статус** — Pure=`false`.

С помощью функции можно создать новую структуру данных DS по заданной ширине и высоте клетки. Эта функция возвращает ID, который должен использоваться во всех дополнительных функциях, связанных с этой сеткой DS.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `w` | `Real` | Обязательный | Ширина сети, которую предстоит создать. |
| `h` | `Real` | Обязательный | Высота сети, которую предстоит создать. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can create a new DS grid data structure of the specified cell width and height. This function returns an ID which must be used in all further functions that deal with this DS grid.

`w` — The width of the grid to be created.

`h` — The height of the grid to be created.

</details>

**Особенности применения**

- Это создает сетку 10 клеток высотой и 10 клеток шириной.

[Карточка темы](../Темы/Data_Structures.md#p-c5b0f3918122) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Grids/ds_grid_create.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Grids/ds_grid_create.htm)

## ds_grid_destroy

`ds_grid_destroy(index)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция удалит из памяти указанную структуру данных, освободив ресурсы, которые она использовала, и удалив все значения, которые она содержала. Эта функция должна всегда использоваться, когда вы будете закончили использовать сетку DS для предотвращения утечки памяти, которая может замедлить и разбить вашу игру.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `index` | `Id.DsGrid` | Обязательный | Этот индекс сетки, чтобы уничтожить. |

Подсказка имён компилятора — `ds_grid_destroy(id)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will remove the given grid data structure from memory, freeing up the resources it was using and removing all values that it contained. This function should always be used when you are finished using the DS grid to prevent memory leaks that can slow down and crash your game.

`index` — This index of the grid to destroy.

</details>

**Особенности применения**

- Вы должны всегда устанавливать переменную, которая держала идентификатор структуры данных в -1 после вызова этой функции, поскольку идентификаторы рециркулируются и переменная может непреднамеренно удерживать активный ресурс, когда содержащийся индекс в конечном счете повторно используется. См. Useage Notes под идентификаторами на типах данных для дополнительной информации.

[Карточка темы](../Темы/Data_Structures.md#p-d9b4b49e447d) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Grids/ds_grid_destroy.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Grids/ds_grid_destroy.htm)

## ds_grid_get

`ds_grid_get(index, x, y)` → `ArgumentIdentity`

**Статус** — Pure=`true`.

Функция служит для получения значения (либо плавающего числа, либо строки) от любой ячейки в данной сетке DS. Если вы пройдете неверные координаты сетки к функции, то возвращенное значение будет undefined и ошибка будет показана в окне вывода.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `index` | `Id.DsGrid` | Обязательный | Индекс сетки. |
| `x` | `Real` | Обязательный | Положение x клетки, которое вы хотите найти значение. |
| `y` | `Real` | Обязательный | Положение Y клетки, которую вы хотите найти значение. |

Подсказка имён компилятора — `ds_grid_get(id,x,y)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to get the value (either a real number or a string) from any cell within the given DS grid. If you pass invalid grid coordinates to the function, then the value returned will be undefined and an error will be shown in the output window.

`index` — The index of the grid.

`x` — The x position of the cell you want to find the value of.

`y` — The y position of the cell you want to find the value of.

</details>

[Карточка темы](../Темы/Data_Structures.md#p-c05f90e630d0) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Grids/ds_grid_get.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Grids/ds_grid_get.htm)

## ds_grid_get_disk_max

`ds_grid_get_disk_max(index, xm, ym, r)` → `ArgumentIdentity`

**Статус** — Pure=`true`.

Эта функция может использоваться для определения максимального значения для всех клеток, обнаруженных в определенной области диска сетки.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `index` | `Id.DsGrid` | Обязательный | Индекс сетки. |
| `xm` | `Real` | Обязательный | Х положение дискового центра в сети. |
| `ym` | `Real` | Обязательный | Положение y дискового центра в сети. |
| `r` | `Real` | Обязательный | Радиус диска в сети. |

Подсказка имён компилятора — `ds_grid_get_disk_max(id,xm,ym,r)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to find the maximum value for all the cells found within the defined disk area of a grid.

`index` — The index of the grid.

`xm` — The x position of the disk center in the grid.

`ym` — The y position of the disk center in the grid.

`r` — The radius of the disk in the grid.

</details>

[Карточка темы](../Темы/Data_Structures.md#p-01afb67f2bb0) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Grids/ds_grid_get_disk_max.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Grids/ds_grid_get_disk_max.htm)

## ds_grid_get_disk_mean

`ds_grid_get_disk_mean(index, xm, ym, r)` → `ArgumentIdentity`

**Статус** — Pure=`true`.

Эта функция может использоваться для определения среднего значения для всех клеток, обнаруженных в определенной области диска сетки (все значения клеток суммируются вместе и затем делятся на общее число клеток, составляющих диск).

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `index` | `Id.DsGrid` | Обязательный | Индекс сетки. |
| `xm` | `Real` | Обязательный | Положение диска на сетке. |
| `ym` | `Real` | Обязательный | Положение у диска на сетке. |
| `r` | `Real` | Обязательный | Радиус диска на сетке. |

Подсказка имён компилятора — `ds_grid_get_disk_mean(id,xm,ym,r)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to find the mean value for all the cells found within the defined disk area of a grid (all cell values are added together and then divided by the total number of cells that make up the disk).

`index` — The index of the grid.

`xm` — The x position of the disk on the grid.

`ym` — The y position of the disk on the grid.

`r` — The radius of the disk on the grid.

</details>

[Карточка темы](../Темы/Data_Structures.md#p-47512dcd455b) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Grids/ds_grid_get_disk_mean.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Grids/ds_grid_get_disk_mean.htm)

## ds_grid_get_disk_min

`ds_grid_get_disk_min(index, xm, ym, r)` → `ArgumentIdentity`

**Статус** — Pure=`true`.

Эта функция может использоваться для определения минимального значения для всех клеток, обнаруженных в определенной области диска сетки.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `index` | `Id.DsGrid` | Обязательный | Индекс сетки. |
| `xm` | `Real` | Обязательный | Положение диска на сетке. |
| `ym` | `Real` | Обязательный | Положение у диска на сетке. |
| `r` | `Real` | Обязательный | Радиус диска на сетке. |

Подсказка имён компилятора — `ds_grid_get_disk_min(id,xm,ym,r)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to find the minimum value for all the cells found within the defined disk area of a grid.

`index` — The index of the grid.

`xm` — The x position of the disk on the grid.

`ym` — The y position of the disk on the grid.

`r` — The radius of the disk on the grid.

</details>

[Карточка темы](../Темы/Data_Structures.md#p-1ae81955dc05) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Grids/ds_grid_get_disk_min.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Grids/ds_grid_get_disk_min.htm)

## ds_grid_get_disk_sum

`ds_grid_get_disk_sum(index, xm, ym, r)` → `ArgumentIdentity`

**Статус** — Pure=`true`.

Эта функция может использоваться для добавления всех значений всех клеток, найденных в определенной области диска сетки вместе.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `index` | `Id.DsGrid` | Обязательный | Индекс сетки. |
| `xm` | `Real` | Обязательный | Положение диска на сетке. |
| `ym` | `Real` | Обязательный | Положение у диска на сетке. |
| `r` | `Real` | Обязательный | Радиус диска на сетке. |

Подсказка имён компилятора — `ds_grid_get_disk_sum(id,xm,ym,r)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to add all the values all the cells found within the defined disk area of a grid together.

`index` — The index of the grid.

`xm` — The x position of the disk on the grid.

`ym` — The y position of the disk on the grid.

`r` — The radius of the disk on the grid.

</details>

[Карточка темы](../Темы/Data_Structures.md#p-cb2095c5ceab) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Grids/ds_grid_get_disk_sum.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Grids/ds_grid_get_disk_sum.htm)

## ds_grid_get_max

`ds_grid_get_max(index, x1, y1, x2, y2)` → `ArgumentIdentity`

**Статус** — Pure=`true`.

Эта функция может использоваться для определения максимального значения для всех клеток, находящихся в определенном районе сетки.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `index` | `Id.DsGrid` | Обязательный | Индекс сетки. |
| `x1` | `Real` | Обязательный | Левую ячейку региона. |
| `y1` | `Real` | Обязательный | Верхний ряд клеток региона. |
| `x2` | `Real` | Обязательный | Правая колонка клетки региона. |
| `y2` | `Real` | Обязательный | Нижний ряд клеток региона. |

Подсказка имён компилятора — `ds_grid_get_max(id,x1,y1,x2,y2)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to find the maximum value for all the cells found within the defined region of a grid.

`index` — The index of the grid.

`x1` — The left cell column of the region.

`y1` — The top cell row of the region.

`x2` — The right cell column of the region.

`y2` — The bottom cell row of the region.

</details>

[Карточка темы](../Темы/Data_Structures.md#p-2426b195656a) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Grids/ds_grid_get_max.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Grids/ds_grid_get_max.htm)

## ds_grid_get_mean

`ds_grid_get_mean(index, x1, y1, x2, y2)` → `ArgumentIdentity`

**Статус** — Pure=`true`.

Эта функция может использоваться для определения среднего значения для всех клеток, обнаруженных в определенном районе сетки (все значения клеток суммируются вместе и затем делятся на общее число клеток, составляющих регион).

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `index` | `Id.DsGrid` | Обязательный | Индекс сетки. |
| `x1` | `Real` | Обязательный | Левую ячейку региона. |
| `y1` | `Real` | Обязательный | Верхний ряд клеток региона. |
| `x2` | `Real` | Обязательный | Правая колонка клетки региона. |
| `y2` | `Real` | Обязательный | Нижний ряд клеток региона. |

Подсказка имён компилятора — `ds_grid_get_mean(id,x1,y1,x2,y2)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to find the mean value for all the cells found within the defined region of a grid (all cell values are added together and then divided by the total number of cells that make the region).

`index` — The index of the grid.

`x1` — The left cell column of the region.

`y1` — The top cell row of the region.

`x2` — The right cell column of the region.

`y2` — The bottom cell row of the region.

</details>

[Карточка темы](../Темы/Data_Structures.md#p-4ef7b6f1f1d5) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Grids/ds_grid_get_mean.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Grids/ds_grid_get_mean.htm)

## ds_grid_get_min

`ds_grid_get_min(index, x1, y1, x2, y2)` → `ArgumentIdentity`

**Статус** — Pure=`true`.

Эта функция может использоваться для определения минимального значения для всех клеток, находящихся в определенном районе сетки.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `index` | `Id.DsGrid` | Обязательный | Индекс сетки. |
| `x1` | `Real` | Обязательный | Левую ячейку региона. |
| `y1` | `Real` | Обязательный | Верхний ряд клеток региона. |
| `x2` | `Real` | Обязательный | Правая колонка клетки региона. |
| `y2` | `Real` | Обязательный | Нижний ряд клеток региона. |

Подсказка имён компилятора — `ds_grid_get_min(id,x1,y1,x2,y2)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to find the minimum value for all the cells found within the defined region of a grid.

`index` — The index of the grid.

`x1` — The left cell column of the region.

`y1` — The top cell row of the region.

`x2` — The right cell column of the region.

`y2` — The bottom cell row of the region.

</details>

[Карточка темы](../Темы/Data_Structures.md#p-71b2e01056ad) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Grids/ds_grid_get_min.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Grids/ds_grid_get_min.htm)

## ds_grid_get_sum

`ds_grid_get_sum(index, x1, y1, x2, y2)` → `Real`

**Статус** — Pure=`true`.

Эта функция может использоваться для добавления всех значений всех клеток, обнаруженных в определенном районе сетки вместе.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `index` | `Id.DsGrid` | Обязательный | Индекс сетки. |
| `x1` | `Real` | Обязательный | Левую ячейку региона. |
| `y1` | `Real` | Обязательный | Верхний ряд клеток региона. |
| `x2` | `Real` | Обязательный | Правая колонка клетки региона. |
| `y2` | `Real` | Обязательный | Нижний ряд клеток региона. |

Подсказка имён компилятора — `ds_grid_get_sum(id,x1,y1,x2,y2)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to add all the values all the cells found within the defined region of a grid together.

`index` — The index of the grid.

`x1` — The left cell column of the region.

`y1` — The top cell row of the region.

`x2` — The right cell column of the region.

`y2` — The bottom cell row of the region.

</details>

[Карточка темы](../Темы/Data_Structures.md#p-80c0b74f6325) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Grids/ds_grid_get_sum.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Grids/ds_grid_get_sum.htm)

## ds_grid_height

`ds_grid_height(index)` → `Real`

**Статус** — Pure=`true`.

Эта функция возвращает высоту данной сетки, которая представляет собой число клеток, которые эта сетка имеет вдоль оси y (целое).

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `index` | `Id.DsGrid` | Обязательный | Этот индекс сетки для определения высоты. |

Подсказка имён компилятора — `ds_grid_height(id)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will return the height of the given grid, which is the number of cells the grid has along the y-axis (an integer).

`index` — This index of the grid to find the height of.

</details>

[Карточка темы](../Темы/Data_Structures.md#p-ffddced9460b) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Grids/ds_grid_height.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Grids/ds_grid_height.htm)

## ds_grid_multiply

`ds_grid_multiply(index, x, y, val)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция умножит значение данной ячейки сетки на указанное количество.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `index` | `Id.DsGrid` | Обязательный | Индекс сетки. |
| `x` | `Real` | Обязательный | Положение клетки в сети. |
| `y` | `Real` | Обязательный | Положение Y клетки в сети. |
| `val` | `Any` | Обязательный | Значение умножения с клеткой. |

Подсказка имён компилятора — `ds_grid_multiply(id,x,y,val)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will multiply the value of a the given grid cell by the specified amount.

`index` — The index of the grid.

`x` — The x position of the cell in the grid.

`y` — The y position of the cell in the grid.

`val` — The value to multiply with the cell.

</details>

**Особенности применения**

- Эта функция будет работать только с реальными числами, а не с нитками.

[Карточка темы](../Темы/Data_Structures.md#p-e4d5d03d0cd9) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Grids/ds_grid_multiply.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Grids/ds_grid_multiply.htm)

## ds_grid_multiply_disk

`ds_grid_multiply_disk(index, xm, ym, r, val)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция будет принимать все значения в данной области ДС в виде диска и умножать каждую из них на указанную величину.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `index` | `Id.DsGrid` | Обязательный | Индекс сетки. |
| `xm` | `Real` | Обязательный | Положение диска на сетке. |
| `ym` | `Real` | Обязательный | Положение у диска на сетке. |
| `r` | `Real` | Обязательный | Радиус диска на сетке. |
| `val` | `Any` | Обязательный | Значение умножения клеток внутри диска. |

Подсказка имён компилятора — `ds_grid_multiply_disk(id,xm,ym,r,val)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will take all the values in a given disc-shaped region of the DS grid, and multiply each one by the given amount.

`index` — The index of the grid.

`xm` — The x position of the disk on the grid.

`ym` — The y position of the disk on the grid.

`r` — The radius of the disk on the grid.

`val` — The value to multiply the cells within the disk with.

</details>

**Особенности применения**

- Эта функция будет работать только с реальными числами, а не с нитками.

[Карточка темы](../Темы/Data_Structures.md#p-561ca15d8020) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Grids/ds_grid_multiply_disk.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Grids/ds_grid_multiply_disk.htm)

## ds_grid_multiply_grid_region

`ds_grid_multiply_grid_region(index, source, x1, y1, x2, y2, xpos, ypos)` → `Undefined`

**Статус** — Pure=`false`.

С помощью функции можно определить область в рамках данной сетки DS, затем взять эти значения и умножить их на те, которые находятся в отдельном регионе одной и той же сетки DS или другой (которая была ранее создана). Первоначальный регион останется неизменным, в то время как регион, с которым они были умножены, будет хранить новые значения для каждой клетки.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `index` | `Id.DsGrid` | Обязательный | Индекс координатной сетки. |
| `source` | `Id.DsGrid` | Обязательный | Индекс источников. |
| `x1` | `Real` | Обязательный | Слева от зоны клеток, чтобы копировать из истоков. |
| `y1` | `Real` | Обязательный | Верхнее положение области клеток, чтобы копировать из истоков. |
| `x2` | `Real` | Обязательный | Правильное расположение области клеток для копирования из истоков. |
| `y2` | `Real` | Обязательный | Нижнее положение области клеток для копирования из истоков сетки. |
| `xpos` | `Real` | Обязательный | Положение x на координатной сети, с тем чтобы умножить исходный регион. |
| `ypos` | `Real` | Обязательный | Положение y в сети назначения, чтобы умножать исходный регион. |

Подсказка имён компилятора — `ds_grid_multiply_grid_region(id,source,x1,y1,x2,y2,xpos,ypos)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can define an area within a given DS grid, then take those values and multiply them with those found in a separate region of either the same DS grid, or another one (which has been previously created). The original region will remain unchanged, while the region that they have been multiplied with will now store the new values for each cell.

`index` — The index of the destination grid.

`source` — The index of the source grid.

`x1` — The left position of the region of cells to copy from the source grid.

`y1` — The top position of the region of cells to copy from the source grid.

`x2` — The right position of the region of cells to copy from the source grid.

`y2` — The bottom position of the region of cells to copy from the source grid.

`xpos` — The x position on the destination grid to multiply the source region with.

`ypos` — The y position on the destination grid to multiply the source region with.

</details>

**Особенности применения**

- Это позволит получить площадь клеток от (0, 0) до (5, 5) сетки DS "mygrid" и умножить их с ячейками из позиции (0, 0) одной и той же сетки DS.

[Карточка темы](../Темы/Data_Structures.md#p-15c4c75a3e38) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Grids/ds_grid_multiply_grid_region.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Grids/ds_grid_multiply_grid_region.htm)

## ds_grid_multiply_region

`ds_grid_multiply_region(index, x1, y1, x2, y2, val)` → `Undefined`

**Статус** — Pure=`false`.

С помощью функции можно указать область сетки, в которой умножить каждое значение клетки на определенное количество.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `index` | `Id.DsGrid` | Обязательный | Индекс сетки. |
| `x1` | `Real` | Обязательный | x положение левой части региона в сети. |
| `y1` | `Real` | Обязательный | Положение y верхней части региона в сети. |
| `x2` | `Real` | Обязательный | x положение справа от региона в сети. |
| `y2` | `Real` | Обязательный | Положение y нижней части региона в сети. |
| `val` | `Any` | Обязательный | Значение умножения с клетками региона. |

Подсказка имён компилятора — `ds_grid_multiply_region(id,x1,y1,x2,y2,val)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can specify a region of the grid in which to multiply each cell value by a given amount.

`index` — The index of the grid.

`x1` — The x position of the left of the region in the grid.

`y1` — The y position of the top of the region in the grid.

`x2` — The x position of the right of the region in the grid.

`y2` — The y position of the bottom of the region in the grid.

`val` — The value to multiply with the region cells.

</details>

**Особенности применения**

- Эта функция будет работать только с реальными числами, а не с нитками.

[Карточка темы](../Темы/Data_Structures.md#p-7a1ac470accf) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Grids/ds_grid_multiply_region.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Grids/ds_grid_multiply_region.htm)

## ds_grid_read

`ds_grid_read(index, string, [legacy (optional)])` → `Undefined`

**Статус** — Pure=`false`.

Функция служит для преобразования строки, которая была создана ранее функцией ds_grid_write() обратно в сетку DS.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `index` | `Id.DsGrid` | Обязательный | Указатель сетки должен быть следующим. |
| `string` | `String` | Обязательный | Строка, которую нужно прочесть в сетке DS. |
| `legacy (optional)` | `Bool` | Необязательный | Могут быть либо true, либо false, либо полностью опущены. |

Подсказка имён компилятора — `ds_grid_read(id,str,...)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to convert a string which has been created previously by the function ds_grid_write() back into a DS grid.

`index` — The index of the grid to read.

`string` — The string to read into the DS grid.

`legacy (optional)` — Can be either true or false or omitted completely.

</details>

**Особенности применения**

- Формат Записи Фундаментальный формат, написанный этой функцией, несколько раз менялся: если указанная строка DS была написана GameMaker: Studio 1.2.x suntime (или старше), вы должны указать факультативное наследие аргументации, установив его до true, поскольку формат строки изменился после этого. GameMaker: Studio 2.3.1 ввела другое изменение формата.

[Карточка темы](../Темы/Data_Structures.md#p-8de2ae1aa7eb) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Grids/ds_grid_read.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Grids/ds_grid_read.htm)

## ds_grid_resize

`ds_grid_resize(index, w, h)` → `Undefined`

**Статус** — Pure=`false`.

С помощью функции можно переоформить данную сетку DS, чтобы иметь другую ширину и/или высоту. Если размер сетки больше, чем нынешняя, новые клетки будут иметь исходное значение 0, а если размер меньше, то значения, содержащиеся в ячейках, которые более не находятся в пределах нового размера, будут утрачены. Все остальные клетки останутся нетронутыми.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `index` | `Id.DsGrid` | Обязательный | Этот индекс сетки переопределить. |
| `w` | `Real` | Обязательный | Новая ширина сетки. |
| `h` | `Real` | Обязательный | Новая высота сетки. |

Подсказка имён компилятора — `ds_grid_resize(id,w,h)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can resize the given DS grid to have a different width and/or height. If the grid size is larger than the current grid, the new cells will have a base value of 0, and if the size is smaller then the values held in the cells that are no longer within the new size will be lost. All other cells will be left untouched.

`index` — This index of the grid to resize.

`w` — The new width of the grid.

`h` — The new height of the grid.

</details>

[Карточка темы](../Темы/Data_Structures.md#p-4c92f88a2858) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Grids/ds_grid_resize.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Grids/ds_grid_resize.htm)

## ds_grid_set

`ds_grid_set(index, x, y, value)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция может использоваться для установки данной ячейки в данной сетке DS на любое значение, которое может быть плавучим номером или струной. Эта функция аналогична функции, используемой сеточным интерфейсом DS для установления значения в клетке сетки.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `index` | `Id.DsGrid` | Обязательный | Этот индекс сетки. |
| `x` | `Real` | Обязательный | Положение х клетки для установки. |
| `y` | `Real` | Обязательный | Положение y клетки для установки. |
| `value` | `ArgumentIdentity` | Обязательный | Значение, с которым можно установить клетку. |

Подсказка имён компилятора — `ds_grid_set(id,x,y,value)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to set a given cell within the given DS grid to any value, which can be a real number or a string. This function is the same as using the DS grid accessor to set the value in a grid cell.

`index` — This index of the grid.

`x` — The x position of the cell to set.

`y` — The y position of the cell to set.

`value` — The value with which to set the cell.

</details>

[Карточка темы](../Темы/Data_Structures.md#p-8502913cb460) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Grids/ds_grid_set.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Grids/ds_grid_set.htm)

## ds_grid_set_disk

`ds_grid_set_disk(index, xm, ym, r, val)` → `Undefined`

**Статус** — Pure=`false`.

С помощью функции можно установить круглое пространство сетки до определенного значения.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `index` | `Id.DsGrid` | Обязательный | Индекс сетки. |
| `xm` | `Real` | Обязательный | Положение диска на сетке. |
| `ym` | `Real` | Обязательный | Положение у диска на сетке. |
| `r` | `Real` | Обязательный | Радиус диска на сетке. |
| `val` | `ArgumentIdentity` | Обязательный | Значение для установки с ячейками внутри диска. |

Подсказка имён компилятора — `ds_grid_set_disk(id,xm,ym,r,val)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can set a circular region of a grid to a certain value.

`index` — The index of the grid.

`xm` — The x position of the disk on the grid.

`ym` — The y position of the disk on the grid.

`r` — The radius of the disk on the grid.

`val` — The value to set with the cells within the disk.

</details>

[Карточка темы](../Темы/Data_Structures.md#p-844701ffe25e) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Grids/ds_grid_set_disk.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Grids/ds_grid_set_disk.htm)

## ds_grid_set_grid_region

`ds_grid_set_grid_region(index, source, x1, y1, x2, y2, xpos, ypos)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция может использоваться для копирования содержания прямоугольной площади клеток сетки из одной (ранее определенной) сетки DS в другую, или же она может использоваться для копирования области в рамках той же сетки.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `index` | `Id.DsGrid` | Обязательный | Индекс координатной сетки. |
| `source` | `Id.DsGrid` | Обязательный | Индекс источников. |
| `x1` | `Real` | Обязательный | Слева от зоны клеток, чтобы копировать из истоков. |
| `y1` | `Real` | Обязательный | Верхнее положение области клеток, чтобы копировать из истоков. |
| `x2` | `Real` | Обязательный | Правильное расположение области клеток для копирования из истоков. |
| `y2` | `Real` | Обязательный | Нижнее положение области клеток для копирования из истоков сетки. |
| `xpos` | `Real` | Обязательный | Х положение на координатной сети, чтобы скопировать исходный регион. |
| `ypos` | `Real` | Обязательный | У положение на координатной сети, чтобы скопировать исходный регион. |

Подсказка имён компилятора — `ds_grid_set_grid_region(id,source,x1,y1,x2,y2,xpos,ypos)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to copy the contents of a rectangular area of grid cells from one (previously defined) DS grid to another, or it can be used to copy a region from within the same grid.

`index` — The index of the destination grid.

`source` — The index of the source grid.

`x1` — The left position of the region of cells to copy from the source grid.

`y1` — The top position of the region of cells to copy from the source grid.

`x2` — The right position of the region of cells to copy from the source grid.

`y2` — The bottom position of the region of cells to copy from the source grid.

`xpos` — The x position on the destination grid to copy the source region to.

`ypos` — The y position on the destination grid to copy the source region to.

</details>

**Особенности применения**

- Это скопировало бы область клеток от (0,0) до (5,5) сетки, индексированной в переменной "t_grid", и копировало бы их в позицию (10,10) в сетке, индексируемой в переменной "grid".

[Карточка темы](../Темы/Data_Structures.md#p-f3597dbe4167) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Grids/ds_grid_set_grid_region.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Grids/ds_grid_set_grid_region.htm)

## ds_grid_set_region

`ds_grid_set_region(index, x1, y1, x2, y2, val)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция может использоваться для установки прямоугольной области данной сетки на определенное значение (которое может быть либо реальным, либо строчным).

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `index` | `Id.DsGrid` | Обязательный | Индекс сетки. |
| `x1` | `Real` | Обязательный | x положение левой части региона в сети. |
| `y1` | `Real` | Обязательный | Положение y верхней части региона в сети. |
| `x2` | `Real` | Обязательный | x положение справа от региона в сети. |
| `y2` | `Real` | Обязательный | Положение y нижней части региона в сети. |
| `val` | `ArgumentIdentity` | Обязательный | Значение для установки региональных клеток. |

Подсказка имён компилятора — `ds_grid_set_region(id,x1,y1,x2,y2,val)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to set a rectangular region of a given grid to a specified value (which can be either a real or a string).

`index` — The index of the grid.

`x1` — The x position of the left of the region in the grid.

`y1` — The y position of the top of the region in the grid.

`x2` — The x position of the right of the region in the grid.

`y2` — The y position of the bottom of the region in the grid.

`val` — The value to set the region cells to.

</details>

**Особенности применения**

- Это позволит установить все клетки в пределах региона сетки, индексируемые в переменной «сети» от 5, 5) до (10, 10) 99.

[Карточка темы](../Темы/Data_Structures.md#p-0ceb4f9bbfb7) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Grids/ds_grid_set_region.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Grids/ds_grid_set_region.htm)

## ds_grid_shuffle

`ds_grid_shuffle(index)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция может использоваться для случайной выборки позиций всех значений во всех клетках в рамках сетки.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `index` | `Id.DsGrid` | Обязательный | Индекс сетки для перемешивания. |

Подсказка имён компилятора — `ds_grid_shuffle(id)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to randomise the positions of all values in all cells within a grid.

`index` — The index of the grid to shuffle.

</details>

**Особенности применения**

- Примечание Эта функция перевешивает ячейки сетки в одни и те же позиции каждый раз, когда игра запускается снова, потому что GameMaker генерирует один и тот же первоначальный случайный семечко каждый раз, чтобы сделать отладочный код гораздо легче. Чтобы избежать использования этого поведения случайным в начале игры.
- Для этого потребуется все значения в сетке DS, индексированные в переменной "grid" и перетаскивающие их вокруг, чтобы получить другой порядок.

[Карточка темы](../Темы/Data_Structures.md#p-06e3b4766b98) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Grids/ds_grid_shuffle.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Grids/ds_grid_shuffle.htm)

## ds_grid_sort

`ds_grid_sort(index, column, ascending)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция может использоваться для сортировки сетки ДС на основе значений из данной колонки (так же, как вы сортируете файлы по дате, размеру и т.д. в OS-разведчике).

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `index` | `Id.DsGrid` | Обязательный | Индекс сетки для сортировки. |
| `column` | `Real` | Обязательный | Колонка, которая будет использоваться для сортировки строк |
| `ascending` | `Bool` | Обязательный | Отбирать ли нижнее или самое высокое (или самое низкое). |

Подсказка имён компилятора — `ds_grid_sort(id,column,ascending)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to sort a DS grid based on the values from a given column (much as you would sort files by date, size, etc., in the OS file explorer).

`index` — The index of the grid to sort.

`column` — The column to use for sorting the rows

`ascending` — Whether to sort lowest to highest (true), or highest to lowest (false).

</details>

**Особенности применения**

- Это позволит использовать все значения в сетке ДС, индексируемые в переменной "сети", и сортировать их по значениям, найденным в третьей колонке сетки (как показано на приведенном выше образе).

[Карточка темы](../Темы/Data_Structures.md#p-7e7a40ffdb4f) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Grids/ds_grid_sort.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Grids/ds_grid_sort.htm)

## ds_grid_to_mp_grid

`ds_grid_to_mp_grid(src, dest, [func])` → `Undefined`

**Статус** — Pure=`false`.

Эта функция может использоваться для преобразования сетки ДС в сетку MP. Вы также можете представить факультативный аргумент для базовой функции для картирования значения ДС к соответствующему значению MP. Если вы не обеспечиваете основной функции, функция будет рассматривать нулевые значения как пустые и ненулевые значения как занятые.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `src` | `Id.DsGrid` | Обязательный | Источник сетки DS. |
| `dest` | `Id.MpGrid` | Обязательный | Сетка назначения MP. |
| `func` | `Function` | Необязательный | Основная функция (которая передается: значение сетки, х и y) и должна возвращаться true (клетка осаждена) или false (клетка пуста) |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to convert a DS grid into an MP grid. You can also provide an optional predicate function argument to map the DS grid value to the corresponding MP grid value. If you don't provide a predicate function, the function will treat zero values as empty and non-zero values as occupied.

`src` — The source DS grid.

`dest` — The destination MP grid.

`func` — A predicate function (that is passed the: grid value, cell x and cell y) and should return true (cell is ocupied) or false (cell is empty)

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ Для преобразования из сетки MP в сетку DS см. mp_grid_to_ds_grid.
- Сертификация DS и MP должна иметь одинаковую ширину и высоту. Если размеры сетки не совпадают, преобразование не сработает и ошибка "Эрор, размер сетки не соответствует" будет выброшена.
- Для определения того, какие значения в сети ДС следует считать "пустыми" или "занятыми", может быть предусмотрена факультативное картографическое назначение.

[Карточка темы](../Темы/Data_Structures.md#p-07c820a3e38b) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Grids/ds_grid_to_mp_grid.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Grids/ds_grid_to_mp_grid.htm)

## ds_grid_value_disk_exists

`ds_grid_value_disk_exists(index, xm, ym, r, val)` → `Bool`

**Статус** — Pure=`true`.

С помощью функции можно проверить, присутствует ли конкретное значение (реальное или струна) в круговой зоне данной сети DS.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `index` | `Id.DsGrid` | Обязательный | Индекс сетки. |
| `xm` | `Real` | Обязательный | Положение диска на сетке. |
| `ym` | `Real` | Обязательный | Положение у диска на сетке. |
| `r` | `Real` | Обязательный | Радиус диска на сетке. |
| `val` | `Any` | Обязательный | Цена, которую нужно найти. |

Подсказка имён компилятора — `ds_grid_value_disk_exists(id,xm,ym,r,val)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can check to see if a specific value (real or string) is present within a circular area of a given DS grid.

`index` — The index of the grid.

`xm` — The x position of the disk on the grid.

`ym` — The y position of the disk on the grid.

`r` — The radius of the disk on the grid.

`val` — The value to find.

</details>

[Карточка темы](../Темы/Data_Structures.md#p-7e54c37c0557) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Grids/ds_grid_value_disk_exists.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Grids/ds_grid_value_disk_exists.htm)

## ds_grid_value_disk_x

`ds_grid_value_disk_x(index, xm, ym, r, val)` → `Real`

**Статус** — Pure=`true`.

С помощью функции можно получить координаты x (в данной сеточной форме диска) значения, которое ищут.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `index` | `Id.DsGrid` | Обязательный | Индекс сетки. |
| `xm` | `Real` | Обязательный | Положение диска на сетке. |
| `ym` | `Real` | Обязательный | Положение у диска на сетке. |
| `r` | `Real` | Обязательный | Радиус диска на сетке. |
| `val` | `Any` | Обязательный | Цена, которую нужно найти. |

Подсказка имён компилятора — `ds_grid_value_disk_x(id,xm,ym,r,val)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can get the x coordinate (within the given grid disc-shaped region) of the value being searched for.

`index` — The index of the grid.

`xm` — The x position of the disk on the grid.

`ym` — The y position of the disk on the grid.

`r` — The radius of the disk on the grid.

`val` — The value to find.

</details>

[Карточка темы](../Темы/Data_Structures.md#p-8e307fead261) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Grids/ds_grid_value_disk_x.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Grids/ds_grid_value_disk_x.htm)

## ds_grid_value_disk_y

`ds_grid_value_disk_y(index, xm, ym, r, val)` → `Real`

**Статус** — Pure=`true`.

С помощью функции можно получить координаты y (в данной сеточной форме диска) значения, которое ищут.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `index` | `Id.DsGrid` | Обязательный | Индекс сетки. |
| `xm` | `Real` | Обязательный | Положение диска на сетке. |
| `ym` | `Real` | Обязательный | Положение у диска на сетке. |
| `r` | `Real` | Обязательный | Радиус диска на сетке. |
| `val` | `Any` | Обязательный | Цена, которую нужно найти. |

Подсказка имён компилятора — `ds_grid_value_disk_y(id,xm,ym,r,val)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can get the y coordinate (within the given grid disc-shaped region) of the value being searched for.

`index` — The index of the grid.

`xm` — The x position of the disk on the grid.

`ym` — The y position of the disk on the grid.

`r` — The radius of the disk on the grid.

`val` — The value to find.

</details>

[Карточка темы](../Темы/Data_Structures.md#p-ec8aa7a86219) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Grids/ds_grid_value_disk_y.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Grids/ds_grid_value_disk_y.htm)

## ds_grid_value_exists

`ds_grid_value_exists(index, x1, y1, x2, y2, val)` → `Bool`

**Статус** — Pure=`true`.

С помощью функции можно проверить, присутствует ли конкретное значение (реальное или струна) в прямоугольной зоне данной сетки DS.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `index` | `Id.DsGrid` | Обязательный | Индекс сетки. |
| `x1` | `Real` | Обязательный | x положение левой части региона в сети. |
| `y1` | `Real` | Обязательный | Положение y верхней части региона в сети. |
| `x2` | `Real` | Обязательный | x положение справа от региона в сети. |
| `y2` | `Real` | Обязательный | Положение y нижней части региона в сети. |
| `val` | `Any` | Обязательный | Цена, которую нужно найти. |

Подсказка имён компилятора — `ds_grid_value_exists(id,x1,y1,x2,y2,val)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can check to see if a specific value (real or string) is present within a rectangular area of a given DS grid.

`index` — The index of the grid.

`x1` — The x position of the left of the region in the grid.

`y1` — The y position of the top of the region in the grid.

`x2` — The x position of the right of the region in the grid.

`y2` — The y position of the bottom of the region in the grid.

`val` — The value to find.

</details>

[Карточка темы](../Темы/Data_Structures.md#p-7710e74e3291) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Grids/ds_grid_value_exists.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Grids/ds_grid_value_exists.htm)

## ds_grid_value_x

`ds_grid_value_x(index, x1, y1, x2, y2, val)` → `Real`

**Статус** — Pure=`true`.

С помощью функции можно получить координаты x (в пределах данной прямоугольной области сетки) искомого значения. Если значение, которое ищет, не существует, функция возвращается -1.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `index` | `Id.DsGrid` | Обязательный | Индекс сетки. |
| `x1` | `Real` | Обязательный | x положение левой части зоны в сети от 0 до (ширина сетки - 1). |
| `y1` | `Real` | Обязательный | Положение y верхней части сетки от 0 до (высота связки - 1). |
| `x2` | `Real` | Обязательный | x положение справа от области в сети от 0 до (ширина сетки - 1). |
| `y2` | `Real` | Обязательный | Положение y нижней части сетки от 0 до (высота связки - 1). |
| `val` | `Any` | Обязательный | Цена, которую нужно найти. |

Подсказка имён компилятора — `ds_grid_value_x(id,x1,y1,x2,y2,val)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can get the x coordinate (within the given rectangular grid region) of the value being searched for. If the value being searched for does not exist, the function will return -1.

`index` — The index of the grid.

`x1` — The x position of the left of the region in the grid, from 0 to (grid width - 1).

`y1` — The y position of the top of the region in the grid, from 0 to (grid height - 1).

`x2` — The x position of the right of the region in the grid, from 0 to (grid width - 1).

`y2` — The y position of the bottom of the region in the grid, from 0 to (grid height - 1).

`val` — The value to find.

</details>

[Карточка темы](../Темы/Data_Structures.md#p-f9570adaf194) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Grids/ds_grid_value_x.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Grids/ds_grid_value_x.htm)

## ds_grid_value_y

`ds_grid_value_y(index, x1, y1, x2, y2, val)` → `Real`

**Статус** — Pure=`true`.

С помощью функции можно получить координаты y (в пределах данной прямоугольной области сетки) величины, которую ищут. Если значение, которое ищет, не существует, функция возвращается -1.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `index` | `Id.DsGrid` | Обязательный | Индекс сетки. |
| `x1` | `Real` | Обязательный | x положение левой части зоны в сети от 0 до (ширина сетки - 1). |
| `y1` | `Real` | Обязательный | Положение y верхней части сетки от 0 до (высота связки - 1). |
| `x2` | `Real` | Обязательный | x положение справа от области в сети от 0 до (ширина сетки - 1). |
| `y2` | `Real` | Обязательный | Положение y нижней части сетки от 0 до (высота связки - 1) |
| `val` | `Any` | Обязательный | Цена, которую нужно найти. |

Подсказка имён компилятора — `ds_grid_value_y(id,x1,y1,x2,y2,val)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can get the y coordinate (within the given rectangular grid region) of the value being searched for. If the value being searched for does not exist, the function will return -1.

`index` — The index of the grid.

`x1` — The x position of the left of the region in the grid, from 0 to (grid width - 1).

`y1` — The y position of the top of the region in the grid, from 0 to (grid height - 1).

`x2` — The x position of the right of the region in the grid, from 0 to (grid width - 1).

`y2` — The y position of the bottom of the region in the grid, from 0 to (grid height - 1)

`val` — The value to find.

</details>

[Карточка темы](../Темы/Data_Structures.md#p-50101a34ac59) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Grids/ds_grid_value_y.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Grids/ds_grid_value_y.htm)

## ds_grid_width

`ds_grid_width(index)` → `Real`

**Статус** — Pure=`true`.

Эта функция возвращает ширину данной сетки, которая представляет собой число клеток, которые эта сетка имеет вдоль оси x (целое).

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `index` | `Id.DsGrid` | Обязательный | Этот индекс сетки для определения ширины. |

Подсказка имён компилятора — `ds_grid_width(id)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will return the width of the given grid, which is the number of cells the grid has along the x-axis (an integer).

`index` — This index of the grid to find the width of.

</details>

[Карточка темы](../Темы/Data_Structures.md#p-4529352684f8) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Grids/ds_grid_width.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Grids/ds_grid_width.htm)

## ds_grid_write

`ds_grid_write(index)` → `String`

**Статус** — Pure=`true`.

Функция служит для преобразования данной сетки DS в строку, которая затем может храниться во внешнем файле (например). Вы можете прочитать возвратную строку из этой функции обратно в сетку DS с помощью функции ds_grid_read().

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `index` | `Id.DsGrid` | Обязательный | Индекс сетки для записи. |

Подсказка имён компилятора — `ds_grid_write(id)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to convert the given DS grid into a string, which can then be stored in an external file (for example). You can read the returned string from this function back into a DS grid using the function ds_grid_read().

`index` — The index of the grid to write.

</details>

**Особенности применения**

- Возвращенная строка - это не считываемая с человека нить, а скорее свалка содержимого структуры данных.

[Карточка темы](../Темы/Data_Structures.md#p-48beb98c31c7) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Grids/ds_grid_write.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Grids/ds_grid_write.htm)

## ds_list_add

`ds_list_add(id, ...)` → `Undefined`

**Статус** — Pure=`false`.

Функция служит для добавления нового значения (реального или струна) в список, который будет добавлен в конце. Функция может принимать столько дополнительных факультативных аргументов, сколько вам потребуется, что позволит вам последовательно добавлять несколько значений в список в одном вызове.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `id` | `Id.DsList` | Обязательный | Идентификатор списка, к которому следует добавить. |
| `...` | `ArgumentIdentity` | Повторяемый | Ценность, которую следует добавить в список. |

Подсказка имён компилятора — `ds_list_add(id,value,...)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to add a new value (real or string) to the list, which will be added on at the end. The function can take as many further optional arguments as you require, permitting you to add multiple values consecutively to the list in a single call.

`id` — The id of the list to add to.

`...` — The value to add to the list.

</details>

[Карточка темы](../Темы/Data_Structures.md#p-53fe3a07d114) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Lists/ds_list_add.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Lists/ds_list_add.htm)

## ds_list_clear

`ds_list_clear(id)` → `Undefined`

**Статус** — Pure=`false`.

С помощью функции можно очистить все данные из данной структуры данных списка.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `id` | `Id.DsList` | Обязательный | Идентификатор структуры данных, чтобы очистить. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can clear all data from the given list data structure.

`id` — The id of the data structure to clear.

</details>

[Карточка темы](../Темы/Data_Structures.md#p-e69247781966) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Lists/ds_list_clear.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Lists/ds_list_clear.htm)

## ds_list_copy

`ds_list_copy(destination, source)` → `Undefined`

**Статус** — Pure=`false`.

С помощью функции можно скопировать содержание одного списка в другой. Оба списка должны были быть созданы ранее, и если список уже скопирован для включения в него информации, то сначала этот список будет снят. Конечным результатом являются два независимых списка, содержащих одну и ту же информацию.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `destination` | `Id.DsList` | Обязательный | Идентификатор списка, который копируется. |
| `source` | `Id.DsList` | Обязательный | Идентификатор списка, который будет скопирован. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can copy the contents of one list into another. Both lists must have been created previously and if the list being copied to already has information within it, this list will be cleared first. The end result is two independent lists which contain the same information.

`destination` — The id of the list being copied to.

`source` — The id of the list to be copied from.

</details>

[Карточка темы](../Темы/Data_Structures.md#p-4ef6a1abb37e) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Lists/ds_list_copy.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Lists/ds_list_copy.htm)

## ds_list_create

`ds_list_create()` → `Id.DsList`

**Статус** — Pure=`false`.

Создаёт пустой список DS и возвращает его дескриптор. Владелец списка должен вызвать ds_list_destroy, когда список перестанет использоваться.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function creates a new list data structure and returns a handle to it.

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ: Если вы попытаетесь получить доступ к значению в списке до того, как он будет населён (т.е. список является "пустым"), то обратный показатель может быть равен 0, поскольку внутренние несколько записей в списке устанавливаются для сведения к минимуму вопросов эффективности при первоначальном добавлении элементов в список (хотя функция ds_list_size все еще будет возвращать 0 в недавно созданном списке). Если вы хотите обеспечить, чтобы список был "настоящим" пустым при создании, вам следует позвонить ds_list_clear после создания списка, что значит, что любые значения, возвращенные для незагруженных графов списка, будут составлять undefined.
- Это создаст новый список и присвоит его индексный идентификатор объекту переменного списка.

[Карточка темы](../Темы/Data_Structures.md#p-d388847081c6) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Lists/ds_list_create.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Lists/ds_list_create.htm)

## ds_list_delete

`ds_list_delete(id, pos)` → `Undefined`

**Статус** — Pure=`false`.

С помощью функции можно удалить значение, хранящееся в конкретном положении в списке.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `id` | `Id.DsList` | Обязательный | Идентификатор списка, чтобы измениться. |
| `pos` | `Real` | Обязательный | В списке исключить значение. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can remove the value stored at a specific position within the list.

`id` — The id of the list to change.

`pos` — Where in the list to delete the value.

</details>

[Карточка темы](../Темы/Data_Structures.md#p-bec4d86b798c) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Lists/ds_list_delete.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Lists/ds_list_delete.htm)

## ds_list_destroy

`ds_list_destroy(id)` → `Undefined`

**Статус** — Pure=`false`.

Освобождает список по дескриптору. Сохранённые в других переменных копии дескриптора после этого указывают на уже освобождённый список.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `id` | `Id.DsList` | Обязательный | Идентификатор структуры данных, которую нужно удалить. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will remove the given list data structure from memory, freeing up the resources it was using and removing all values that it contained.

`id` — The id of the data structure to remove.

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ Уничтожение списка позволит устранить ссылки на любые элементы данных, хранящиеся в нем, что вызывает утечку памяти, поэтому вам нужно будет пройти через список и уничтожить все элементы структуры данных вручную, прежде чем уничтожить его, чтобы предотвратить это. Единственное время, когда это не требуется, это когда вы помечаете любые элементы в списке как другой список DS или как карта DS, в этом случае эти элементы будут уничтожены и их память также автоматически очищаются.
- Вы должны всегда устанавливать переменную, которая держала идентификатор структуры данных в -1 после вызова этой функции, поскольку идентификаторы рециркулируются и переменная может непреднамеренно удерживать активный ресурс, когда содержащийся индекс в конечном счете повторно используется. См. Useage Notes под идентификаторами на типах данных для дополнительной информации.

[Карточка темы](../Темы/Data_Structures.md#p-05c199fea521) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Lists/ds_list_destroy.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Lists/ds_list_destroy.htm)

## ds_list_empty

`ds_list_empty(id)` → `Bool`

**Статус** — Pure=`true`.

С помощью функции можно проверить указанный список DS, чтобы узнать, пусто ли оно (возвращение true) или нет (возвращение false).

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `id` | `Id.DsList` | Обязательный | Идентификатор структуры данных для проверки. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can check the given DS list to see if it is empty (returns true) or not (returns false).

`id` — The id of the data structure to check.

</details>

[Карточка темы](../Темы/Data_Structures.md#p-3b251f8c8dc7) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Lists/ds_list_empty.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Lists/ds_list_empty.htm)

## ds_list_find_index

`ds_list_find_index(id, val)` → `Real`

**Статус** — Pure=`true`.

С помощью функции можно проверить указанный список для значения и место в списке для этого значения будет возвращено. Обратите внимание, что если в списке есть несколько записей с одинаковым значением, то положение любого из них может быть возвращено, и если значение не существует, -1 будет возвращено.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `id` | `Id.DsList` | Обязательный | Идентификатор списка, который нужно использовать. |
| `val` | `Any` | Обязательный | Цена, которую нужно найти. |

Подсказка имён компилятора — `ds_list_find_index(id,value)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can check the given list for a value and the position within the list for that value will be returned. Note that if there are multiple entries in the list with the same value, the position of any one of them may be returned, and if the value doesn't exist, -1 will be returned.

`id` — The id of the list to use.

`val` — The value to find.

</details>

[Карточка темы](../Темы/Data_Structures.md#p-4cc82c1767ad) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Lists/ds_list_find_index.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Lists/ds_list_find_index.htm)

## ds_list_find_value

`ds_list_find_value(id, pos)` → `ArgumentIdentity`

**Статус** — Pure=`true`.

С помощью функции можно проверить данное положение списка, и значение, содержащееся в списке для этой позиции, будет возвращено. Обратите внимание, что если вы даете позицию, которая не соответствует указанному размеру списка (т.е. положение 11 в списке десяти значений), то функция может вернуть undefined или 0.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `id` | `Id.DsList` | Обязательный | Идентификатор списка, который нужно использовать. |
| `pos` | `Real` | Обязательный | Место для просмотра, где 0 соответствует самому началу списка, и конечная позиция - ds_list_size(id)-1. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can check the given list position and the value held within the list for that position will be returned. Note that if you give a position that is outside of the given list size (i.e.: position 11 in a 10 value list) then the function may return undefined or 0.

`id` — The id of the list to use.

`pos` — The position to look at, where 0 corresponds to the very beginning of the list and the final position is ds_list_size(id)-1.

</details>

[Карточка темы](../Темы/Data_Structures.md#p-fc92034e1661) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Lists/ds_list_find_value.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Lists/ds_list_find_value.htm)

## ds_list_insert

`ds_list_insert(id, pos, val)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция добавляет данное значение в список в данной позиции. Если список содержит больше значений после данной позиции, их положение будет переключено на одно место, чтобы сделать пространство больше списка на одно.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `id` | `Id.DsList` | Обязательный | Идентификатор списка, к которому следует добавить. |
| `pos` | `Real` | Обязательный | Положение для добавления значения, когда 0 соответствует самому началу списка и окончательное положение составляет ds_list_size(id)-1. |
| `val` | `ArgumentIdentity` | Обязательный | Ценность, которую следует добавить в список. |

Подсказка имён компилятора — `ds_list_insert(id,pos,value)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will add the given value into the list at the given position. if the list contains more values after the given position, their position will be shifted up one to make room making the list larger by one.

`id` — The id of the list to add to.

`pos` — The position to add the value, where 0 corresponds to the very beginning of the list and the final position is ds_list_size(id)-1.

`val` — The value to add to the list.

</details>

[Карточка темы](../Темы/Data_Structures.md#p-5f44983fc106) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Lists/ds_list_insert.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Lists/ds_list_insert.htm)

## ds_list_is_list

`ds_list_is_list(id, pos)` → `Bool`

**Статус** — Pure=`true`.

С помощью функции можно проверить, хранится ли другой список DS в заданном месте в списке DS.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `id` | `Id.DsList` | Обязательный | Идентификатор списка, который нужно проверить. |
| `pos` | `Real` | Обязательный | Место в списке, чтобы проверить. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can check to see if another DS list is stored at the given position within a DS list.

`id` — The id of the list to check.

`pos` — The position within the list to check.

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ Это позволит обнаружить только списки, которые были маркированы вручную с использованием функции ds_list_mark_as_list.

[Карточка темы](../Темы/Data_Structures.md#p-262759ba0617) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Lists/ds_list_is_list.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Lists/ds_list_is_list.htm)

## ds_list_is_map

`ds_list_is_map(id, pos)` → `Bool`

**Статус** — Pure=`true`.

С помощью функции можно проверить, хранится ли карта DS в заданном положении в списке DS.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `id` | `Id.DsList` | Обязательный | Идентификатор списка, который нужно проверить. |
| `pos` | `Real` | Обязательный | Место в списке, чтобы проверить. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can check to see if a DS map is stored at the given position within a DS list.

`id` — The id of the list to check.

`pos` — The position within the list to check.

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ Это позволит обнаружить только карты, которые были маркированы вручную с использованием функции ds_list_mark_as_map.

[Карточка темы](../Темы/Data_Structures.md#p-f71b4239cf64) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Lists/ds_list_is_map.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Lists/ds_list_is_map.htm)

## ds_list_mark_as_list

`ds_list_mark_as_list(id, pos)` → `Real`

**Статус** — Pure=`false`.

Эта функция будет «маркировать» (или «флаг») определенную позицию в ранее созданном списке DS как содержащий другой список DS, что позволит правильно кодировать список, содержащий список, в строки JSON с json_encode().

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `id` | `Id.DsList` | Обязательный | Идентификатор списка. |
| `pos` | `Real` | Обязательный | Место в списке для обозначения. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will "mark" (or "flag") a given position within a previously created DS list as holding another DS list, allowing for the correct encoding of the list containing the list into a JSON string with json_encode().

`id` — The id of the list to mark.

`pos` — The position within the list to mark.

</details>

**Особенности применения**

- Если позиция, которая была отмечена изменениями в списке, будет изменена, то "марка" будет перемещаться с ней, так что если вы пометите позицию 3 в списке (например), а затем вставить еще два пункта ниже, чтобы она переместилась на позицию 5, то она будет по-прежнему маркирована как список.
- Эта функциональность необходима при кодировании струн JSON (которые вы можете создать с использованием json_encode), но также может быть полезной при гнезде структуры данных, поскольку объекты, обозначенные таким образом, будут автоматически собираться мусор (уничтожаться) при уничтожении списка материнской DS.

[Карточка темы](../Темы/Data_Structures.md#p-d0414173c7a1) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Lists/ds_list_mark_as_list.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Lists/ds_list_mark_as_list.htm)

## ds_list_mark_as_map

`ds_list_mark_as_map(id, pos)` → `Real`

**Статус** — Pure=`false`.

Данная функция будет «маркировать» (или «флаг») определенную позицию в ранее созданном списке DS как держащую карту DS, что позволит правильно кодировать список, содержащий карту, в строки JSON с json_encode().

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `id` | `Id.DsList` | Обязательный | Идентификатор списка. |
| `pos` | `Real` | Обязательный | Место в списке для обозначения. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will "mark" (or "flag") a given position within a previously created DS list as holding a DS map, allowing for the correct encoding of the list containing the map into a JSON string with json_encode().

`id` — The id of the list to mark.

`pos` — The position within the list to mark.

</details>

**Особенности применения**

- Если позиция, которая была отмечена изменениями в списке, будет изменена, то "марка" будет перемещаться с ней, так что если вы пометите позицию 3 в списке (например), а затем вставить еще два пункта ниже, чтобы она переместилась на позицию 5, то она будет по-прежнему маркирована как список.
- Эта функциональность необходима при кодировании струн JSON (которые вы можете создать с использованием json_encode), но также может быть полезной при гнезде структуры данных, поскольку объекты, обозначенные таким образом, будут автоматически собираться мусор (уничтожаться) при уничтожении списка материнской DS.

[Карточка темы](../Темы/Data_Structures.md#p-af70875fff60) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Lists/ds_list_mark_as_map.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Lists/ds_list_mark_as_map.htm)

## ds_list_read

`ds_list_read(id, str, [legacy (optional)])` → `Undefined`

**Статус** — Pure=`false`.

С помощью функции можно воссоздать сохранённый список DS (который ранее был записан как струна с использованием ds_list_write()).

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `id` | `Id.DsList` | Обязательный | Идентификатор структуры данных, по которому следует читать. |
| `str` | `String` | Обязательный | Строка, из которой можно читать. |
| `legacy (optional)` | `Bool` | Необязательный | Могут быть либо true, либо false, либо полностью опущены. |

Подсказка имён компилятора — `ds_list_read(id,str,...)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can recreate a saved DS list (one that has previously been written as a string using ds_list_write()).

`id` — The id of the data structure to read into.

`str` — The string to read from.

`legacy (optional)` — Can be either true or false or omitted completely.

</details>

**Особенности применения**

- Формат Записи Фундаментальный формат, написанный этой функцией, несколько раз менялся: если указанная строка DS была написана GameMaker: Studio 1.2.x suntime (или старше), вы должны указать факультативное наследие аргументации, установив его до true, поскольку формат строки изменился после этого. GameMaker: Studio 2.3.1 ввела другое изменение формата.

[Карточка темы](../Темы/Data_Structures.md#p-28d6e1e271f0) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Lists/ds_list_read.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Lists/ds_list_read.htm)

## ds_list_replace

`ds_list_replace(id, pos, val)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция заменит значение в данном положении другим значением.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `id` | `Id.DsList` | Обязательный | Идентификатор списка, чтобы измениться. |
| `pos` | `Real` | Обязательный | Положение для замены значения, когда 0 соответствует самому началу списка и окончательное положение составляет ds_list_size(id)-1. |
| `val` | `ArgumentIdentity` | Обязательный | Новое значение для замены данного значения. |

Подсказка имён компилятора — `ds_list_replace(id,pos,value)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will replace the value at the given position by another one.

`id` — The id of the list to change.

`pos` — The position to replace the value, where 0 corresponds to the very beginning of the list and the final position is ds_list_size(id)-1.

`val` — The new value to replace the given value with.

</details>

**Особенности применения**

- :: Попытка заменять предмет на позиции вне пределов приводит к ошибке, например ds_list_replace: попытка получить доступ к индексу выбывших из оборота [81 4].

[Карточка темы](../Темы/Data_Structures.md#p-a468d09b066d) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Lists/ds_list_replace.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Lists/ds_list_replace.htm)

## ds_list_set

`ds_list_set(id, pos, [...])` → `Undefined`

**Статус** — Pure=`false`.

Эта функция может использоваться для установки ранее добавленной записи списка. Эта функция аналогична функции использования ДС-доступа для настройки/создания списка.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `id` | `Id.DsList` | Обязательный | Идентификатор списка, к которому следует добавить. |
| `pos` | `Real` | Обязательный | Место в списке, которое нужно установить. |
| `...` | `ArgumentIdentity` | Повторяемый | Значение, которое нужно установить в списке. |

Подсказка имён компилятора — `ds_list_set(id,pos,value)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to set a previously added list entry. This function is the same as using the DS list accessor to set/create a list item.

`id` — The id of the list to add to.

`pos` — The position within the list to set.

`...` — The value to set in the list.

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ, если вводимая позиция выходит за рамки списка (т.е. вы устанавливаете список позиции 20, но в нынешнем списке только 10 позиций), тогда список будет заполнен в заданную позицию и каждая запись будет установлена на 0.
- Вы даете список ID (как вы вернулись, когда создали список) и место в списке для установки, а также значение для его установки.

[Карточка темы](../Темы/Data_Structures.md#p-518888b00cf0) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Lists/ds_list_set.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Lists/ds_list_set.htm)

## ds_list_shuffle

`ds_list_shuffle(id)` → `Undefined`

**Статус** — Pure=`false`.

С помощью функции можно перетащить список, который перезагрузит все значения компонентов в случайные позиции из тех, в которые они были изначально добавлены в список.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `id` | `Id.DsList` | Обязательный | Идентификатор списка, чтобы перемешать. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can shuffle a list, which will re-order all the component values into random positions from those in which they were originally added to the list.

`id` — The id of the list to shuffle.

</details>

**Особенности применения**

- Эта функция переталкивает элементы в одни и те же позиции каждый раз, когда игра запускается снова из-за того, что GameMaker генерирует один и тот же первоначальный случайный семечко каждый раз, чтобы сделать отладочный код намного легче. Чтобы избежать использования этого поведения, использование случайности в начале игры.

[Карточка темы](../Темы/Data_Structures.md#p-38d3b0c95751) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Lists/ds_list_shuffle.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Lists/ds_list_shuffle.htm)

## ds_list_size

`ds_list_size(id)` → `Real`

**Статус** — Pure=`true`.

Эта функция будет включать в список «размер», т.е. количество добавленных в него позиций.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `id` | `Id.DsList` | Обязательный | Идентификатор структуры данных для проверки. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will return the "size" of the list, i.e.: the number of items that have been added into it.

`id` — The id of the data structure to check.

</details>

[Карточка темы](../Темы/Data_Structures.md#p-f71ca0fba26e) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Lists/ds_list_size.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Lists/ds_list_size.htm)

## ds_list_sort

`ds_list_sort(id, ascend)` → `Undefined`

**Статус** — Pure=`false`.

С помощью функции можно сортировать все значения в списке, либо в порядке восхождения, либо в порядке нисхода. Если список содержит строки, они будут сортироваться в алфавитном порядке на основе английского алфавита 26 букв.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `id` | `Id.DsList` | Обязательный | Идентификатор списка, чтобы сортировать. |
| `ascend` | `Bool` | Обязательный | Следует ли повысить значения (true) или снизить (false) порядок. |

Подсказка имён компилятора — `ds_list_sort(id,ascending)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can sort all the values within a list, either in ascending or descending order. If the list contains strings, these will be sorted alphabetically, based on the English 26 letter alphabet.

`id` — The id of the list to sort.

`ascend` — Whether the values should be ascending (true) or descending (false) order.

</details>

[Карточка темы](../Темы/Data_Structures.md#p-ca1c64968f10) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Lists/ds_list_sort.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Lists/ds_list_sort.htm)

## ds_list_write

`ds_list_write(id)` → `String`

**Статус** — Pure=`true`.

Эта функция возвращает строку, которая затем может быть сохранена или перенесена на другую структуру данных с помощью функции ds_list_read().

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `id` | `Id.DsList` | Обязательный | Идентификатор структуры данных для записи. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function returns a string which can then be stored or transferred to another data structure using the ds_list_read() function.

`id` — The id of the data structure to write.

</details>

**Особенности применения**

- Возвращенная строка - это не считываемая с человека нить, а скорее свалка содержимого структуры данных.

[Карточка темы](../Темы/Data_Structures.md#p-7a9675909676) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Lists/ds_list_write.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Lists/ds_list_write.htm)

## ds_map_add

`ds_map_add(id, key, val)` → `Bool`

**Статус** — Pure=`false`.

Эта функция должна использоваться для добавления наборов пар ключей/значений в указанную карту DS.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `id` | `Id.DsMap` | Обязательный | Идентификатор карты, к которому нужно добавить. |
| `key` | `Any` | Обязательный | Ключ к ценности. |
| `val` | `ArgumentIdentity` | Обязательный | Ценность, которую нужно добавить к карте. |

Подсказка имён компилятора — `ds_map_add(id,key,value)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function should be used to add sets of key/value pairs into the specified DS map.

`id` — The id of the map to add to.

`key` — The key of the value to add.

`val` — The value to add to the map.

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ В отличие от других структур данных в GameMaker году, этот ключ не пойдёт к началу (но не к концу) карты DS, а скорее просто войдет в карту DS где-то.
- Вы можете проверить эту функцию на предмет того, была ли она успешной или нет (он вернется true по успешности или false по другим причинам), поскольку она может не сработать, если в карте DS уже имеется тот же ключ или вы указываете несуществующую карту DS как идентификатор карты для добавления.
- Ключи и значения, которые вы предлагаете, могут состоять из любого сочетания типов данных, поэтому все следующие - и более - приемлемы (хотя на практике вы чаще всего используете строки для ключа):
- Вы также можете добавить к карте с помощью абонента?», как показано ниже, однако это операция ds_map_set и будет успешно обновлять существующие ключи, в отличие от дополнительной функции.

[Карточка темы](../Темы/Data_Structures.md#p-3719398c2893) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Maps/ds_map_add.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Maps/ds_map_add.htm)

## ds_map_add_list

`ds_map_add_list(id, key, value)` → `Undefined`

**Статус** — Pure=`false`.

С помощью функции можно присвоить список DS (ранее созданный) к ключу в данной карте DS, что позволит правильно кодировать карту, содержащую этот список, в строки JSON с json_encode().

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `id` | `Id.DsMap` | Обязательный | Идентификатор карты, которую нужно использовать. |
| `key` | `Any` | Обязательный | Ключ к добавленному списку. |
| `value` | `Id.DsList` | Обязательный | Идентификатор списка, который нужно добавить. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can assign a (previously created) DS list to a key within the given DS map, allowing for the correct encoding of the map containing the list into a JSON string with json_encode().

`id` — The id of the map to use.

`key` — The key for the added list.

`value` — The id of the list to add.

</details>

**Особенности применения**

- Эта функция предназначена для создания совместимых с JSON карт, которые вы затем кодируете с использованием json_encode и должны использоваться только в сочетании с этой функцией.

[Карточка темы](../Темы/Data_Structures.md#p-64ec27913c0c) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Maps/ds_map_add_list.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Maps/ds_map_add_list.htm)

## ds_map_add_map

`ds_map_add_map(id, key, value)` → `Undefined`

**Статус** — Pure=`false`.

С помощью функции можно присвоить (ранее созданную) карту DS ключу в данной карте DS, что позволит правильно кодировать карту, содержащую карту, в строки JSON с json_encode().

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `id` | `Id.DsMap` | Обязательный | Идентификатор карты, которую нужно использовать. |
| `key` | `Any` | Обязательный | Ключ к добавленной карте. |
| `value` | `Id.DsMap` | Обязательный | Идентификатор карты, который нужно добавить. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can assign a (previously created) DS map to a key within the given DS map, allowing for the correct encoding of the map containing the map into a JSON string with json_encode().

`id` — The id of the map to use.

`key` — The key for the added map.

`value` — The id of the map to add.

</details>

**Особенности применения**

- Эта функция предназначена для создания совместимых с JSON карт, которые вы затем кодируете с использованием json_encode и должны использоваться только в сочетании с этой функцией.

[Карточка темы](../Темы/Data_Structures.md#p-a6241eb4cd5b) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Maps/ds_map_add_map.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Maps/ds_map_add_map.htm)

## ds_map_clear

`ds_map_clear(id)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция позволит очистить указанную карту DS от всех пар ключей/значений.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `id` | `Id.DsMap` | Обязательный | Идентификатор структуры данных, чтобы очистить. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will clear the given DS map of all key/value pairs.

`id` — The id of the data structure to clear.

</details>

[Карточка темы](../Темы/Data_Structures.md#p-9a46207e21c5) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Maps/ds_map_clear.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Maps/ds_map_clear.htm)

## ds_map_copy

`ds_map_copy(destination, source)` → `Undefined`

**Статус** — Pure=`false`.

Вы можете использовать эту функцию, чтобы скопировать содержимое одной карты в другую, которую вы ранее создали с использованием ds_map_create(). Если карта DS, которую копируют, не пуста, то эта функция очистит ее перед копированием. Первоначальная карта DS остается неизменной в этом процессе.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `destination` | `Id.DsMap` | Обязательный | Идентификатор карты, которую вы копируете |
| `source` | `Id.DsMap` | Обязательный | Идентификатор карты, которую вы копируете |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

You can use this function to copy the contents of one map into another one that you have previously created using ds_map_create(). If the DS map that is being copied to is not empty, then this function will clear it first before copying. The original DS map remains unchanged by this process.

`destination` — The id of the map you are copying to

`source` — The id of the map you are copying from

</details>

[Карточка темы](../Темы/Data_Structures.md#p-207cd73e44e4) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Maps/ds_map_copy.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Maps/ds_map_copy.htm)

## ds_map_create

`ds_map_create()` → `Id.DsMap`

**Статус** — Pure=`false`.

Эта функция используется для создания новой, пустой карты DS и возвращает свой идентификатор, который затем используется для доступа к структуре данных во всех других функциях карты DS.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function is used to create a new, empty, DS map and will return its id which is then used to access the data structure in all other DS map functions.

</details>

[Карточка темы](../Темы/Data_Structures.md#p-50cd697667a5) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Maps/ds_map_create.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Maps/ds_map_create.htm)

## ds_map_delete

`ds_map_delete(id, key)` → `Undefined`

**Статус** — Pure=`false`.

С помощью функции можно удалить любой ключ (и его соответствующее значение) из данной карты DS.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `id` | `Id.DsMap` | Обязательный | Идентификатор карты, чтобы измениться. |
| `key` | `Any` | Обязательный | Ключ (вместе с его соответствующим значением) исключить. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can remove any given key (and its corresponding value) from the given DS map.

`id` — The id of the map to change.

`key` — The key (along with its associated value) to delete.

</details>

[Карточка темы](../Темы/Data_Structures.md#p-9ce82ea52365) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Maps/ds_map_delete.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Maps/ds_map_delete.htm)

## ds_map_destroy

`ds_map_destroy(id)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция уничтожает полученную карту DS, освобождая память, которую она использует.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `id` | `Id.DsMap` | Обязательный | Идентификатор карты, которую нужно уничтожить. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function destroys the given DS map, freeing the memory it is using.

`id` — The id of the map to destroy.

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ Уничтожение карты позволит устранить ссылки на любые структуры данных, хранящиеся на карте, что вызывает утечку памяти, поэтому вам нужно пройти через карту и уничтожить все элементы структуры данных вручную, прежде чем уничтожить ее, чтобы предотвратить это. Единственное время, когда это не требуется, это когда вы помечаете какие-либо элементы в карте как список DS или как другую карту DS, в этом случае эти элементы будут уничтожены и их память также автоматически очищаются.
- Вы должны всегда устанавливать переменную, которая держала идентификатор структуры данных в -1 после вызова этой функции, поскольку идентификаторы рециркулируются и переменная может непреднамеренно удерживать активный ресурс, когда содержащийся индекс в конечном счете повторно используется. См. Useage Notes под идентификаторами на типах данных для дополнительной информации.
- Карты DS занимают место в памяти, которое выделяется им, когда они создаются.

[Карточка темы](../Темы/Data_Structures.md#p-2a8a9cde0633) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Maps/ds_map_destroy.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Maps/ds_map_destroy.htm)

## ds_map_empty

`ds_map_empty(id)` → `Bool`

**Статус** — Pure=`true`.

Эта функция будет возвращена false, если в указанной (ранее созданной) карте DS содержатся пары ключей/значений, или true, если нет.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `id` | `Id.DsMap` | Обязательный | Идентификатор структуры данных для проверки. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will return false if the specified (previously created) DS map contains any key/value pairs, or true if it does not.

`id` — The id of the data structure to check.

</details>

[Карточка темы](../Темы/Data_Structures.md#p-341ca5fb513d) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Maps/ds_map_empty.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Maps/ds_map_empty.htm)

## ds_map_exists

`ds_map_exists(id, key)` → `Bool`

**Статус** — Pure=`true`.

Эта функция будет возвращена true, если указанный ключ существует на (ранее созданной) карте DS, или false, если нет.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `id` | `Id.DsMap` | Обязательный | индивиду структуры данных для проверки |
| `key` | `Any` | Обязательный | ключ для проверки |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will return true if the specified key exists in the (previously created) DS map, or false if it doesn't.

`id` — the id of the data structure to check

`key` — the key to check for

</details>

[Карточка темы](../Темы/Data_Structures.md#p-4b8d4783a01a) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Maps/ds_map_exists.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Maps/ds_map_exists.htm)

## ds_map_find_first

`ds_map_find_first(id)` → `Any`

**Статус** — Pure=`true`.

Эта функция возвращает первый ключ, хранящийся на данной карте DS.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `id` | `Id.DsMap` | Обязательный | Идентификатор карты, которую нужно использовать. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function returns the first key stored in the given DS map.

`id` — The id of the map to use.

</details>

**Особенности применения**

- Обратите внимание, что эта функция возвратит undefined, если карта DS пуста.

[Карточка темы](../Темы/Data_Structures.md#p-1c64ec99d757) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Maps/ds_map_find_first.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Maps/ds_map_find_first.htm)

## ds_map_find_last

`ds_map_find_last(id)` → `Any`

**Статус** — Pure=`true`.

Эта функция возвращает последний ключ, хранящийся на данной карте DS.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `id` | `Id.DsMap` | Обязательный | Идентификатор карты, которую нужно использовать. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function returns the last key stored in the given DS map.

`id` — The id of the map to use.

</details>

**Особенности применения**

- Обратите внимание, что эта функция возвратит undefined, если карта DS пуста.

[Карточка темы](../Темы/Data_Structures.md#p-4250c002d671) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Maps/ds_map_find_last.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Maps/ds_map_find_last.htm)

## ds_map_find_next

`ds_map_find_next(id, key)` → `Any`

**Статус** — Pure=`true`.

Эта функция возвращает следующий ключ, хранящийся на карте DS после того, который указан в функции.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `id` | `Id.DsMap` | Обязательный | Идентификатор карты, которую нужно использовать. |
| `key` | `Any` | Обязательный | Ключ к следующей. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function returns the next key stored in the DS map after the one specified in the function.

`id` — The id of the map to use.

`key` — The key to find the next one to.

</details>

**Особенности применения**

- Это может быть полезным, если вам придется итерировать карту DS, чтобы найти что-то, но этого следует избегать, по возможности, так медленно.

[Карточка темы](../Темы/Data_Structures.md#p-4fe976c53724) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Maps/ds_map_find_next.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Maps/ds_map_find_next.htm)

## ds_map_find_previous

`ds_map_find_previous(id, key)` → `Any`

**Статус** — Pure=`true`.

Эта функция возвращает предыдущий ключ, записанный на карте DS, до того, как он указан в функции.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `id` | `Id.DsMap` | Обязательный | Идентификатор карты, которую нужно использовать. |
| `key` | `Any` | Обязательный | Ключ к тому, чтобы найти предыдущего. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function returns the previous key stored in the DS map before the one specified in the function.

`id` — The id of the map to use.

`key` — The key to find the previous one to.

</details>

**Особенности применения**

- Это может быть полезным, если вам придется итерировать карту DS, чтобы найти что-то, но этого следует избегать, по возможности, так медленно.

[Карточка темы](../Темы/Data_Structures.md#p-be2828cec9e1) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Maps/ds_map_find_previous.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Maps/ds_map_find_previous.htm)

## ds_map_find_value

`ds_map_find_value(id, key)` → `ArgumentIdentity`

**Статус** — Pure=`true`.

С помощью функции можно получить значение из указанного ключа.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `id` | `Id.DsMap` | Обязательный | Идентификатор карты, которую нужно использовать. |
| `key` | `Any` | Обязательный | Ключ, который нужно найти. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can get the value from a specified key.

`id` — The id of the map to use.

`key` — The key to find.

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ Если такого ключа не существует, функция возвращает undefined. Вы всегда должны проверить это с помощью функции is_undefined ().

[Карточка темы](../Темы/Data_Structures.md#p-78119a1e3be9) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Maps/ds_map_find_value.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Maps/ds_map_find_value.htm)

## ds_map_is_list

`ds_map_is_list(id, key)` → `Bool`

**Статус** — Pure=`true`.

С помощью функции можно проверить, хранится ли список DS в данном ключе карты.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `id` | `Id.DsMap` | Обязательный | Идентификатор карты сержанта. |
| `key` | `Any` | Обязательный | Ключ, который нужно проверить. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can check to see if a DS list is stored in the given map key.

`id` — The id of the DS map to use.

`key` — The key to check.

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ Это позволит выявить только списки, которые были добавлены с использованием функции ds_map_add_list.

[Карточка темы](../Темы/Data_Structures.md#p-089b898f8c01) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Maps/ds_map_is_list.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Maps/ds_map_is_list.htm)

## ds_map_is_map

`ds_map_is_map(id, key)` → `Bool`

**Статус** — Pure=`true`.

С помощью функции можно проверить, хранится ли карта DS в данном ключе карты.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `id` | `Id.DsMap` | Обязательный | Идентификатор карты сержанта. |
| `key` | `Any` | Обязательный | Ключ, который нужно заменить. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can check to see if a DS map is stored in the given map key.

`id` — The id of the DS map to use.

`key` — The key to replace.

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ Это позволит обнаружить только карты, которые были добавлены с использованием функции ds_map_add_map.

[Карточка темы](../Темы/Data_Structures.md#p-5595c5e5e1f3) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Maps/ds_map_is_map.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Maps/ds_map_is_map.htm)

## ds_map_keys_to_array

`ds_map_keys_to_array(id, [array])` → `Array[Any]`

**Статус** — Pure=`true`.

С помощью функции можно получить все ключи, которые содержит карта DS.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `id` | `Id.DsMap` | Обязательный | Идентификатор карты, которую нужно использовать. |
| `array` | `Array` | Необязательный | Интервал для добавления ключей от карты DS. |

Подсказка имён компилятора — `ds_map_keys_to_array(id,array*,...)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can retrieve all of the keys that a DS map contains.

`id` — The id of the map to use.

`array` — The array to append the DS map keys to.

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ Порядок изменения имен, возвращенных в массив, не гарантирован и может не соответствовать порядку, в котором ключи были добавлены к карте DS. Поэтому вы не должны полагаться на порядок возврата имен.
- Вы поставляете DS ID для получения ключей из (по возврату на ds_map_create), и функция возвращает массив, где каждый вход в массив является ключом от DS карты.

[Карточка темы](../Темы/Data_Structures.md#p-6f00977506d5) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Maps/ds_map_keys_to_array.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Maps/ds_map_keys_to_array.htm)

## ds_map_read

`ds_map_read(id, str, [legacy (optional)])` → `Undefined`

**Статус** — Pure=`false`.

Эта функция будет использовать строку, которая ранее была создана функцией ds_map_write(), и затем прочесть ее в ранее созданную DS карту. Если карта, в которую считывается строчка, содержит пары ключей/значений, они будут очищены до восстановления сохранённой карты.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `id` | `Id.DsMap` | Обязательный | Идентификатор структуры данных, чтобы прочитать строки |
| `str` | `String` | Обязательный | Строка, которую нужно читать |
| `legacy (optional)` | `Bool` | Необязательный | Могут быть либо true, либо false, либо полностью опущены. |

Подсказка имён компилятора — `ds_map_read(id,str,...)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will take a string that has previously been created by the function ds_map_write() and then read it into a previously created DS map. If the map that the string is being read into contains any key/value pairs, these will be cleared first before the saved map is reconstructed.

`id` — The id of the data structure to read the string into

`str` — The string to read

`legacy (optional)` — Can be either true or false or omitted completely.

</details>

**Особенности применения**

- Формат Записи Фундаментальный формат, написанный этой функцией, несколько раз менялся: если указанная строка DS была написана GameMaker: Studio 1.2.x suntime (или старше), вы должны указать факультативное наследие аргументации, установив его до true, поскольку формат строки изменился после этого. GameMaker: Studio 2.3.1 ввела другое изменение формата.

[Карточка темы](../Темы/Data_Structures.md#p-b6676baf3aad) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Maps/ds_map_read.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Maps/ds_map_read.htm)

## ds_map_replace

`ds_map_replace(id, key, val)` → `Bool`

**Статус** — Pure=`false`.

С помощью функции можно изменить значение данного ключа на данной карте. Если данный ключ не существует, то он будет создан для вас, и если это произойдет, то текущее значение будет заменено новым значением.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `id` | `Id.DsMap` | Обязательный | Идентификатор карты, чтобы измениться. |
| `key` | `Any` | Обязательный | Ключ с ценностью, которую следует заменить новой |
| `val` | `ArgumentIdentity` | Обязательный | Новое значение для замены указанного значения на |

Подсказка имён компилятора — `ds_map_replace(id,key,value)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can change the value for the given key in the given DS map. If the given key does not exist then it will be created for you, and if it does then the current value will be replaced with the new value.

`id` — The id of the map to change.

`key` — The key with the value that should be replaced by the new one

`val` — The new value to replace the given value with

</details>

[Карточка темы](../Темы/Data_Structures.md#p-392a3c65d77b) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Maps/ds_map_replace.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Maps/ds_map_replace.htm)

## ds_map_replace_list

`ds_map_replace_list(id, key, value)` → `Undefined`

**Статус** — Pure=`false`.

С помощью функции можно заменить список DS, который был записан в данном ключе, другим списком, который был создан ранее. Эта функция предназначена для создания совместимых с JSON карт, которые вы затем кодируете с использованием json_encode() и должны использоваться только в сочетании с этой функцией.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `id` | `Id.DsMap` | Обязательный | Идентификатор карты, которую нужно использовать. |
| `key` | `Any` | Обязательный | Ключ, который нужно заменить. |
| `value` | `Id.DsList` | Обязательный | Идентификатор списка DS, который должен использоваться для замены того, который ранее хранился в данном ключе. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can replace a DS list that has been stored in the given "key" with another list that has been created previously. This function is designed for creating JSON-compatible maps which you would then encode using json_encode() and should only be used in conjunction with that functionality.

`id` — The id of the map to use.

`key` — The key to replace.

`value` — The id of the DS list to use to replace the one previously stored in the given key.

</details>

**Особенности применения**

- Эта функция предназначена для создания совместимых с JSON карт, которые вы затем кодируете с использованием json_encode и должны использоваться только в сочетании с этой функцией.

[Карточка темы](../Темы/Data_Structures.md#p-46a829026c3d) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Maps/ds_map_replace_list.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Maps/ds_map_replace_list.htm)

## ds_map_replace_map

`ds_map_replace_map(id, key, value)` → `Undefined`

**Статус** — Pure=`false`.

С помощью функции можно заменить DS Карту, которая была сохранена в данном ключе, другой картой, которая была создана ранее. Эта функция предназначена для создания совместимых с JSON карт, которые вы затем кодируете с использованием json_encode() и должны использоваться только в сочетании с этой функцией.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `id` | `Id.DsMap` | Обязательный | Идентификатор карты сержанта. |
| `key` | `Any` | Обязательный | Ключ, который нужно заменить. |
| `value` | `Id.DsMap` | Обязательный | Идентификатор карты DS, который будет использоваться для замены того, что ранее хранилось в данном ключе. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can replace a DS Map that has been stored in the given "key" with another map that has been created previously. This function is designed for creating JSON-compatible maps which you would then encode using json_encode() and should only be used in conjunction with that functionality.

`id` — The id of the DS map to use.

`key` — The key to replace.

`value` — The id of the DS map to use to replace the one previously stored in the given key.

</details>

**Особенности применения**

- Эта функция предназначена для создания совместимых с JSON карт, которые вы затем кодируете с использованием json_encode и должны использоваться только в сочетании с этой функцией.

[Карточка темы](../Темы/Data_Structures.md#p-52c6c526d08c) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Maps/ds_map_replace_map.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Maps/ds_map_replace_map.htm)

## ds_map_secure_load

`ds_map_secure_load(filename)` → `Id.DsMap`

**Статус** — Pure=`false`.

Эта функция загрузит DS карту, которая была сохранена ранее с помощью DS map_secure_save(), из данного файла.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `filename` | `String` | Обязательный | Название файла для загрузки данных карты. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will load a DS map, saved previously using DS map_secure_save(), from the given file.

`filename` — The name of the file to load the map data from.

</details>

**Особенности применения**

- Одна из особенностей защищенного сохраненного файла заключается в том, что он заперт в устройстве, на котором он был создан, так что вы не можете погрузить файл, сохраненный на одном устройстве, в проект, работающий на другом устройстве.
- При загрузке функция возвращает идентификатор карты DS, который был создан на основе загруженных данных.

[Карточка темы](../Темы/Data_Structures.md#p-2013deb33b5d) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Maps/ds_map_secure_load.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Maps/ds_map_secure_load.htm)

## ds_map_secure_load_buffer

`ds_map_secure_load_buffer(buffer)` → `Id.DsMap`

**Статус** — Pure=`false`.

Эта функция загрузит защищенную карту DS, написанную ранее с помощью DS map_secure_save_buffer(), из данного буфера.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `buffer` | `Id.Buffer` | Обязательный | ID буфера для загрузки данных карты. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will load a secure saved DS map, written previously using DS map_secure_save_buffer(), from the given buffer.

`buffer` — The buffer ID of the buffer to load the map data from.

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ Эта функция не поддерживается на HTML5.
- Вы, должно быть, предварительно загрузили буфер в память (использовав buffer_load) и затем перешли на эту функцию, вернут карту DS, на которой находится содержимое буфера.

[Карточка темы](../Темы/Data_Structures.md#p-8ffee1b6e6ff) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Maps/ds_map_secure_load_buffer.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Maps/ds_map_secure_load_buffer.htm)

## ds_map_secure_save

`ds_map_secure_save(map, filename)` → `Bool`

**Статус** — Pure=`false`.

Эта функция сохранит содержимое данной карты DS в файле, который связан с устройством, которое было создано (означает, что его нельзя прочитать, если он будет передан на другое устройство).

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `map` | `Id.DsMap` | Обязательный | Идентификатор структуры данных, которую следует использовать |
| `filename` | `String` | Обязательный | Название файла для сохранения карты |

Подсказка имён компилятора — `ds_map_secure_save(id, filename)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will save the contents of the given DS map to a file that is linked to the device it was created on (meaning it can't be read if transferred to any other device).

`map` — The id of the data structure to use

`filename` — The name of the file to save the map to

</details>

**Особенности применения**

- Одна из особенностей защищенного сохраненного файла заключается в том, что он заперт в устройстве, на котором он был создан, так что вы не можете погрузить файл, сохраненный на одном устройстве, в проект, работающий на другом устройстве.
- Сам файл может иметь практически любое расширение (например, *.dat, *.json, *.bin, ...) и будет запутан и храниться на локальном хранилище на целевой платформе.

[Карточка темы](../Темы/Data_Structures.md#p-64a11351d3fa) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Maps/ds_map_secure_save.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Maps/ds_map_secure_save.htm)

## ds_map_secure_save_buffer

`ds_map_secure_save_buffer(id, buffer)` → `Real`

**Статус** — Pure=`false`.

Эта функция сохранит ранее созданную карту DS в буфер.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `id` | `Id.DsMap` | Обязательный | Идентификационный номер карты. |
| `buffer` | `Id.Buffer` | Обязательный | Идентификационный номер буфера. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will save a previously created DS map to a buffer.

`id` — The DS map ID value.

`buffer` — The buffer ID value.

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ Эта функция не поддерживается на HTML5.
- Вы подаете идентификатор карты ДС (как возвращено функцией ds_map_create) и буфер для записи (как возвращено функцией buffer_create).

[Карточка темы](../Темы/Data_Structures.md#p-179d6495453e) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Maps/ds_map_secure_save_buffer.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Maps/ds_map_secure_save_buffer.htm)

## ds_map_set

`ds_map_set(id, key, value)` → `Undefined`

**Статус** — Pure=`false`.

С помощью функции можно установить значение ключа в данной карте DS. Эта функция аналогична использованию DS-доступа для настройки/создания пары ключей/значений карты.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `id` | `Id.DsMap` | Обязательный | Идентификатор карты, которую нужно использовать. |
| `key` | `Any` | Обязательный | Ключ к установке. |
| `value` | `ArgumentIdentity` | Обязательный | Значение для установления ключа. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can set the value of a key within a given DS map. This function is the same as using the DS map accessor to set/create a map key/value pair.

`id` — The id of the map to use.

`key` — The key to set.

`value` — The value to set the key to.

</details>

**Особенности применения**

- Ключ не ограничивается нитками и может быть любого типа, включая struct.
- ПРИМЕЧАНИЕ Эта функция аналогична функции, используемой для установки/создания пары ключей/значений карты с помощью ДС.
- Вы поставляете значение DS Map (в ответ на функцию ds_map_create), затем отдаёте ключ, который вы хотите установить, и значение, чтобы установить его.
- Вы также можете установить значение на карте с помощью провайдера?», как показано ниже:
- Поскольку функция ничего не возвращает, вы можете использовать функцию ds_map_replace для проверки того, было ли заменено ключевое значение или создан новый ключ.

[Карточка темы](../Темы/Data_Structures.md#p-4929b7d0eaed) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Maps/ds_map_set.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Maps/ds_map_set.htm)

## ds_map_size

`ds_map_size(id)` → `Real`

**Статус** — Pure=`true`.

С помощью функции можно найти, сколько пар ключей/значений содержит карта DS.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `id` | `Id.DsMap` | Обязательный | Идентификатор структуры данных для проверки. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can find how many key/value pairs the given DS map contains.

`id` — The id of the data structure to check.

</details>

[Карточка темы](../Темы/Data_Structures.md#p-c5ed5556ff8a) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Maps/ds_map_size.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Maps/ds_map_size.htm)

## ds_map_values_to_array

`ds_map_values_to_array(id, [array])` → `Array[Any]`

**Статус** — Pure=`true`.

С помощью функции можно получить все значения, которые карта ДС содержит для каждого ключа на карте. Обратите внимание, что функция будет изменять массив, поставляемый напрямую, но также возвращает ссылку на него (или ссылку на новый массив, если он не представлен).

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `id` | `Id.DsMap` | Обязательный | Идентификатор карты, которую нужно использовать. |
| `array` | `Array` | Необязательный | Интервал для добавления значений карты DS. |

Подсказка имён компилятора — `ds_map_values_to_array(id,array*,...)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can retrieve all of the values that a DS map contains for each key in the map. Note that the function will modify the array supplied directly, but will also return a reference to it (or a reference to a new array if none is supplied).

`id` — The id of the map to use.

`array` — The array to append the DS map values to.

</details>

**Особенности применения**

- Вы поставляете ID карты DS для получения ключей из (как возвращено на ds_map_create()), и функция возвращает массив, где каждый вход в массив является значением из карты DS (например, если карта имеет 10 ключей, то будет возвращен набор из 10 позиций с каждой записью, соответствующей значению для ключа).

[Карточка темы](../Темы/Data_Structures.md#p-574814aa20d9) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Maps/ds_map_values_to_array.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Maps/ds_map_values_to_array.htm)

## ds_map_write

`ds_map_write(id)` → `String`

**Статус** — Pure=`true`.

Эта функция преобразует данные карты DS конкретной карты в формат строк, который затем может быть записан в файл *.ini или *.txt для легкого хранения. Затем эта строка может быть вновь зачитана в новую карту DS с использованием ds_map_read().

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `id` | `Id.DsMap` | Обязательный | Идентификатор структуры данных, которую следует использовать |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will turn the DS map data of the specified map into string format which can then be written to an *.ini or a *.txt file for easy storage. This string can then be later read back into a new DS map using ds_map_read().

`id` — The id of the data structure to use

</details>

**Особенности применения**

- Возвращенная строка - это не считываемая с человека нить, а скорее свалка содержимого структуры данных.
- В рамках карты DS в струну будут храниться любые значения реального, стринга и дрейфа (включая массивы, встроенные в массивы), хотя структы не поддерживаются.

[Карточка темы](../Темы/Data_Structures.md#p-27794e708e7e) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Maps/ds_map_write.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Maps/ds_map_write.htm)

## ds_priority_add

`ds_priority_add(id, val, priority)` → `Undefined`

**Статус** — Pure=`false`.

С помощью функции можно добавить значение (либо число плавающей точки, либо строки) к очереди приоритета, в то же время присвоив ему приоритетное значение.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `id` | `Id.DsPriority` | Обязательный | Идентификатор очереди приоритетов, к которой нужно добавить. |
| `val` | `ArgumentIdentity` | Обязательный | Ценность, которую следует добавить к очереди приоритетов. |
| `priority` | `Real` | Обязательный | Приоритет ценности, которую следует добавить. |

Подсказка имён компилятора — `ds_priority_add(id,value,priority)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can add a value (either a real number or a string) to a priority queue, at the same time assigning it a priority value.

`id` — The id of the priority queue to add to.

`val` — The value to add to the priority queue.

`priority` — The priority of the value to add.

</details>

[Карточка темы](../Темы/Data_Structures.md#p-b0919d10d8de) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Priority_Queues/ds_priority_add.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Priority_Queues/ds_priority_add.htm)

## ds_priority_change_priority

`ds_priority_change_priority(id, val, priority)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция будет иметь определенное значение и изменит свой приоритет в рамках указанной очереди приоритетов.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `id` | `Id.DsPriority` | Обязательный | Идентификатор очереди приоритетов для изменения. |
| `val` | `Any` | Обязательный | Ценность изменения приоритета. |
| `priority` | `Real` | Обязательный | Новый приоритет ценности. |

Подсказка имён компилятора — `ds_priority_change_priority(id,value,priority)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will take a given value and change its priority within the referenced priority queue.

`id` — The id of the priority queue to change.

`val` — The value to change the priority of.

`priority` — The new priority of the value.

</details>

[Карточка темы](../Темы/Data_Structures.md#p-31e4c2843377) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Priority_Queues/ds_priority_change_priority.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Priority_Queues/ds_priority_change_priority.htm)

## ds_priority_clear

`ds_priority_clear(id)` → `Undefined`

**Статус** — Pure=`false`.

С помощью функции можно очистить все данные от данной структуры приоритетных очередей. Это не уничтожает структуру данных (для того, чтобы использовать ds_priority_destroy()), вы стираете только все данные из нее и возвращает пустую очертания приоритетов.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `id` | `Id.DsPriority` | Обязательный | Идентификатор структуры данных, чтобы очистить. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can clear all data from the given priority queue data structure. This does NOT destroy the data structure (for that you should use ds_priority_destroy()) it only wipes all data from it and returns an empty priority queue.

`id` — The id of the data structure to clear.

</details>

[Карточка темы](../Темы/Data_Structures.md#p-cf901fabd91c) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Priority_Queues/ds_priority_clear.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Priority_Queues/ds_priority_clear.htm)

## ds_priority_copy

`ds_priority_copy(destination, source)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция может использоваться для копирования содержания одной очереди приоритета в другую. Заметьте, что это не удаляет содержимого из первоначальной очереди приоритета и не разрушает оригинальную очереди приоритета.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `destination` | `Id.DsPriority` | Обязательный | Идентификатор очереди приоритетов, чтобы скопировать. |
| `source` | `Id.DsPriority` | Обязательный | Идентификатор очереди приоритетов, с которой можно скопировать. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to copy the contents of one priority queue into another. Note that this does NOT remove the contents from the original priority queue, nor does it destroy the original priority queue.

`destination` — The id of the priority queue to copy to.

`source` — The id of the priority queue to copy from.

</details>

[Карточка темы](../Темы/Data_Structures.md#p-4c00b9411429) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Priority_Queues/ds_priority_copy.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Priority_Queues/ds_priority_copy.htm)

## ds_priority_create

`ds_priority_create()` → `Id.DsPriority`

**Статус** — Pure=`false`.

Эта функция создаст новую структуру приоритетных данных и вернет значение индекса. Это значение должно храниться в переменной и использоваться во всех дополнительных функциях, связанных с очереди приоритетов.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will create a new priority queue data structure and return the index value. This value should be stored in a variable and used in all further function calls relating to the priority queue.

</details>

**Особенности применения**

- Это создаст новую очередь приоритетов и присвоит свой индексный идентификатор объекту переменной p_queue.

[Карточка темы](../Темы/Data_Structures.md#p-d2127e76e486) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Priority_Queues/ds_priority_create.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Priority_Queues/ds_priority_create.htm)

## ds_priority_delete_max

`ds_priority_delete_max(id)` → `ArgumentIdentity`

**Статус** — Pure=`false`.

Эта функция возвращает значение, имеющее наивысший приоритет в очереди, и затем удаляет значение (и приоритет) из структуры данных. Если несколько значений имеют один и тот же приоритет, то любой из них может быть возвращен в любом порядке, но все другие значения с таким же приоритетом будут по-прежнему находиться в очереди.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `id` | `Id.DsPriority` | Обязательный | Идентификатор очереди приоритетов для использования. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will return the value that has the highest priority in the queue and then remove the value (and priority) from the data structure. If more than one value has the same priority, then any one of them could be returned in any order, but all other values with the same priority will still be in the queue.

`id` — The id of the priority queue to use.

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ Если очередь приоритета пуста, эта функция возвращает 0.

[Карточка темы](../Темы/Data_Structures.md#p-fce464c138de) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Priority_Queues/ds_priority_delete_max.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Priority_Queues/ds_priority_delete_max.htm)

## ds_priority_delete_min

`ds_priority_delete_min(id)` → `ArgumentIdentity`

**Статус** — Pure=`false`.

Эта функция возвращает значение, имеющее наименьший приоритет в очереди, и затем удаляет значение (и приоритет) из структуры данных. Если несколько значений имеют один и тот же приоритет, то любой из них может быть возвращен в любом порядке, но все другие значения с одним и тем же приоритетом будут по-прежнему находиться в очереди.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `id` | `Id.DsPriority` | Обязательный | Идентификатор очереди приоритетов для использования. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will return the value that has the lowest priority in the queue and then remove the value (and priority) from the data structure. If more than one value has the same priority, then any one of them could be returned in any order, but all other values with the same priority will still be in the queue.

`id` — The id of the priority queue to use.

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ Если очередь приоритета пуста, эта функция возвращает 0.

[Карточка темы](../Темы/Data_Structures.md#p-7a546e0458a8) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Priority_Queues/ds_priority_delete_min.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Priority_Queues/ds_priority_delete_min.htm)

## ds_priority_delete_value

`ds_priority_delete_value(id, val)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция просто удалит данное значение вместе с его приоритетом из индексированной очереди приоритетов.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `id` | `Id.DsPriority` | Обязательный | Идентификатор очереди приоритетов для использования. |
| `val` | `Any` | Обязательный | Значение, которое следует удалить из очереди приоритета. |

Подсказка имён компилятора — `ds_priority_delete_value(id,value)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will simply delete the given value, along with its priority, from the indexed priority queue.

`id` — The id of the priority queue to use.

`val` — The value to delete from the priority queue.

</details>

[Карточка темы](../Темы/Data_Structures.md#p-46da347ae951) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Priority_Queues/ds_priority_delete_value.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Priority_Queues/ds_priority_delete_value.htm)

## ds_priority_destroy

`ds_priority_destroy(id)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция удалит из памяти выбранную приоритетную структуру данных, освободив ресурсы, которые она использовала, и удалив все значения, которые она содержала. Эта функция должна всегда использоваться, когда вы будете закончили использовать приоритетную очередь DS для предотвращения утечки памяти, которая может замедлить и разрушить вашу игру.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `id` | `Id.DsPriority` | Обязательный | Идентификатор структуры данных, которую нужно удалить. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will remove the given priority queue data structure from memory, freeing up the resources it was using and removing all values that it contained. This function should always be used when you are finished using the DS priority queue to prevent memory leaks that can slow down and crash your game.

`id` — The id of the data structure to remove.

</details>

**Особенности применения**

- Вы должны всегда устанавливать переменную, которая держала идентификатор структуры данных в -1 после вызова этой функции, поскольку идентификаторы рециркулируются и переменная может непреднамеренно удерживать активный ресурс, когда содержащийся индекс в конечном счете повторно используется. См. Useage Notes под идентификаторами на типах данных для дополнительной информации.

[Карточка темы](../Темы/Data_Structures.md#p-83bc6ac4e1cd) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Priority_Queues/ds_priority_destroy.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Priority_Queues/ds_priority_destroy.htm)

## ds_priority_empty

`ds_priority_empty(id)` → `Bool`

**Статус** — Pure=`true`.

С помощью функции можно проверить выбранную приоритетную очередь DS, чтобы узнать, пуста ли она (возвращение true) или нет (возвращение false).

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `id` | `Id.DsPriority` | Обязательный | Идентификатор структуры данных для проверки. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can check the given DS priority queue to see if it is empty (returns true) or not (returns false).

`id` — The id of the data structure to check.

</details>

[Карточка темы](../Темы/Data_Structures.md#p-cd31b71bc3ae) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Priority_Queues/ds_priority_empty.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Priority_Queues/ds_priority_empty.htm)

## ds_priority_find_max

`ds_priority_find_max(id)` → `ArgumentIdentity`

**Статус** — Pure=`true`.

С помощью функции можно найти значение, хранящееся в очереди приоритета с наивысшим приоритетом, и если более чем одно значение имеет один и тот же приоритет, то любое из них может быть возвращено в любом порядке. Однако, в отличие от ds_priority_delete_max(), эта функция не удалит значение из очереди.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `id` | `Id.DsPriority` | Обязательный | Идентификатор очереди приоритетов для использования. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can find the value stored in the priority queue with the highest priority, and if more than one value has the same priority then any one of them could be returned in any order. However, unlike ds_priority_delete_max(), this function will not remove the value from the queue.

`id` — The id of the priority queue to use.

</details>

**Особенности применения**

- Если приоритетная очередь пуста, эта функция возвратит undefined.

[Карточка темы](../Темы/Data_Structures.md#p-4096669ee998) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Priority_Queues/ds_priority_find_max.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Priority_Queues/ds_priority_find_max.htm)

## ds_priority_find_min

`ds_priority_find_min(id)` → `ArgumentIdentity`

**Статус** — Pure=`true`.

С помощью функции можно найти значение, хранящееся в очереди приоритета с наименьшим приоритетом, и если более чем одно значение имеет один и тот же приоритет, то любое из них может быть возвращено в любом порядке. Однако, в отличие от ds_priority_delete_min(), эта функция не будет удалять значение из очереди.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `id` | `Id.DsPriority` | Обязательный | Идентификатор очереди приоритетов для использования. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can find the value stored in the priority queue with the lowest priority, and if more than one value has the same priority then any one of them could be returned in any order. However, unlike ds_priority_delete_min(), this function will not remove the value from the queue.

`id` — The id of the priority queue to use.

</details>

**Особенности применения**

- Если приоритетная очередь пуста, эта функция возвратит undefined.

[Карточка темы](../Темы/Data_Structures.md#p-b29a229feecb) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Priority_Queues/ds_priority_find_min.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Priority_Queues/ds_priority_find_min.htm)

## ds_priority_find_priority

`ds_priority_find_priority(id, val)` → `Real`

**Статус** — Pure=`true`.

С помощью функции можно получить приоритет любой заданной величины. Если значение не существует в очереди приоритета, то undefined будет возвращен.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `id` | `Id.DsPriority` | Обязательный | Идентификатор очереди приоритетов для использования. |
| `val` | `Any` | Обязательный | Ценность, чтобы найти приоритет. |

Подсказка имён компилятора — `ds_priority_find_priority(id,value)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can retrieve the priority of any given value. If the value does not exist in the priority queue then undefined will be returned.

`id` — The id of the priority queue to use.

`val` — The value to find the priority of.

</details>

[Карточка темы](../Темы/Data_Structures.md#p-1e46c8cac756) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Priority_Queues/ds_priority_find_priority.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Priority_Queues/ds_priority_find_priority.htm)

## ds_priority_read

`ds_priority_read(id, str, [legacy (optional)])` → `Undefined`

**Статус** — Pure=`false`.

С помощью функции можно воссоздать сохранённую приоритетную очередь DS (которая ранее была написана как строка с использованием ds_priority_write(). Вы должны сначала создать новый приоритет DS для чтения строки, и если приоритет DS уже существует и в ней хранится информация, то это будет очищено до прочтения.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `id` | `Id.DsPriority` | Обязательный | Идентификатор структуры данных для записи. |
| `str` | `String` | Обязательный | Строка, от которой можно писать. |
| `legacy (optional)` | `Bool` | Необязательный | Могут быть либо true, либо false, либо полностью опущены. |

Подсказка имён компилятора — `ds_priority_read(id,str,...)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can recreate a saved DS priority queue (one that has previously been written as a string using ds_priority_write()). You must first create a new DS priority to read the string into, and if the DS priority already exists and has information stored in it, then this will be cleared before reading.

`id` — The id of the data structure to write.

`str` — The string to write from.

`legacy (optional)` — Can be either true or false or omitted completely.

</details>

**Особенности применения**

- Формат Записи Фундаментальный формат, написанный этой функцией, несколько раз менялся: если указанная строка DS была написана GameMaker: Studio 1.2.x suntime (или старше), вы должны указать факультативное наследие аргументации, установив его до true, поскольку формат строки изменился после этого. GameMaker: Studio 2.3.1 ввела другое изменение формата.

[Карточка темы](../Темы/Data_Structures.md#p-8173b4892c53) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Priority_Queues/ds_priority_read.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Priority_Queues/ds_priority_read.htm)

## ds_priority_size

`ds_priority_size(id)` → `Real`

**Статус** — Pure=`true`.

Эта функция позволит вернуть «размер» очереди приоритетов, т.е. число позиций, которые были в ней определены в качестве приоритетных.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `id` | `Id.DsPriority` | Обязательный | Идентификатор структуры данных для проверки. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will return the "size" of the priority queue, i.e.: the number of items that have been prioritized in it.

`id` — The id of the data structure to check.

</details>

[Карточка темы](../Темы/Data_Structures.md#p-f2e1e85a16d3) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Priority_Queues/ds_priority_size.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Priority_Queues/ds_priority_size.htm)

## ds_priority_write

`ds_priority_write(id)` → `String`

**Статус** — Pure=`true`.

Эта функция возвращает строку, которая затем может быть сохранена или перенесена на другую структуру данных с помощью функции ds_priority_read().

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `id` | `Id.DsPriority` | Обязательный | Идентификатор структуры данных для проверки. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function returns a string which can then be stored or transferred to another data structure using the ds_priority_read() function.

`id` — The id of the data structure to check.

</details>

**Особенности применения**

- Возвращенная строка - это не считываемая с человека нить, а скорее свалка содержимого структуры данных.

[Карточка темы](../Темы/Data_Structures.md#p-e1a27bcdf632) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Priority_Queues/ds_priority_write.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Priority_Queues/ds_priority_write.htm)

## ds_queue_clear

`ds_queue_clear(id)` → `Undefined`

**Статус** — Pure=`false`.

С помощью функции можно очистить все данные от данной структуры порядковых данных. Это не уничтожает структуру данных (для того, чтобы использовать ds_queue_destroy()), это только стирает все данные с нее и возвращает пустую очередь.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `id` | `Id.DsQueue` | Обязательный | Идентификатор структуры данных, чтобы очистить. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can clear all data from the given queue data structure. This does NOT destroy the data structure (for that you should use ds_queue_destroy()), it only wipes all data from it and returns an empty queue.

`id` — The id of the data structure to clear.

</details>

[Карточка темы](../Темы/Data_Structures.md#p-333dc6fc1c97) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Queues/ds_queue_clear.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Queues/ds_queue_clear.htm)

## ds_queue_copy

`ds_queue_copy(destination, source)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция может использоваться для копирования содержания одной очереди в другой. Обратите внимание, что это не удаляет содержимого из первоначальной очереди и не разрушает оригинальную очередь. При использовании этой функции скопируемая очередь должна быть создана ранее, и если она содержит какие-либо элементы до копии, то они будут устранены раньше (что означает, что эта информация будет утеряна).

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `destination` | `Id.DsQueue` | Обязательный | Идентификатор очереди. |
| `source` | `Id.DsQueue` | Обязательный | ОРИГИНАЛ, чтобы скопировать на ID. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to copy the contents of one queue into another. Note that this does NOT remove the contents from the original queue, nor does it destroy the original queue. When using this function the queue being copied to must have been previously created and if it contained any items before the copy, then these will be cleared first (meaning this information will be lost).

`destination` — The id of the NEW queue.

`source` — The ORIGINAL queue to copy to id.

</details>

[Карточка темы](../Темы/Data_Structures.md#p-1ab0f7a3736d) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Queues/ds_queue_copy.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Queues/ds_queue_copy.htm)

## ds_queue_create

`ds_queue_create()` → `Id.DsQueue`

**Статус** — Pure=`false`.

Эта функция позволит создать новую структуру данных в очереди и вернуть значение индекса.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will create a new queue data structure and return the index value.

</details>

**Особенности применения**

- Это создаст новую очередь и присвоит свой индексный идентификатор объекту переменной очереди.

[Карточка темы](../Темы/Data_Structures.md#p-34ce891ff759) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Queues/ds_queue_create.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Queues/ds_queue_create.htm)

## ds_queue_dequeue

`ds_queue_dequeue(id)` → `ArgumentIdentity`

**Статус** — Pure=`false`.

Эта функция отключает значение головы от очереди DS, удаляет его из очереди и возвращает значение, которое должно храниться в переменной. Если очередь пуста, то функция возвращает константу undefined, в противном случае она возвращает реальное или строки значение, содержащееся в очереди.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `id` | `Id.DsQueue` | Обязательный | Идентификатор очереди для отбраковки. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will dequeue the head value off of the DS queue, removing it from the queue and returning the value to be stored in a variable. If the queue is empty then the function will return the constant undefined, otherwise it will return the real or string value contained in the queue.

`id` — The id of the queue to dequeue from.

</details>

[Карточка темы](../Темы/Data_Structures.md#p-3431334078a3) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Queues/ds_queue_dequeue.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Queues/ds_queue_dequeue.htm)

## ds_queue_destroy

`ds_queue_destroy(id)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция удалит из памяти указанную структуру данных, освободив ресурсы, которые она использовала, и удалив все значения, которые она содержала. Эта функция должна всегда использоваться, когда вы будете закончили использовать DS очередь для предотвращения утечки памяти, которая может замедлить и разрушить вашу игру.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `id` | `Id.DsQueue` | Обязательный | Идентификатор структуры данных, которую нужно удалить. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will remove the given queue data structure from memory, freeing up the resources it was using and removing all values that it contained. This function should always be used when you are finished using the DS queue to prevent memory leaks that can slow down and crash your game.

`id` — The id of the data structure to remove.

</details>

**Особенности применения**

- Вы должны всегда устанавливать переменную, которая держала идентификатор структуры данных в -1 после вызова этой функции, поскольку идентификаторы рециркулируются и переменная может непреднамеренно удерживать активный ресурс, когда содержащийся индекс в конечном счете повторно используется. См. Useage Notes под идентификаторами на типах данных для дополнительной информации.

[Карточка темы](../Темы/Data_Structures.md#p-65a067a0e54a) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Queues/ds_queue_destroy.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Queues/ds_queue_destroy.htm)

## ds_queue_empty

`ds_queue_empty(id)` → `Bool`

**Статус** — Pure=`true`.

С помощью функции можно проверить указанную очередь DS, чтобы убедиться, что она пуста (возвращена true) или нет (обращается false).

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `id` | `Id.DsQueue` | Обязательный | Идентификатор структуры данных для проверки. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can check the given DS queue to see if it is empty (returns true) or not (returns false).

`id` — The id of the data structure to check.

</details>

[Карточка темы](../Темы/Data_Structures.md#p-ed5ebcda617c) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Queues/ds_queue_empty.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Queues/ds_queue_empty.htm)

## ds_queue_enqueue

`ds_queue_enqueue(id, [...])` → `Undefined`

**Статус** — Pure=`false`.

Эта функция добавляет значение (реальное или строки) на хвост очереди DS. Функция может принять еще 14 факультативных аргументов (сделав в общей сложности 15 возможных добавлений), что позволит вам последовательно добавлять несколько значений к хвосту очереди в одном вызове.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `id` | `Id.DsQueue` | Обязательный | Идентификатор очереди, к которому нужно добавить. |
| `...` | `ArgumentIdentity` | Повторяемый | Ценность, которую нужно добавить к очереди. |

Подсказка имён компилятора — `ds_queue_enqueue(id,value,...)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will add a value (real or string) onto the tail of the DS queue. The function can take a further 14 optional arguments (making a total of 15 possible additions), permitting you to add multiple values consecutively to the tail of the queue in a single call.

`id` — The id of the queue to add to.

`...` — The value to add to the queue.

</details>

[Карточка темы](../Темы/Data_Structures.md#p-bc5d582352a6) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Queues/ds_queue_enqueue.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Queues/ds_queue_enqueue.htm)

## ds_queue_head

`ds_queue_head(id)` → `ArgumentIdentity`

**Статус** — Pure=`true`.

Эта функция будет читать только первое значение очереди (что является "на голове"). Она не отключит значение, что означает, что оно все еще может быть снято в будущем этой функцией или ds_queue_dequeue(). Если очередь пуста, то функция возвращает константу undefined, в противном случае она возвратит реальное или строки значение, содержащееся в очереди.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `id` | `Id.DsQueue` | Обязательный | Идентификатор структуры данных, который следует читать. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will only read the first value of the queue (that which is "at the head"). It will not dequeue the value, meaning that it can still be read in the future by this function or the ds_queue_dequeue(). If the queue is empty then the function will return the constant undefined, otherwise it will return the real or string value contained in the queue.

`id` — The id of the data structure to read from.

</details>

[Карточка темы](../Темы/Data_Structures.md#p-e1a39e676b52) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Queues/ds_queue_head.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Queues/ds_queue_head.htm)

## ds_queue_read

`ds_queue_read(id, str, [legacy (optional)])` → `Undefined`

**Статус** — Pure=`false`.

С помощью функции можно воссоздать сохранённую очередь DS (которая ранее была написана как строка с использованием ds_queue_write(). Сначала вы должны создать новую очередь DS для чтения строки, и если очередь DS уже существует и в ней хранится информация, то она будет очищена до прочтения.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `id` | `Id.DsQueue` | Обязательный | Идентификатор структуры данных, по которому следует читать. |
| `str` | `String` | Обязательный | Строка, из которой можно читать. |
| `legacy (optional)` | `Bool` | Необязательный | Могут быть либо true, либо false, либо полностью опущены. |

Подсказка имён компилятора — `ds_queue_read(id,str,...)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can recreate a saved DS queue (one that has previously been written as a string using ds_queue_write()). You must first create a new DS queue to read the string into, and if the DS queue already exists and has information stored in it, then this will be cleared before reading.

`id` — The id of the data structure to read into.

`str` — The string to read from.

`legacy (optional)` — Can be either true or false or omitted completely.

</details>

**Особенности применения**

- Формат Записи Фундаментальный формат, написанный этой функцией, несколько раз менялся: если указанная строка DS была написана GameMaker: Studio 1.2.x suntime (или старше), вы должны указать факультативное наследие аргументации, установив его до true, поскольку формат строки изменился после этого. GameMaker: Studio 2.3.1 ввела другое изменение формата.

[Карточка темы](../Темы/Data_Structures.md#p-5e26544518d6) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Queues/ds_queue_read.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Queues/ds_queue_read.htm)

## ds_queue_size

`ds_queue_size(id)` → `Real`

**Статус** — Pure=`true`.

Эта функция будет возвращать "размер" очереди, т.е. количество позиций, которые были поставлены на нее в очереди.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `id` | `Id.DsQueue` | Обязательный | Идентификатор структуры данных для проверки. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will return the "size" of the queue, i.e.: the number of items that have been queued onto it.

`id` — The id of the data structure to check.

</details>

[Карточка темы](../Темы/Data_Structures.md#p-e1975d78186d) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Queues/ds_queue_size.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Queues/ds_queue_size.htm)

## ds_queue_tail

`ds_queue_tail(id)` → `ArgumentIdentity`

**Статус** — Pure=`true`.

Эта функция будет читаться только последнее значение очереди (что является "на хвосте").

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `id` | `Id.DsQueue` | Обязательный | Идентификатор структуры данных, который следует читать. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will only read the last value of the queue (that which is "at the tail"). It will not dequeue the value, meaning that it can still be read in the future by this function or by ds_queue_dequeue().

`id` — The id of the data structure to read from.

</details>

[Карточка темы](../Темы/Data_Structures.md#p-ebf3b5175781) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Queues/ds_queue_tail.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Queues/ds_queue_tail.htm)

## ds_queue_write

`ds_queue_write(id)` → `String`

**Статус** — Pure=`true`.

Эта функция возвращает строку, которая затем может быть сохранена или перенесена на другую структуру данных с помощью функции ds_queue_read().

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `id` | `Id.DsQueue` | Обязательный | Идентификатор структуры данных для записи. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function returns a string which can then be stored or transferred to another data structure using the ds_queue_read() function.

`id` — The id of the data structure to write.

</details>

**Особенности применения**

- Возвращенная строка - это не считываемая с человека нить, а скорее свалка содержимого структуры данных.

[Карточка темы](../Темы/Data_Structures.md#p-de3486a764d5) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Queues/ds_queue_write.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Queues/ds_queue_write.htm)

## ds_set_precision

`ds_set_precision(prec)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция устанавливает точность значений, которые должны использоваться для целей сопоставления функций структуры данных.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `prec` | `Real` | Обязательный | Точность (по умолчанию 0,0000001) |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function sets the precision value to be used by the data structure functions for comparing values.

`prec` — The precision value (default 0.0000001)

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ Эта точность используется во всех структурах данных, но не в других сопоставлениях в ГИМ!
- При сопоставлении значений, например при поиске на карте или сортировке списка, GameMaker должен решить, когда два значения равны.

[Карточка темы](../Темы/Data_Structures.md#p-cfc1fea26248) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/ds_set_precision.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/ds_set_precision.htm)

## ds_stack_clear

`ds_stack_clear(id)` → `Undefined`

**Статус** — Pure=`false`.

С помощью функции можно очистить все данные из данной структуры данных. Это не уничтожает структуру данных (для того, чтобы использовать ds_stack_destroy())), это только стирает все данные из нее и возвращает пустую стопку.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `id` | `Id.DsStack` | Обязательный | Идентификатор структуры данных, чтобы очистить. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can clear all data from the given stack data structure. This does NOT destroy the data structure (for that you should use ds_stack_destroy()) it only wipes all data from it and returns an empty stack.

`id` — The id of the data structure to clear.

</details>

[Карточка темы](../Темы/Data_Structures.md#p-7b527d8008dc) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Stacks/ds_stack_clear.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Stacks/ds_stack_clear.htm)

## ds_stack_copy

`ds_stack_copy(destination, source)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция может использоваться для копирования содержимого одной стопки в другую. Обратите внимание, что это не удаляет содержимого из оригинальной стопки и не уничтожает оригинальную стопку. При использовании этой функции скопируемая стопка должна быть создана ранее, и если она содержит какие-либо элементы до копирования, то они будут очищены раньше (что означает, что эта информация будет утеряна).

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `destination` | `Id.DsStack` | Обязательный | Идентификатор стопки Нью-Йорка. |
| `source` | `Id.DsStack` | Обязательный | Стопка Оригинала, чтобы скопировать на ID. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to copy the contents of one stack into another. Note that this does NOT remove the contents from the original stack, nor does it destroy the original stack. When using this function the stack being copied to must have been previously created and if it contained any items before the copy, then these will be cleared first (meaning this information will be lost).

`destination` — The id of the NEW stack.

`source` — The ORIGINAL stack to copy to id.

</details>

[Карточка темы](../Темы/Data_Structures.md#p-1837a970088a) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Stacks/ds_stack_copy.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Stacks/ds_stack_copy.htm)

## ds_stack_create

`ds_stack_create()` → `Id.DsStack`

**Статус** — Pure=`false`.

Эта функция создаст новую структуру данных о стопах и вернет значение индекса. Это значение должно храниться в переменной и использоваться во всех дополнительных функциях, связанных со стопами.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will create a new stack data structure and return the index value. This value should be stored in a variable and used in all further function calls relating to the stack.

</details>

**Особенности применения**

- Это создаст новую стопку и присвоит свой индексный идентификатор объекту переменной стопке.

[Карточка темы](../Темы/Data_Structures.md#p-e7ea87f58e42) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Stacks/ds_stack_create.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Stacks/ds_stack_create.htm)

## ds_stack_destroy

`ds_stack_destroy(id)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция удалит из памяти указанную структуру стоп-данных, освободив ресурсы, которые она использовала, и удалив все значения, которые она содержала. Эта функция должна всегда использоваться, когда вы будете закончили использовать стопку DS для предотвращения утечки памяти, которая может замедлить и разбить вашу игру.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `id` | `Id.DsStack` | Обязательный | Идентификатор структуры данных, которую нужно удалить. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will remove the given stack data structure from memory, freeing up the resources it was using and removing all values that it contained. This function should always be used when you are finished using the DS stack to prevent memory leaks that can slow down and crash your game.

`id` — The id of the data structure to remove.

</details>

**Особенности применения**

- Вы должны всегда устанавливать переменную, которая держала идентификатор структуры данных в -1 после вызова этой функции, поскольку идентификаторы рециркулируются и переменная может непреднамеренно удерживать активный ресурс, когда содержащийся индекс в конечном счете повторно используется. См. Useage Notes под идентификаторами на типах данных для дополнительной информации.

[Карточка темы](../Темы/Data_Structures.md#p-a0dfc4d07249) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Stacks/ds_stack_destroy.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Stacks/ds_stack_destroy.htm)

## ds_stack_empty

`ds_stack_empty(id)` → `Bool`

**Статус** — Pure=`true`.

С помощью функции можно проверить данный DS стопку, не пусто ли оно (возвращение true) или нет (возвращение false).

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `id` | `Id.DsStack` | Обязательный | Идентификатор структуры данных для проверки. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can check the given DS stack to see if it is empty (returns true) or not (returns false).

`id` — The id of the data structure to check.

</details>

[Карточка темы](../Темы/Data_Structures.md#p-c3a0304f6d5b) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Stacks/ds_stack_empty.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Stacks/ds_stack_empty.htm)

## ds_stack_pop

`ds_stack_pop(id)` → `ArgumentIdentity`

**Статус** — Pure=`false`.

Эта функция выпустит верхнее значение из стопки DS , удалив его из стопки и вернув значение, которое должно храниться в переменной. Если стопка пуста, то функция возвратит константу undefined, в противном случае она вернет реальное или строки значение, содержащееся в стопке.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `id` | `Id.DsStack` | Обязательный | Идентификатор структуры данных, из которого можно выйти. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will pop the top value off of the DS stack , removing it from the stack and returning the value to be stored in a variable. If the stack is empty then the function will return the constant undefined, otherwise it will return the real or string value contained in the stack.

`id` — The id of the data structure to pop from.

</details>

[Карточка темы](../Темы/Data_Structures.md#p-d2542fe40a90) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Stacks/ds_stack_pop.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Stacks/ds_stack_pop.htm)

## ds_stack_push

`ds_stack_push(id, ...)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция будет нажимать (добавить) значение, которое может быть любого типа данных, на верх стопки. Функция может принимать еще 14 факультативных аргументов (сделав в общей сложности 15 возможных добавлений), что позволит вам последовательно нажать несколько значений на стопку в одном вызове.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `id` | `Id.DsStack` | Обязательный | Идентификатор структуры данных, на которую нужно нажать. |
| `...` | `ArgumentIdentity` | Повторяемый | Значение, чтобы нажать на стопку. |

Подсказка имён компилятора — `ds_stack_push(id,value,...)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will push (add) a value, which can be of any data type, onto the top of the stack. The function can take a further 14 optional arguments (making a total of 15 possible additions), permitting you to push multiple values consecutively to the stack in a single call.

`id` — The id of the data structure to push onto.

`...` — The value to push onto the stack.

</details>

[Карточка темы](../Темы/Data_Structures.md#p-29471f715aac) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Stacks/ds_stack_push.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Stacks/ds_stack_push.htm)

## ds_stack_read

`ds_stack_read(id, str, [legacy (optional)])` → `Undefined`

**Статус** — Pure=`false`.

С помощью функции можно воссоздать стопку ДС (которая ранее была написана как струна с использованием ds_stack_write(). Сначала вы должны создать новый ДС сток для чтения строки, и если ДС-стоп уже существует и в ней хранится информация, то она будет очищена до прочтения.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `id` | `Id.DsStack` | Обязательный | Идентификатор структуры данных, по которому следует читать. |
| `str` | `String` | Обязательный | Строка, из которой можно читать. |
| `legacy (optional)` | `Bool` | Необязательный | Могут быть либо true, либо false, либо полностью опущены. |

Подсказка имён компилятора — `ds_stack_read(id,str,...)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can recreate a saved DS stack (one that has previously been written as a string using ds_stack_write()). You must first create a new DS stack to read the string into, and if the DS stack already exists and has information stored in it, then this will be cleared before reading.

`id` — The id of the data structure to read into.

`str` — The string to read from.

`legacy (optional)` — Can be either true or false or omitted completely.

</details>

**Особенности применения**

- Формат Записи Фундаментальный формат, написанный этой функцией, несколько раз менялся: если указанная строка DS была написана GameMaker: Studio 1.2.x suntime (или старше), вы должны указать факультативное наследие аргументации, установив его до true, поскольку формат строки изменился после этого. GameMaker: Studio 2.3.1 ввела другое изменение формата.

[Карточка темы](../Темы/Data_Structures.md#p-5e8e8975ad79) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Stacks/ds_stack_read.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Stacks/ds_stack_read.htm)

## ds_stack_size

`ds_stack_size(id)` → `Real`

**Статус** — Pure=`true`.

Эта функция возвращает "размер" стопки, т.е. количество единиц, которые были на него наложены.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `id` | `Id.DsStack` | Обязательный | Идентификатор структуры данных для проверки. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will return the "size" of the stack, i.e.: the number of items that have been pushed onto it.

`id` — The id of the data structure to check.

</details>

[Карточка темы](../Темы/Data_Structures.md#p-e502ba7a28f0) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Stacks/ds_stack_size.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Stacks/ds_stack_size.htm)

## ds_stack_top

`ds_stack_top(id)` → `ArgumentIdentity`

**Статус** — Pure=`true`.

Эта функция будет считывать только первое значение стопки (что является "наверху"). Она не будет вскрывать значение, что означает, что оно все еще может быть снято в будущем с помощью этой функции или ds_stack_pop(). Если сток пуст, то функция возвратит константу undefined, в противном случае она вернет реальное или струновое значение, содержащееся в стопке.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `id` | `Id.DsStack` | Обязательный | Идентификатор структуры данных, который следует читать. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will only read the first value of the stack (that which is "on top"). It will not pop the value, meaning that it can still be read in the future by this function or the ds_stack_pop(). If the stack is empty then the function will return the constant undefined, otherwise it will return the real or string value contained in the stack.

`id` — The id of the data structure to read from.

</details>

[Карточка темы](../Темы/Data_Structures.md#p-efac9559dcae) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Stacks/ds_stack_top.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Stacks/ds_stack_top.htm)

## ds_stack_write

`ds_stack_write(id)` → `String`

**Статус** — Pure=`true`.

Эта функция возвращает строку, которая затем может быть сохранена или перенесена на другую структуру данных с помощью функции ds_stack_read().

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `id` | `Id.DsStack` | Обязательный | Идентификатор структуры данных для записи. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function returns a string which can then be stored or transferred to another data structure using the ds_stack_read() function.

`id` — The id of the data structure to write.

</details>

**Особенности применения**

- Возвращенная строка - это не считываемая с человека нить, а скорее свалка содержимого структуры данных.

[Карточка темы](../Темы/Data_Structures.md#p-503d86e3d8e0) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Stacks/ds_stack_write.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Stacks/ds_stack_write.htm)
