# Data Structures

[Все разделы](../Темы.md)

<a id="p-27639426b8f4"></a>

## DS Grids

Система DS представляет собой структуру данных, которая хранит информацию по двум размерам. Вы определяете сетку, установив ее целую ширину и высоту, что устанавливает общее число "клеток" в сети (ширина и высота умножены).

Разделы страницы — Function Reference, General, Serialisation, MP Grid.

DS Пример этой структуры позволяет установить и получить значение клеток в сетке, давая ему индекс x и y (который начинается с 0 для оси х и оси y и поднимается до ширины - 1 и высоты -1).

При доступе к структурам сеточных данных DS вы должны всегда пытаться использовать целые значения для местоположения клеток, и все неинтексные индексы будут понижены на GameMaker, если вы этого не сделаете.

Помимо конкретных функций, перечисленных ниже, вы можете использовать выражение (называемое аффилатором) для добавления или изменения содержимого вашей сети DS.

Как и в случае со всеми динамическими ресурсами, структуры данных забирают память, и поэтому их следует уничтожать, когда больше не нужно предотвращать утечку памяти, которая замедляет и в конечном итоге разрушит вашу игру.

Если вам нужно проверить, существует ли структура данных, вы можете использовать функцию ds_exists.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Grids/DS_Grids.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Grids/DS_Grids.htm)

<a id="p-55ff235c9c6c"></a>

## ds_grid_add

Эта функция может использоваться для добавления данного значения (реального или струна) к значению данной клетки в рамках сетки. Значение, которое должно быть добавлено, должно быть таким же, как и в квадрате сетки, т.е. вы не можете добавить строки к реальному или наоборот, а для строк это соответствует конкатации.

[Сигнатура и параметры ds_grid_add](../API/Data_Structures.md#ds_grid_add)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Grids/ds_grid_add.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Grids/ds_grid_add.htm)

<a id="p-3704124646a2"></a>

## ds_grid_add_disk

Эта функция может использоваться для добавления определенного значения (реального или струна) ко всем значениям клеток, найденным в определенной области диска сетки. Значение, которое должно быть добавлено, должно быть того же типа, что и в ячейках сетки, т.е. вы не можете добавить строки к реальному или наоборот, а для струн это соответствует конкатации.

[Сигнатура и параметры ds_grid_add_disk](../API/Data_Structures.md#ds_grid_add_disk)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Grids/ds_grid_add_disk.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Grids/ds_grid_add_disk.htm)

<a id="p-18648882d9fd"></a>

## ds_grid_add_grid_region

Эта функция может использоваться для добавления всех значений всех клеток, обнаруженных в пределах исходный район сетки, к значениям в рамках сетки назначения, как показано ниже:

[Сигнатура и параметры ds_grid_add_grid_region](../API/Data_Structures.md#ds_grid_add_grid_region)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Grids/ds_grid_add_grid_region.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Grids/ds_grid_add_grid_region.htm)

<a id="p-bff4666dcf2b"></a>

## ds_grid_add_region

Эта функция может использоваться для добавления определенного значения (реального или струна) ко всем значениям клеток, найденным в определенной зоне сетки. Значение, которое должно быть добавлено, должно быть того же типа, что и значение, содержащееся в ячейках сетки, т.е. вы не можете добавить строки к реальному или наоборот, а для струн это соответствует конкатации.

[Сигнатура и параметры ds_grid_add_region](../API/Data_Structures.md#ds_grid_add_region)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Grids/ds_grid_add_region.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Grids/ds_grid_add_region.htm)

<a id="p-623b9badb603"></a>

## ds_grid_clear

Эта функция может использоваться для очистки конкретной сетки ДС до конкретного значения. Затем все клетки в рамках сетки будут содержать это значение, которое может относиться к любому типу данных (например, число плавающей точки или струна).

[Сигнатура и параметры ds_grid_clear](../API/Data_Structures.md#ds_grid_clear)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Grids/ds_grid_clear.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Grids/ds_grid_clear.htm)

<a id="p-33614f1c0751"></a>

## ds_grid_copy

С помощью функции можно копировать содержимое одной сетки в другую. Обе сетки должны были быть созданы ранее с использованием функции ds_grid_create.

[Сигнатура и параметры ds_grid_copy](../API/Data_Structures.md#ds_grid_copy)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Grids/ds_grid_copy.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Grids/ds_grid_copy.htm)

<a id="p-c5b0f3918122"></a>

## ds_grid_create

Эта функция создает новую структуру координатной сетки DS с заданной шириной и высотой. Функция возвращает идентификатор DS Grid, который должен использоваться во всех дополнительных функциях, связанных с этой сеткой DS.

[Сигнатура и параметры ds_grid_create](../API/Data_Structures.md#ds_grid_create)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Grids/ds_grid_create.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Grids/ds_grid_create.htm)

<a id="p-d9b4b49e447d"></a>

## ds_grid_destroy

Эта функция удалит из памяти указанную структуру данных, освободив ресурсы, которые она использовала, и удалив все значения, которые она содержала. Эта функция должна всегда использоваться, когда вы будете закончили использовать сетку DS для предотвращения утечки памяти, которая может замедлить и разбить вашу игру.

[Сигнатура и параметры ds_grid_destroy](../API/Data_Structures.md#ds_grid_destroy)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Grids/ds_grid_destroy.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Grids/ds_grid_destroy.htm)

<a id="p-c05f90e630d0"></a>

## ds_grid_get

Функция служит для получения значения из любой ячейки в данной сетке DS. Если вы переходите неверные координаты сетки к функции, то возвращенное значение будет undefined и ошибка будет показана в окне вывода.

[Сигнатура и параметры ds_grid_get](../API/Data_Structures.md#ds_grid_get)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Grids/ds_grid_get.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Grids/ds_grid_get.htm)

<a id="p-01afb67f2bb0"></a>

## ds_grid_get_disk_max

Эта функция может использоваться для определения максимального значения для всех клеток, обнаруженных в определенной области диска сетки, как показано на изображении ниже:

[Сигнатура и параметры ds_grid_get_disk_max](../API/Data_Structures.md#ds_grid_get_disk_max)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Grids/ds_grid_get_disk_max.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Grids/ds_grid_get_disk_max.htm)

<a id="p-47512dcd455b"></a>

## ds_grid_get_disk_mean

Эта функция может использоваться для определения среднего значения для всех клеток, обнаруженных в определенной области диска сетки (все значения клеток суммируются вместе и затем делятся на общее число клеток, составляющих диск), как показано на изображении ниже:

[Сигнатура и параметры ds_grid_get_disk_mean](../API/Data_Structures.md#ds_grid_get_disk_mean)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Grids/ds_grid_get_disk_mean.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Grids/ds_grid_get_disk_mean.htm)

<a id="p-1ae81955dc05"></a>

## ds_grid_get_disk_min

Эта функция может использоваться для определения минимального значения для всех клеток, обнаруженных в определенной области диска сетки, как показано на изображении ниже:

[Сигнатура и параметры ds_grid_get_disk_min](../API/Data_Structures.md#ds_grid_get_disk_min)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Grids/ds_grid_get_disk_min.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Grids/ds_grid_get_disk_min.htm)

<a id="p-cb2095c5ceab"></a>

## ds_grid_get_disk_sum

Эта функция может использоваться для добавления всех значений всех клеток, найденных в определенной области диска сетки, как показано на изображении ниже:

[Сигнатура и параметры ds_grid_get_disk_sum](../API/Data_Structures.md#ds_grid_get_disk_sum)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Grids/ds_grid_get_disk_sum.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Grids/ds_grid_get_disk_sum.htm)

<a id="p-2426b195656a"></a>

## ds_grid_get_max

Эта функция может использоваться для определения максимального значения для всех клеток, обнаруженных в определенной области сетки, как показано на рисунке ниже:

[Сигнатура и параметры ds_grid_get_max](../API/Data_Structures.md#ds_grid_get_max)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Grids/ds_grid_get_max.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Grids/ds_grid_get_max.htm)

<a id="p-4ef7b6f1f1d5"></a>

## ds_grid_get_mean

Эта функция может использоваться для определения среднего значения для всех клеток, обнаруженных в определенном районе сетки (все значения клеток суммируются вместе и затем делятся на общее число клеток, составляющих регион), как показано на рисунке ниже:

[Сигнатура и параметры ds_grid_get_mean](../API/Data_Structures.md#ds_grid_get_mean)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Grids/ds_grid_get_mean.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Grids/ds_grid_get_mean.htm)

<a id="p-71b2e01056ad"></a>

## ds_grid_get_min

Эта функция может использоваться для определения минимального значения для всех клеток, обнаруженных в определенной области сетки, как показано на рисунке ниже:

[Сигнатура и параметры ds_grid_get_min](../API/Data_Structures.md#ds_grid_get_min)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Grids/ds_grid_get_min.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Grids/ds_grid_get_min.htm)

<a id="p-80c0b74f6325"></a>

## ds_grid_get_sum

Эта функция может использоваться для добавления всех значений для всех клеток, обнаруженных в определенной области сетки, как показано на рисунке ниже:

[Сигнатура и параметры ds_grid_get_sum](../API/Data_Structures.md#ds_grid_get_sum)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Grids/ds_grid_get_sum.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Grids/ds_grid_get_sum.htm)

<a id="p-ffddced9460b"></a>

## ds_grid_height

Эта функция возвращает высоту данной сетки. Это значение представляет собой число клеток, которые эта сетка имеет вдоль оси y и всегда является целым, как показано на рисунке ниже:

[Сигнатура и параметры ds_grid_height](../API/Data_Structures.md#ds_grid_height)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Grids/ds_grid_height.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Grids/ds_grid_height.htm)

<a id="p-e4d5d03d0cd9"></a>

## ds_grid_multiply

Эта функция умножит значение данной ячейки сетки на указанное количество.

[Сигнатура и параметры ds_grid_multiply](../API/Data_Structures.md#ds_grid_multiply)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Grids/ds_grid_multiply.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Grids/ds_grid_multiply.htm)

<a id="p-561ca15d8020"></a>

## ds_grid_multiply_disk

Эта функция будет принимать все значения в данной области ДС в виде диска и умножать каждую из них на указанную величину.

[Сигнатура и параметры ds_grid_multiply_disk](../API/Data_Structures.md#ds_grid_multiply_disk)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Grids/ds_grid_multiply_disk.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Grids/ds_grid_multiply_disk.htm)

<a id="p-15c4c75a3e38"></a>

## ds_grid_multiply_grid_region

С помощью функции можно определить область в рамках данной сетки DS, затем взять эти значения и умножить их на те, которые находятся в отдельном регионе одной и той же сетки DS или другой (которая была ранее создана). Первоначальный регион останется неизменным, в то время как регион, с которым они были умножены, будет хранить новые значения для каждой клетки.

[Сигнатура и параметры ds_grid_multiply_grid_region](../API/Data_Structures.md#ds_grid_multiply_grid_region)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Grids/ds_grid_multiply_grid_region.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Grids/ds_grid_multiply_grid_region.htm)

<a id="p-7a1ac470accf"></a>

## ds_grid_multiply_region

С помощью функции можно указать область сетки, в которой умножить каждое значение клетки на определенное количество.

[Сигнатура и параметры ds_grid_multiply_region](../API/Data_Structures.md#ds_grid_multiply_region)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Grids/ds_grid_multiply_region.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Grids/ds_grid_multiply_region.htm)

<a id="p-8de2ae1aa7eb"></a>

## ds_grid_read

Функция служит для преобразования строки, которая была создана ранее функцией ds_grid_write обратно в сетку DS. Сетка DS должна была быть создана раньше (см. пример ниже) и будет увеличена, чтобы соответствовать сетке, считываемой со строки.

[Сигнатура и параметры ds_grid_read](../API/Data_Structures.md#ds_grid_read)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Grids/ds_grid_read.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Grids/ds_grid_read.htm)

<a id="p-4c92f88a2858"></a>

## ds_grid_resize

С помощью функции можно переоформить данную сетку DS, с тем чтобы она имела другую ширину и/или высоту. Если размер сетки больше, чем нынешняя, новые клетки будут иметь исходное значение 0, и если размер меньше, то значения, содержащиеся в ячейках, которые более не входят в новый размер, будут утрачены.

[Сигнатура и параметры ds_grid_resize](../API/Data_Structures.md#ds_grid_resize)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Grids/ds_grid_resize.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Grids/ds_grid_resize.htm)

<a id="p-8502913cb460"></a>

## ds_grid_set

Эта функция может использоваться для установки данной ячейки в данной сетке DS на любое значение, которое может быть любого типа данных (например, число плавающей точки или строки). Это иллюстрирует изображение ниже:

[Сигнатура и параметры ds_grid_set](../API/Data_Structures.md#ds_grid_set)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Grids/ds_grid_set.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Grids/ds_grid_set.htm)

<a id="p-844701ffe25e"></a>

## ds_grid_set_disk

С помощью функции можно установить круглую область сетки на определенное значение. Вам нужно обеспечить стартовую сетку (в качестве координат x и y), а также радиус диска для установки и значение, которое вы хотите установить диск, как показано ниже:

[Сигнатура и параметры ds_grid_set_disk](../API/Data_Structures.md#ds_grid_set_disk)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Grids/ds_grid_set_disk.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Grids/ds_grid_set_disk.htm)

<a id="p-f3597dbe4167"></a>

## ds_grid_set_grid_region

Эта функция может использоваться для копирования содержания прямоугольной площади клеток сетки из одной (ранее определенной) сетки DS в другую, или же для копирования области в рамках одной и той же сетки.

[Сигнатура и параметры ds_grid_set_grid_region](../API/Data_Structures.md#ds_grid_set_grid_region)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Grids/ds_grid_set_grid_region.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Grids/ds_grid_set_grid_region.htm)

<a id="p-0ceb4f9bbfb7"></a>

## ds_grid_set_region

Эта функция может использоваться для установки прямоугольной области данной сетки на определенное значение (которое может относиться к любому типу данных, например число плавающей точки или строки), как показано на рисунке ниже:

[Сигнатура и параметры ds_grid_set_region](../API/Data_Structures.md#ds_grid_set_region)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Grids/ds_grid_set_region.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Grids/ds_grid_set_region.htm)

<a id="p-06e3b4766b98"></a>

## ds_grid_shuffle

Эта функция может использоваться для случайной выборки позиций всех значений во всех клетках в рамках сетки.

[Сигнатура и параметры ds_grid_shuffle](../API/Data_Structures.md#ds_grid_shuffle)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Grids/ds_grid_shuffle.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Grids/ds_grid_shuffle.htm)

<a id="p-7e7a40ffdb4f"></a>

## ds_grid_sort

Эта функция может использоваться для сортировки сетки ДС на основе значений из данной колонки (так как вы сортируете файлы по дате, размеру и т.д. в OS-разведчике). На следующем рисунке приведен пример:

[Сигнатура и параметры ds_grid_sort](../API/Data_Structures.md#ds_grid_sort)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Grids/ds_grid_sort.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Grids/ds_grid_sort.htm)

<a id="p-07c820a3e38b"></a>

## ds_grid_to_mp_grid

Эта функция преобразует сетку ДС в сетку MP, где все значения 0 становятся "пусто" и все другие "заняты".

[Сигнатура и параметры ds_grid_to_mp_grid](../API/Data_Structures.md#ds_grid_to_mp_grid)

Разделы страницы — Usage Notes, Mapping Function.

| Поле или значение | Тип из таблицы | Назначение |
| --- | --- | --- |
| value | Real | Значение в текущей ячейке |
| x | Real | Индекс x/положение ячейки сетки |
| y | Real | Индекс y/положение ячейки сетки |
| ds_grid | DS Grid ID | Сетка DS для преобразования |
| mp_grid | MP Grid ID | Сетка MP для записи данных |
| func | Function | Функция картирования, которую следует использовать |

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Grids/ds_grid_to_mp_grid.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Grids/ds_grid_to_mp_grid.htm)

<a id="p-7e54c37c0557"></a>

## ds_grid_value_disk_exists

С помощью функции можно проверить, присутствует ли конкретное значение (например, число плавающей точки или струна) в зоне окружности данной сети DS. Если оно присутствует, то функция возвратит true, а в противном случае возвратит false.

[Сигнатура и параметры ds_grid_value_disk_exists](../API/Data_Structures.md#ds_grid_value_disk_exists)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Grids/ds_grid_value_disk_exists.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Grids/ds_grid_value_disk_exists.htm)

<a id="p-8e307fead261"></a>

## ds_grid_value_disk_x

С помощью функции можно получить координаты х (в данной сеточной области в форме диска) искомого значения. Вы даете индекс сетки ДС (как возвращено на ds_grid_create) вместе с позициями x/y для центральной ячейки диска.

[Сигнатура и параметры ds_grid_value_disk_x](../API/Data_Structures.md#ds_grid_value_disk_x)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Grids/ds_grid_value_disk_x.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Grids/ds_grid_value_disk_x.htm)

<a id="p-ec8aa7a86219"></a>

## ds_grid_value_disk_y

С помощью функции можно получить координаты y (в данной сеточной области в форме диска) значения, которое ищут. Вы даете индекс сетки ДС (как возвращено на ds_grid_create) вместе с позициями x/y для центральной ячейки диска.

[Сигнатура и параметры ds_grid_value_disk_y](../API/Data_Structures.md#ds_grid_value_disk_y)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Grids/ds_grid_value_disk_y.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Grids/ds_grid_value_disk_y.htm)

<a id="p-7710e74e3291"></a>

## ds_grid_value_exists

С помощью функции можно проверить, будет ли конкретное значение (например, число плавающей точки или струна) находиться в прямоугольной зоне данной сети DS. Если оно присутствует, функция возвратит true, в противном случае она возвратит false.

[Сигнатура и параметры ds_grid_value_exists](../API/Data_Structures.md#ds_grid_value_exists)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Grids/ds_grid_value_exists.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Grids/ds_grid_value_exists.htm)

<a id="p-f9570adaf194"></a>

## ds_grid_value_x

С помощью функции можно получить координаты х (в пределах данной прямоугольной области сетки) значения, которое ищут. Вы даете индекс сетки ДС (как возвращено на ds_grid_create) вместе с x/y для верхних левых и нижних правых углов области сетки для поиска, прежде чем предоставлять значение для поиска.

[Сигнатура и параметры ds_grid_value_x](../API/Data_Structures.md#ds_grid_value_x)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Grids/ds_grid_value_x.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Grids/ds_grid_value_x.htm)

<a id="p-50101a34ac59"></a>

## ds_grid_value_y

С помощью функции можно получить координаты y (в пределах данной прямоугольной области сетки) значения, которое ищут. Вы даете индекс сетки DS (как возвращено на ds_grid_create) вместе с x/y для верхних левых и нижних правых углов области сетки для поиска, прежде чем предоставлять значение для поиска.

[Сигнатура и параметры ds_grid_value_y](../API/Data_Structures.md#ds_grid_value_y)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Grids/ds_grid_value_y.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Grids/ds_grid_value_y.htm)

<a id="p-4529352684f8"></a>

## ds_grid_width

Эта функция возвращает ширину данной сетки. Это значение представляет собой число клеток, которые эта сетка имеет вдоль оси x и всегда является целым, как показано на рисунке ниже:

[Сигнатура и параметры ds_grid_width](../API/Data_Structures.md#ds_grid_width)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Grids/ds_grid_width.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Grids/ds_grid_width.htm)

<a id="p-48beb98c31c7"></a>

## ds_grid_write

Функция служит для преобразования данной ds_grid в строку, которая затем может храниться во внешнем файле (например). Вы можете прочитать возвратную строку из этой функции обратно в ds_grid с помощью функции ds_grid_read.

[Сигнатура и параметры ds_grid_write](../API/Data_Structures.md#ds_grid_write)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Grids/ds_grid_write.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Grids/ds_grid_write.htm)

<a id="p-c3f1d3bf3558"></a>

## DS Lists

Список данных — это структура данных, которая хранит информацию последовательно по мере ее добавления (аналогично массиву).

Разделы страницы — Function Reference, General, Serialisation, JSON.

При получении доступа к структурам данных списка DS вы всегда должны попытаться использовать целые значения для позиции списка, и все неинтексные индексы будут понижены на GameMaker, если вы этого не сделаете.

Помимо перечисленных ниже конкретных функций, вы можете использовать выражение (называемое абонентом) для добавления или изменения содержания вашего списка DS.

ПРИМЕЧАНИЕ Рекомендуется использовать массивы по спискам DS, поскольку они имеют схожие характеристики, легче использовать и представляют собой автоматический мусор.

Как и в случае со всеми динамическими ресурсами, структуры данных забирают память, и поэтому их следует уничтожать, когда больше не нужно предотвращать утечку памяти, которая замедляет и в конечном итоге разрушит вашу игру.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Lists/DS_Lists.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Lists/DS_Lists.htm)

<a id="p-53fe3a07d114"></a>

## ds_list_add

Функция служит для добавления нового значения (которое может относиться к любому типу данных, например, число плавающей точки или строки) в список, который будет добавлен в конце. Эта функция может принимать дополнительные факультативные аргументы (сколько потребуется), позволяющие вам последовательно добавлять несколько значений в список в одном вызове.

[Сигнатура и параметры ds_list_add](../API/Data_Structures.md#ds_list_add)

| Поле или значение | Тип из таблицы | Назначение |
| --- | --- | --- |
| id | DS List | Идентификатор списка, к которому следует добавить. |
| val | Any | Ценность, которую следует добавить в список. |
| [val2, ... max_val] | Any | Факультативные значения, которые следует добавить в перечень. |

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Lists/ds_list_add.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Lists/ds_list_add.htm)

<a id="p-e69247781966"></a>

## ds_list_clear

С помощью функции можно очистить все данные из данной структуры данных списка. Это не уничтожает структуру данных (для того, чтобы использовать ds_list_destroy())), это только стирает все данные из него и делает список пустым (нулевого размера).

[Сигнатура и параметры ds_list_clear](../API/Data_Structures.md#ds_list_clear)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Lists/ds_list_clear.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Lists/ds_list_clear.htm)

<a id="p-4ef6a1abb37e"></a>

## ds_list_copy

С помощью функции можно скопировать содержание одного списка (источника) в другое (область). Оба списка должны были быть составлены ранее, и если список назначения уже содержит в нем информацию, то этот список будет очищен первым.

[Сигнатура и параметры ds_list_copy](../API/Data_Structures.md#ds_list_copy)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Lists/ds_list_copy.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Lists/ds_list_copy.htm)

<a id="p-d388847081c6"></a>

## ds_list_create

Эта функция создает новую структуру данных списка и возвращает идентификатор к нему. Это значение должно храниться в переменной и использоваться во всех дополнительных функциях, связанных со списком.

[Сигнатура и параметры ds_list_create](../API/Data_Structures.md#ds_list_create)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Lists/ds_list_create.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Lists/ds_list_create.htm)

<a id="p-bec4d86b798c"></a>

## ds_list_delete

С помощью функции можно удалить значение, хранящееся в конкретном положении в списке.

[Сигнатура и параметры ds_list_delete](../API/Data_Structures.md#ds_list_delete)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Lists/ds_list_delete.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Lists/ds_list_delete.htm)

<a id="p-05c199fea521"></a>

## ds_list_destroy

Эта функция удалит из памяти структуру данных списка, освободив ресурсы, которые она использовала, и удалив все значения, которые она содержала. Эта функция должна всегда использоваться, когда вы будете использовать список DS для предотвращения утечки памяти, которая может замедлить и разрушить вашу игру.

[Сигнатура и параметры ds_list_destroy](../API/Data_Structures.md#ds_list_destroy)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Lists/ds_list_destroy.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Lists/ds_list_destroy.htm)

<a id="p-3b251f8c8dc7"></a>

## ds_list_empty

С помощью функции можно проверить указанный список DS, чтобы узнать, пусто ли оно (возвращение true) или нет (возвращение false).

[Сигнатура и параметры ds_list_empty](../API/Data_Structures.md#ds_list_empty)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Lists/ds_list_empty.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Lists/ds_list_empty.htm)

<a id="p-4cc82c1767ad"></a>

## ds_list_find_index

С помощью функции можно проверить указанный список на значение и место в списке для этого значения будет возвращено.

[Сигнатура и параметры ds_list_find_index](../API/Data_Structures.md#ds_list_find_index)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Lists/ds_list_find_index.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Lists/ds_list_find_index.htm)

<a id="p-fc92034e1661"></a>

## ds_list_find_value

С помощью функции можно проверить данное положение списка, и значение, содержащееся в списке для этой позиции, будет возвращено. Обратите внимание, что если вы даете позицию, которая не соответствует указанному размеру списка (т.е. положение 11 в списке десяти значений), то функция может вернуть undefined или 0.

[Сигнатура и параметры ds_list_find_value](../API/Data_Structures.md#ds_list_find_value)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Lists/ds_list_find_value.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Lists/ds_list_find_value.htm)

<a id="p-5f44983fc106"></a>

## ds_list_insert

Эта функция добавляет данное значение в список в данной позиции. Если список содержит больше значений после данной позиции, их положение будет переключено на одно место, чтобы сделать пространство больше списка на одно.

[Сигнатура и параметры ds_list_insert](../API/Data_Structures.md#ds_list_insert)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Lists/ds_list_insert.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Lists/ds_list_insert.htm)

<a id="p-262759ba0617"></a>

## ds_list_is_list

С помощью функции можно проверить, хранится ли другой список DS в заданной позиции в списке DS. Если в данной позиции имеется ID списка DS, то функция будет возвращена true, иначе она возвратит false.

[Сигнатура и параметры ds_list_is_list](../API/Data_Structures.md#ds_list_is_list)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Lists/ds_list_is_list.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Lists/ds_list_is_list.htm)

<a id="p-f71b4239cf64"></a>

## ds_list_is_map

С помощью функции можно проверить, хранится ли карта DS в заданном положении в списке DS. Если данное положение содержит ID карты DS, то функция будет возвращена true, иначе она возвратит false.

[Сигнатура и параметры ds_list_is_map](../API/Data_Structures.md#ds_list_is_map)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Lists/ds_list_is_map.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Lists/ds_list_is_map.htm)

<a id="p-d0414173c7a1"></a>

## ds_list_mark_as_list

Эта функция будет «маркировать» (или «флаг») определенную должность в ранее созданном списке DS как содержащий другой список DS.

[Сигнатура и параметры ds_list_mark_as_list](../API/Data_Structures.md#ds_list_mark_as_list)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Lists/ds_list_mark_as_list.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Lists/ds_list_mark_as_list.htm)

<a id="p-af70875fff60"></a>

## ds_list_mark_as_map

Эта функция будет «маркировать» (или «флаг») определенную позицию в ранее созданном списке DS как с картой DS.

[Сигнатура и параметры ds_list_mark_as_map](../API/Data_Structures.md#ds_list_mark_as_map)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Lists/ds_list_mark_as_map.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Lists/ds_list_mark_as_map.htm)

<a id="p-28d6e1e271f0"></a>

## ds_list_read

С помощью функции можно воссоздать сохранённый список DS (который ранее был записан как струна с использованием ds_list_write). Вы должны сначала создать новый список DS для чтения строки, и если список DS уже существует и в нем хранится информация, то он будет очищен до прочтения.

[Сигнатура и параметры ds_list_read](../API/Data_Structures.md#ds_list_read)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Lists/ds_list_read.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Lists/ds_list_read.htm)

<a id="p-a468d09b066d"></a>

## ds_list_replace

Эта функция заменит значение в данном положении для другого.

[Сигнатура и параметры ds_list_replace](../API/Data_Structures.md#ds_list_replace)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Lists/ds_list_replace.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Lists/ds_list_replace.htm)

<a id="p-518888b00cf0"></a>

## ds_list_set

Эта функция может использоваться для установки ранее добавленной записи списка. Она делает то же самое, что и DS-доступный сервер списка.

[Сигнатура и параметры ds_list_set](../API/Data_Structures.md#ds_list_set)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Lists/ds_list_set.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Lists/ds_list_set.htm)

<a id="p-38d3b0c95751"></a>

## ds_list_shuffle

С помощью функции можно перетащить список, который перезагрузит все значения компонентов в случайные позиции из тех, в которые они были изначально добавлены в список.

[Сигнатура и параметры ds_list_shuffle](../API/Data_Structures.md#ds_list_shuffle)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Lists/ds_list_shuffle.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Lists/ds_list_shuffle.htm)

<a id="p-f71ca0fba26e"></a>

## ds_list_size

Эта функция позволит вернуть «размер» перечня, т.е. число добавленных в него позиций.

[Сигнатура и параметры ds_list_size](../API/Data_Structures.md#ds_list_size)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Lists/ds_list_size.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Lists/ds_list_size.htm)

<a id="p-ca1c64968f10"></a>

## ds_list_sort

С помощью функции можно сортировать все значения в списке, либо в порядке восхождения, либо в порядке нисхода. Если список содержит строки, они будут сортироваться в алфавитном порядке на основе английского алфавита 26 букв.

[Сигнатура и параметры ds_list_sort](../API/Data_Structures.md#ds_list_sort)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Lists/ds_list_sort.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Lists/ds_list_sort.htm)

<a id="p-7a9675909676"></a>

## ds_list_write

Эта функция возвращает строку, которая затем может быть сохранена или перенесена в другую структуру данных с помощью функции ds_list_read.

[Сигнатура и параметры ds_list_write](../API/Data_Structures.md#ds_list_write)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Lists/ds_list_write.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Lists/ds_list_write.htm)

<a id="p-9b1fd2bd8196"></a>

## DS Maps

Структура данных с карты позволяет хранить пары ключей и значений, что делает их исключительно полезными.

Разделы страницы — Function Reference, General, Serialisation, Loading &amp; Saving, JSON.

Например, персонаж в вашей игре может иметь количество различных предметов (ключей), и для каждого отдельного предмета он может иметь несколько (значений), например, в РПГ, где вы можете иметь 10 зелье, 5 мановых зельев и 100 золотых.

Но есть несколько вещей, которые вы должны знать о картах прежде, чем использовать их!

ПРИМЕЧАНИЕ Рекомендуется использовать строения на картах ДС, поскольку они имеют схожие характеристики, легче использовать и автоматически собираются мусор.

ПРИМЕЧАНИЕ Как и в случае всех динамических ресурсов, структуры данных забирают память, и поэтому их следует уничтожать, когда больше не требуется для предотвращения утечки памяти, которая замедляет и в конечном счете рушит вашу игру.

Ключ не ограничивается нитками и может быть любого типа, включая struct.

ПРИМЕЧАНИЕ Хотя эти функции позволяют вам добавлять списки и карты в карту, они бесполезны для чего-либо, кроме JSON, и гнезданные карты и перечни будут неправильно читаться, если они будут написаны на диск или доступны каким-либо иным образом.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Maps/DS_Maps.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Maps/DS_Maps.htm)

<a id="p-3719398c2893"></a>

## ds_map_add

Эта функция должна использоваться для добавления наборов пар ключей/значений в указанную карту DS.

[Сигнатура и параметры ds_map_add](../API/Data_Structures.md#ds_map_add)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Maps/ds_map_add.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Maps/ds_map_add.htm)

<a id="p-64ec27913c0c"></a>

## ds_map_add_list

С помощью функции можно присвоить список DS (ранее созданный) ключу в данной карте DS.

[Сигнатура и параметры ds_map_add_list](../API/Data_Structures.md#ds_map_add_list)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Maps/ds_map_add_list.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Maps/ds_map_add_list.htm)

<a id="p-a6241eb4cd5b"></a>

## ds_map_add_map

С помощью функции можно присвоить (ранее созданную) карту DS ключу в данной карте DS.

[Сигнатура и параметры ds_map_add_map](../API/Data_Structures.md#ds_map_add_map)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Maps/ds_map_add_map.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Maps/ds_map_add_map.htm)

<a id="p-9a46207e21c5"></a>

## ds_map_clear

Эта функция очистит (ранее созданную) карту DS всех пар ключей/значений, но она не удалит карту DS из памяти. Для этого вы должны использовать функцию ds_map_destroy().

[Сигнатура и параметры ds_map_clear](../API/Data_Structures.md#ds_map_clear)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Maps/ds_map_clear.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Maps/ds_map_clear.htm)

<a id="p-207cd73e44e4"></a>

## ds_map_copy

Вы можете использовать эту функцию, чтобы скопировать содержимое одной карты (источника) в другую (назначение), которую вы ранее создали с использованием ds_map_create(). Если карта назначения не пуста, то эта функция очистит ее перед копированием.

[Сигнатура и параметры ds_map_copy](../API/Data_Structures.md#ds_map_copy)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Maps/ds_map_copy.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Maps/ds_map_copy.htm)

<a id="p-50cd697667a5"></a>

## ds_map_create

Эта функция используется для создания новой, пустой карты ДС и возвращает ей идентификатор, который затем используется для доступа к структуре данных во всех других функциях ДС карты.

[Сигнатура и параметры ds_map_create](../API/Data_Structures.md#ds_map_create)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Maps/ds_map_create.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Maps/ds_map_create.htm)

<a id="p-9ce82ea52365"></a>

## ds_map_delete

С помощью функции можно удалить любой ключ (и его соответствующее значение) из данной ранее созданной DS карты.

[Сигнатура и параметры ds_map_delete](../API/Data_Structures.md#ds_map_delete)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Maps/ds_map_delete.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Maps/ds_map_delete.htm)

<a id="p-2a8a9cde0633"></a>

## ds_map_destroy

Эта функция уничтожает полученную карту DS, освобождая память, которую она использует.

[Сигнатура и параметры ds_map_destroy](../API/Data_Structures.md#ds_map_destroy)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Maps/ds_map_destroy.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Maps/ds_map_destroy.htm)

<a id="p-341ca5fb513d"></a>

## ds_map_empty

Эта функция просто возвращает false, если в указанной (ранее созданной) карте DS содержатся пары ключей/значений, или true, если нет.

[Сигнатура и параметры ds_map_empty](../API/Data_Structures.md#ds_map_empty)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Maps/ds_map_empty.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Maps/ds_map_empty.htm)

<a id="p-4b8d4783a01a"></a>

## ds_map_exists

Эта функция будет возвращена true, если указанный ключ существует на (ранее созданной) карте DS , и false, если нет.

[Сигнатура и параметры ds_map_exists](../API/Data_Structures.md#ds_map_exists)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Maps/ds_map_exists.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Maps/ds_map_exists.htm)

<a id="p-1c64ec99d757"></a>

## ds_map_find_first

Эта функция возвращает первый ключ, хранящийся на данной карте. Это не первый ключ в том порядке, в котором вы их добавили!

[Сигнатура и параметры ds_map_find_first](../API/Data_Structures.md#ds_map_find_first)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Maps/ds_map_find_first.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Maps/ds_map_find_first.htm)

<a id="p-4250c002d671"></a>

## ds_map_find_last

Эта функция возвращает последний ключ, хранящийся на данной карте. Это не последний ключ в порядке, который вы добавили!

[Сигнатура и параметры ds_map_find_last](../API/Data_Structures.md#ds_map_find_last)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Maps/ds_map_find_last.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Maps/ds_map_find_last.htm)

<a id="p-4fe976c53724"></a>

## ds_map_find_next

Эта функция возвращает следующий ключ, хранящийся на карте DS после того, который указан в функции.

[Сигнатура и параметры ds_map_find_next](../API/Data_Structures.md#ds_map_find_next)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Maps/ds_map_find_next.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Maps/ds_map_find_next.htm)

<a id="p-be2828cec9e1"></a>

## ds_map_find_previous

Эта функция возвращает предыдущий ключ, записанный на карте DS, до того, как он указан в функции.

[Сигнатура и параметры ds_map_find_previous](../API/Data_Structures.md#ds_map_find_previous)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Maps/ds_map_find_previous.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Maps/ds_map_find_previous.htm)

<a id="p-78119a1e3be9"></a>

## ds_map_find_value

С помощью функции можно получить значение из указанного ключа. Входные значения функции являются (ранее созданной) картой DS для использования и ключом для проверки.

[Сигнатура и параметры ds_map_find_value](../API/Data_Structures.md#ds_map_find_value)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Maps/ds_map_find_value.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Maps/ds_map_find_value.htm)

<a id="p-089b898f8c01"></a>

## ds_map_is_list

С помощью функции можно проверить, хранится ли список DS в данном ключе карты. Если указанный ключ содержит ID списка DS, то функция возвратит true в противном случае он возвратит false.

[Сигнатура и параметры ds_map_is_list](../API/Data_Structures.md#ds_map_is_list)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Maps/ds_map_is_list.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Maps/ds_map_is_list.htm)

<a id="p-5595c5e5e1f3"></a>

## ds_map_is_map

С помощью функции можно проверить, хранится ли карта DS в данном ключе карты. Если указанный ключ содержит ID карты DS, то функция возвратит true, иначе он возвратит false.

[Сигнатура и параметры ds_map_is_map](../API/Data_Structures.md#ds_map_is_map)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Maps/ds_map_is_map.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Maps/ds_map_is_map.htm)

<a id="p-6f00977506d5"></a>

## ds_map_keys_to_array

С помощью функции можно получить все ключи, которые содержит карта DS.

[Сигнатура и параметры ds_map_keys_to_array](../API/Data_Structures.md#ds_map_keys_to_array)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Maps/ds_map_keys_to_array.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Maps/ds_map_keys_to_array.htm)

<a id="p-b6676baf3aad"></a>

## ds_map_read

Эта функция будет использовать строку, которая ранее была создана функцией ds_map_write, и затем читать ее в ранее созданную DS Карту. Если карта, в которую считывается строчка, содержит пары ключей/значений, они будут очищены до восстановления сохранённой карты.

[Сигнатура и параметры ds_map_read](../API/Data_Structures.md#ds_map_read)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Maps/ds_map_read.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Maps/ds_map_read.htm)

<a id="p-392a3c65d77b"></a>

## ds_map_replace

С помощью функции можно изменить значение данного ключа в данной карте DS. Вы поставляете индекс к карте (как возвращено функцией ds_map_create()), а затем ключ для замены и значение для замены ключа на.

[Сигнатура и параметры ds_map_replace](../API/Data_Structures.md#ds_map_replace)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Maps/ds_map_replace.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Maps/ds_map_replace.htm)

<a id="p-46a829026c3d"></a>

## ds_map_replace_list

С этой функцией можно заменить список DS, который был записан в данном ключе, другим списком, который был создан ранее.

[Сигнатура и параметры ds_map_replace_list](../API/Data_Structures.md#ds_map_replace_list)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Maps/ds_map_replace_list.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Maps/ds_map_replace_list.htm)

<a id="p-52c6c526d08c"></a>

## ds_map_replace_map

С помощью функции можно заменить DS Карту, которая была записана в данном ключе, другой картой, которая была создана ранее.

[Сигнатура и параметры ds_map_replace_map](../API/Data_Structures.md#ds_map_replace_map)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Maps/ds_map_replace_map.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Maps/ds_map_replace_map.htm)

<a id="p-2013deb33b5d"></a>

## ds_map_secure_load

Эта функция загрузит DS карту, которая была сохранена ранее с использованием ds_map_secure_save из данного файла.

[Сигнатура и параметры ds_map_secure_load](../API/Data_Structures.md#ds_map_secure_load)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Maps/ds_map_secure_load.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Maps/ds_map_secure_load.htm)

<a id="p-8ffee1b6e6ff"></a>

## ds_map_secure_load_buffer

Эта функция загрузит защищенную карту DS, написанную ранее с использованием ds_map_secure_save_buffer, из данного буфера.

[Сигнатура и параметры ds_map_secure_load_buffer](../API/Data_Structures.md#ds_map_secure_load_buffer)

Разделы страницы — Usage Notes.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Maps/ds_map_secure_load_buffer.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Maps/ds_map_secure_load_buffer.htm)

<a id="p-64a11351d3fa"></a>

## ds_map_secure_save

Эта функция сохранит содержимое данной карты DS в файле, который связан с устройством, которое было создано (означает, что его нельзя прочитать, если он будет передан на другое устройство).

[Сигнатура и параметры ds_map_secure_save](../API/Data_Structures.md#ds_map_secure_save)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Maps/ds_map_secure_save.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Maps/ds_map_secure_save.htm)

<a id="p-179d6495453e"></a>

## ds_map_secure_save_buffer

Эта функция сохранит ранее созданную карту DS в буфер.

[Сигнатура и параметры ds_map_secure_save_buffer](../API/Data_Structures.md#ds_map_secure_save_buffer)

Разделы страницы — Usage Notes.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Maps/ds_map_secure_save_buffer.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Maps/ds_map_secure_save_buffer.htm)

<a id="p-4929b7d0eaed"></a>

## ds_map_set

Эта функция устанавливает значение ключа в данной карте DS.

[Сигнатура и параметры ds_map_set](../API/Data_Structures.md#ds_map_set)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Maps/ds_map_set.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Maps/ds_map_set.htm)

<a id="p-c5ed5556ff8a"></a>

## ds_map_size

С помощью функции можно найти, сколько пар ключей/значений содержит (ранее созданная) карта DS.

[Сигнатура и параметры ds_map_size](../API/Data_Structures.md#ds_map_size)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Maps/ds_map_size.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Maps/ds_map_size.htm)

<a id="p-574814aa20d9"></a>

## ds_map_values_to_array

С помощью функции можно получить все значения, которые карта DS содержит для каждого ключа на карте.

[Сигнатура и параметры ds_map_values_to_array](../API/Data_Structures.md#ds_map_values_to_array)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Maps/ds_map_values_to_array.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Maps/ds_map_values_to_array.htm)

<a id="p-27794e708e7e"></a>

## ds_map_write

Эта функция преобразует данные из указанной карты DS в формат строк, который затем может быть записан в файл *.ini или *.txt для легкого хранения. Затем эту строку можно позже прочитать в новую карту DS с использованием ds_map_read.

[Сигнатура и параметры ds_map_write](../API/Data_Structures.md#ds_map_write)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Maps/ds_map_write.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Maps/ds_map_write.htm)

<a id="p-12209dfccdf8"></a>

## DS Priority Queues

Остров приоритета DS представляет собой специальную структуру данных, аналогичную очереди DS, только здесь очередь значений определяется приоритетами (всегда реальными числами), которые были присвоены значениям. Эта структура может быть весьма полезной для построения лидерских досок или информационных списков, в которых значение каждой записи может быть оценено.

Разделы страницы — Function Reference, General, Serialisation.

Как и в случае со всеми динамическими ресурсами, структуры данных забирают память, и поэтому их следует уничтожать, когда больше не нужно предотвращать утечку памяти, которая замедляет и в конечном итоге разрушит вашу игру.

Если вам нужно проверить, существует ли структура данных, вы можете использовать функцию ds_exists.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Priority_Queues/DS_Priority_Queues.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Priority_Queues/DS_Priority_Queues.htm)

<a id="p-b0919d10d8de"></a>

## ds_priority_add

С помощью функции можно добавить значение (которое может быть любого типа данных (например, число плавающей точки или строки)) к очереди приоритета, в то же время присвоив ему приоритетное значение.

[Сигнатура и параметры ds_priority_add](../API/Data_Structures.md#ds_priority_add)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Priority_Queues/ds_priority_add.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Priority_Queues/ds_priority_add.htm)

<a id="p-31e4c2843377"></a>

## ds_priority_change_priority

Эта функция будет принимать определенное значение и изменять свой приоритет в рамках указанной очереди приоритетов.

[Сигнатура и параметры ds_priority_change_priority](../API/Data_Structures.md#ds_priority_change_priority)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Priority_Queues/ds_priority_change_priority.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Priority_Queues/ds_priority_change_priority.htm)

<a id="p-cf901fabd91c"></a>

## ds_priority_clear

С помощью функции можно очистить все данные от структуры приоритетных данных. Это не уничтожает структуру данных (для того, чтобы использовать ds_priority_destroy()), вы стираете только все данные из нее и возвращает пустую приоритетную очередь.

[Сигнатура и параметры ds_priority_clear](../API/Data_Structures.md#ds_priority_clear)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Priority_Queues/ds_priority_clear.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Priority_Queues/ds_priority_clear.htm)

<a id="p-4c00b9411429"></a>

## ds_priority_copy

Эта функция может использоваться для копирования содержания одной очереди приоритета (источника) в другую (назначение).

[Сигнатура и параметры ds_priority_copy](../API/Data_Structures.md#ds_priority_copy)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Priority_Queues/ds_priority_copy.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Priority_Queues/ds_priority_copy.htm)

<a id="p-d2127e76e486"></a>

## ds_priority_create

Эта функция создает новую структуру приоритетных данных и возвращает ей идентификатор. Это значение должно храниться в переменной и использоваться во всех дополнительных функциях ссылки, относящихся к очереди приоритетов.

[Сигнатура и параметры ds_priority_create](../API/Data_Structures.md#ds_priority_create)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Priority_Queues/ds_priority_create.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Priority_Queues/ds_priority_create.htm)

<a id="p-fce464c138de"></a>

## ds_priority_delete_max

Эта функция возвращает значение, имеющее наивысший приоритет в очереди, и затем удаляет значение (и приоритет) из структуры данных. Если несколько значений имеют один и тот же приоритет, то любой из них может быть возвращен в любом порядке, но все другие значения с таким же приоритетом будут по-прежнему находиться в очереди.

[Сигнатура и параметры ds_priority_delete_max](../API/Data_Structures.md#ds_priority_delete_max)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Priority_Queues/ds_priority_delete_max.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Priority_Queues/ds_priority_delete_max.htm)

<a id="p-7a546e0458a8"></a>

## ds_priority_delete_min

Эта функция возвращает значение, имеющее наименьший приоритет в очереди, и затем удаляет значение (и приоритет) из структуры данных. Если несколько значений имеют один и тот же приоритет, то любой из них может быть возвращен в любом порядке, но все другие значения с одним и тем же приоритетом будут по-прежнему находиться в очереди.

[Сигнатура и параметры ds_priority_delete_min](../API/Data_Structures.md#ds_priority_delete_min)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Priority_Queues/ds_priority_delete_min.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Priority_Queues/ds_priority_delete_min.htm)

<a id="p-46da347ae951"></a>

## ds_priority_delete_value

Эта функция просто удалит данное значение вместе с его приоритетом из индексированной очереди приоритетов.

[Сигнатура и параметры ds_priority_delete_value](../API/Data_Structures.md#ds_priority_delete_value)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Priority_Queues/ds_priority_delete_value.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Priority_Queues/ds_priority_delete_value.htm)

<a id="p-83bc6ac4e1cd"></a>

## ds_priority_destroy

Эта функция удалит из памяти выбранную приоритетную структуру данных, освободив ресурсы, которые она использовала, и удалив все значения, которые она содержала. Эта функция должна всегда использоваться, когда вы будете закончили использовать приоритетную очередь DS для предотвращения утечки памяти, которая может замедлить и разрушить вашу игру.

[Сигнатура и параметры ds_priority_destroy](../API/Data_Structures.md#ds_priority_destroy)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Priority_Queues/ds_priority_destroy.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Priority_Queues/ds_priority_destroy.htm)

<a id="p-cd31b71bc3ae"></a>

## ds_priority_empty

С помощью функции можно проверить выбранную приоритетную очередь DS, чтобы узнать, пуста ли она (возвращение true) или нет (возвращение false).

[Сигнатура и параметры ds_priority_empty](../API/Data_Structures.md#ds_priority_empty)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Priority_Queues/ds_priority_empty.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Priority_Queues/ds_priority_empty.htm)

<a id="p-4096669ee998"></a>

## ds_priority_find_max

С помощью функции можно найти значение, хранящееся в очереди приоритета с наивысшим приоритетом, и если более чем одно значение имеет один и тот же приоритет, то любое из них может быть возвращено в любом порядке. Однако, в отличие от ds_priority_delete_max(), эта функция не удалит значение из очереди.

[Сигнатура и параметры ds_priority_find_max](../API/Data_Structures.md#ds_priority_find_max)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Priority_Queues/ds_priority_find_max.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Priority_Queues/ds_priority_find_max.htm)

<a id="p-b29a229feecb"></a>

## ds_priority_find_min

С помощью функции можно найти значение, хранящееся в очереди приоритета с наименьшим приоритетом, и если более чем одно значение имеет один и тот же приоритет, то любое из них может быть возвращено в любом порядке. Однако, в отличие от ds_priority_delete_min(), эта функция не будет удалять значение из очереди.

[Сигнатура и параметры ds_priority_find_min](../API/Data_Structures.md#ds_priority_find_min)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Priority_Queues/ds_priority_find_min.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Priority_Queues/ds_priority_find_min.htm)

<a id="p-1e46c8cac756"></a>

## ds_priority_find_priority

С помощью функции можно получить приоритет любой заданной величины. Если значение не существует в очереди приоритета, то undefined будет возвращен.

[Сигнатура и параметры ds_priority_find_priority](../API/Data_Structures.md#ds_priority_find_priority)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Priority_Queues/ds_priority_find_priority.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Priority_Queues/ds_priority_find_priority.htm)

<a id="p-8173b4892c53"></a>

## ds_priority_read

С помощью функции можно воссоздать сохранённый приоритет DS (который ранее был записан как строка с использованием ds_priority_write). Вы должны сначала создать новый приоритет DS для чтения строки, и если приоритет DS уже существует и в нем хранится информация, то он будет очищен до прочтения.

[Сигнатура и параметры ds_priority_read](../API/Data_Structures.md#ds_priority_read)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Priority_Queues/ds_priority_read.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Priority_Queues/ds_priority_read.htm)

<a id="p-f2e1e85a16d3"></a>

## ds_priority_size

Эта функция позволит вернуть «размер» очереди приоритетов, т.е. число позиций, которые были в ней определены в качестве приоритетных.

[Сигнатура и параметры ds_priority_size](../API/Data_Structures.md#ds_priority_size)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Priority_Queues/ds_priority_size.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Priority_Queues/ds_priority_size.htm)

<a id="p-e1a27bcdf632"></a>

## ds_priority_write

Эта функция возвращает строку, которая затем может быть сохранена или перенесена на другую структуру данных с помощью функции ds_priority_read().

[Сигнатура и параметры ds_priority_write](../API/Data_Structures.md#ds_priority_write)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Priority_Queues/ds_priority_write.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Priority_Queues/ds_priority_write.htm)

<a id="p-a6ef4ca8ce58"></a>

## DS Queues

Остров DS несколько похож на стопку DS, но работает на первой высадке (FIFO).

Разделы страницы — Function Reference, General, Serialisation.

Как и в случае со всеми динамическими ресурсами, структуры данных забирают память, и поэтому их следует уничтожать, когда больше не нужно предотвращать утечку памяти, которая замедляет и в конечном итоге разрушит вашу игру.

Если вам нужно проверить, существует ли структура данных, вы можете использовать функцию ds_exists.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Queues/DS_Queues.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Queues/DS_Queues.htm)

<a id="p-333dc6fc1c97"></a>

## ds_queue_clear

С помощью функции можно очистить все данные от данной структуры порядковых данных. Это не уничтожает структуру данных (для того, чтобы использовать ds_queue_destroy()), это только стирает все данные с нее и возвращает пустую очередь.

[Сигнатура и параметры ds_queue_clear](../API/Data_Structures.md#ds_queue_clear)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Queues/ds_queue_clear.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Queues/ds_queue_clear.htm)

<a id="p-1ab0f7a3736d"></a>

## ds_queue_copy

Эта функция может использоваться для копирования содержания одной очереди (источника) в другую (назначение). Заметьте, что это не удаляет содержимого из очереди источника и не разрушает очереди источника.

[Сигнатура и параметры ds_queue_copy](../API/Data_Structures.md#ds_queue_copy)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Queues/ds_queue_copy.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Queues/ds_queue_copy.htm)

<a id="p-34ce891ff759"></a>

## ds_queue_create

Эта функция создает новую структуру ветровых данных и возвращает идентификатор. Это значение должно храниться в переменной и использоваться во всех дополнительных функциях ссылки, связанных с ветвями.

[Сигнатура и параметры ds_queue_create](../API/Data_Structures.md#ds_queue_create)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Queues/ds_queue_create.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Queues/ds_queue_create.htm)

<a id="p-3431334078a3"></a>

## ds_queue_dequeue

Эта функция отключает значение головы от очереди DS, удаляет его из очереди и возвращает значение, которое должно храниться в переменной. Если очередь пуста, то функция возвращает константу undefined, в противном случае она возвращает значение, содержащееся в очереди.

[Сигнатура и параметры ds_queue_dequeue](../API/Data_Structures.md#ds_queue_dequeue)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Queues/ds_queue_dequeue.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Queues/ds_queue_dequeue.htm)

<a id="p-65a067a0e54a"></a>

## ds_queue_destroy

Эта функция удалит из памяти указанную структуру данных, освободив ресурсы, которые она использовала, и удалив все значения, которые она содержала. Эта функция должна всегда использоваться, когда вы будете закончили использовать DS очередь для предотвращения утечки памяти, которая может замедлить и разрушить вашу игру.

[Сигнатура и параметры ds_queue_destroy](../API/Data_Structures.md#ds_queue_destroy)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Queues/ds_queue_destroy.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Queues/ds_queue_destroy.htm)

<a id="p-ed5ebcda617c"></a>

## ds_queue_empty

С помощью функции можно проверить указанную очередь DS, чтобы убедиться, что она пуста (возвращена true) или нет (обращается false).

[Сигнатура и параметры ds_queue_empty](../API/Data_Structures.md#ds_queue_empty)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Queues/ds_queue_empty.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Queues/ds_queue_empty.htm)

<a id="p-bc5d582352a6"></a>

## ds_queue_enqueue

Эта функция добавляет значение (которое может относиться к любому типу данных (например, число плавающей точки или строки)) на хвост очереди DS. Эта функция может принять еще 14 факультативных аргументов (в общей сложности 15 возможных добавлений), что позволяет вам последовательно добавлять несколько значений в хвост очереди в один звонок.

[Сигнатура и параметры ds_queue_enqueue](../API/Data_Structures.md#ds_queue_enqueue)

| Поле или значение | Тип из таблицы | Назначение |
| --- | --- | --- |
| id | DS Queue | Идентификатор очереди для добавления. |
| val | Any | Ценность, которую нужно добавить к очереди. |
| [val2, ... val15] | Any | Факультативные значения, которые следует добавить в очередь. |

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Queues/ds_queue_enqueue.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Queues/ds_queue_enqueue.htm)

<a id="p-e1a39e676b52"></a>

## ds_queue_head

Эта функция будет читаться только первое значение очереди (т.е.

[Сигнатура и параметры ds_queue_head](../API/Data_Structures.md#ds_queue_head)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Queues/ds_queue_head.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Queues/ds_queue_head.htm)

<a id="p-5e26544518d6"></a>

## ds_queue_read

С помощью функции можно воссоздать сохранённую очередь DS (которая ранее была написана как струна с использованием ds_queue_write). Вы должны сначала создать новую очередь DS для чтения строки, и если очереди DS уже существуют и в ней хранится информация, то она будет очищена до прочтения.

[Сигнатура и параметры ds_queue_read](../API/Data_Structures.md#ds_queue_read)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Queues/ds_queue_read.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Queues/ds_queue_read.htm)

<a id="p-e1975d78186d"></a>

## ds_queue_size

Эта функция будет возвращать "размер" очереди, т.е. количество позиций, которые были поставлены на нее в очереди.

[Сигнатура и параметры ds_queue_size](../API/Data_Structures.md#ds_queue_size)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Queues/ds_queue_size.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Queues/ds_queue_size.htm)

<a id="p-ebf3b5175781"></a>

## ds_queue_tail

Эта функция будет читаться только последнее значение очереди (т.е.

[Сигнатура и параметры ds_queue_tail](../API/Data_Structures.md#ds_queue_tail)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Queues/ds_queue_tail.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Queues/ds_queue_tail.htm)

<a id="p-de3486a764d5"></a>

## ds_queue_write

Эта функция возвращает строку, которая затем может быть сохранена или перенесена на другую структуру данных с помощью функции ds_queue_read().

[Сигнатура и параметры ds_queue_write](../API/Data_Structures.md#ds_queue_write)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Queues/ds_queue_write.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Queues/ds_queue_write.htm)

<a id="p-f22986e4e1b1"></a>

## DS Stacks

DS-татус — так называемая структура данных, выброшенных в последний раз (LIFO), аналогичная очереди DS. Вы можете нажать значения на стопку и затем удалить их снова, выбрасывая их из стопы, где значение, которое было вложено в стопку совсем недавно, является первым, кто был вырван из нее снова (просто подумайте о стопке монет, где каждая монета, которую вы добавляете, должна быть удалена сначала, прежде чем вы сможете добраться до остальных монет ниже).

Разделы страницы — Function Reference, General, Serialisation.

Как и в случае со всеми динамическими ресурсами, структуры данных забирают память, и поэтому их следует уничтожать, когда больше не нужно предотвращать утечку памяти, которая замедляет и в конечном итоге разрушит вашу игру.

Если вам нужно проверить, существует ли структура данных, вы можете использовать функцию ds_exists.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Stacks/DS_Stacks.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Stacks/DS_Stacks.htm)

<a id="p-7b527d8008dc"></a>

## ds_stack_clear

С помощью функции можно очистить все данные из данной структуры данных. Это не уничтожает структуру данных (для того, чтобы использовать ds_stack_destroy()), это только стирает все данные из нее и возвращает пустую стопку.

[Сигнатура и параметры ds_stack_clear](../API/Data_Structures.md#ds_stack_clear)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Stacks/ds_stack_clear.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Stacks/ds_stack_clear.htm)

<a id="p-1837a970088a"></a>

## ds_stack_copy

Эта функция может использоваться для копирования содержимого одной стопки (источника) в другую (назначение). Заметьте, что она не удаляет содержимого из исходный стоп-кадр, а также не разрушает исходный сток.

[Сигнатура и параметры ds_stack_copy](../API/Data_Structures.md#ds_stack_copy)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Stacks/ds_stack_copy.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Stacks/ds_stack_copy.htm)

<a id="p-e7ea87f58e42"></a>

## ds_stack_create

Эта функция создает новую структуру стоп-данных и возвращает идентификатор к ней. Это значение должно храниться в переменной и использоваться во всех дополнительных функциях ссылки на стопку.

[Сигнатура и параметры ds_stack_create](../API/Data_Structures.md#ds_stack_create)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Stacks/ds_stack_create.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Stacks/ds_stack_create.htm)

<a id="p-a0dfc4d07249"></a>

## ds_stack_destroy

Эта функция удалит из памяти указанную структуру стоп-данных, освободив ресурсы, которые она использовала, и удалив все значения, которые она содержала. Эта функция должна всегда использоваться, когда вы будете закончили использовать стопку DS для предотвращения утечки памяти, которая может замедлить и разбить вашу игру.

[Сигнатура и параметры ds_stack_destroy](../API/Data_Structures.md#ds_stack_destroy)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Stacks/ds_stack_destroy.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Stacks/ds_stack_destroy.htm)

<a id="p-c3a0304f6d5b"></a>

## ds_stack_empty

С помощью функции можно проверить данный DS стопку, не пусто ли оно (возвращение true) или нет (возвращение false).

[Сигнатура и параметры ds_stack_empty](../API/Data_Structures.md#ds_stack_empty)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Stacks/ds_stack_empty.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Stacks/ds_stack_empty.htm)

<a id="p-d2542fe40a90"></a>

## ds_stack_pop

Эта функция выпустит верхнее значение из стопки DS, удалив его из стопки и вернув значение, которое должно храниться в переменной. Если сток пуст, то функция возвратит константу undefined, в противном случае она вернет значение, содержащееся в стопке.

[Сигнатура и параметры ds_stack_pop](../API/Data_Structures.md#ds_stack_pop)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Stacks/ds_stack_pop.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Stacks/ds_stack_pop.htm)

<a id="p-29471f715aac"></a>

## ds_stack_push

Эта функция нажимает (добавить) значение, которое может быть любого типа данных, на верх стопки. Функция может принимать любое число дополнительных аргументов, позволяя вам последовательно нажать несколько значений на стопку в одном вызове.

[Сигнатура и параметры ds_stack_push](../API/Data_Structures.md#ds_stack_push)

| Поле или значение | Тип из таблицы | Назначение |
| --- | --- | --- |
| id | DS Stack | Идентификатор структуры данных, на который следует нажать. |
| val | Any | Значение, чтобы нажать на стопку. |
| [val2, ...] | Any | Факультативные значения, которые следует добавить в стопку, каждый из которых является новым аргументом. |

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Stacks/ds_stack_push.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Stacks/ds_stack_push.htm)

<a id="p-5e8e8975ad79"></a>

## ds_stack_read

С помощью функции можно воссоздать стопку ДС (которая ранее была написана как струна с использованием ds_stack_write). Вы должны сначала создать новую стопку ДС для прочтения строки, и если сток ДС уже существует и в нем хранится информация, то она будет очищена до прочтения.

[Сигнатура и параметры ds_stack_read](../API/Data_Structures.md#ds_stack_read)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Stacks/ds_stack_read.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Stacks/ds_stack_read.htm)

<a id="p-e502ba7a28f0"></a>

## ds_stack_size

Эта функция возвращает "размер" стопки, т.е. количество единиц, которые были на него наложены.

[Сигнатура и параметры ds_stack_size](../API/Data_Structures.md#ds_stack_size)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Stacks/ds_stack_size.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Stacks/ds_stack_size.htm)

<a id="p-efac9559dcae"></a>

## ds_stack_top

Эта функция будет считывать только первое значение стопки (т.е. «наверху»). Она не будет вскрывать значение, что означает, что в будущем его можно будет прочитать только этой функцией или ds_stack_pop().

[Сигнатура и параметры ds_stack_top](../API/Data_Structures.md#ds_stack_top)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Stacks/ds_stack_top.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Stacks/ds_stack_top.htm)

<a id="p-503d86e3d8e0"></a>

## ds_stack_write

Эта функция возвращает строку, которая затем может быть сохранена или перенесена на другую структуру данных с помощью функции ds_stack_read().

[Сигнатура и параметры ds_stack_write](../API/Data_Structures.md#ds_stack_write)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/DS_Stacks/ds_stack_write.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/DS_Stacks/ds_stack_write.htm)

<a id="p-1b62f3b7209a"></a>

## Data Structures

В играх часто нужно хранить информацию точно и по заказу. Например, вам, возможно, нужно хранить списки вещей, которые носит человек или вы хотите сохранить сетку мест, которые еще нужно посетить.

GameMaker имеет ряд встроенных структур данных, доступ к которым можно получить с помощью специализированных функций.

По сути, все структуры данных работают одинаково - вы создаете структуру данных и храните ее ссылку в переменной.

ПРИМЕЧАНИЕ Рекомендуется использовать массивы и структы по спискам и картам ДС, поскольку в настоящее время они имеют аналогичную функциональность, легче использовать и автоматически собираются мусор.

Как и в случае со всеми динамическими ресурсами, структуры данных забирают память, и поэтому их следует уничтожать, когда больше не нужно предотвращать утечку памяти, которая замедляет и в конечном итоге разрушит вашу игру.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/Data_Structures.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/Data_Structures.htm)

<a id="p-b56435dcd6cb"></a>

## ds_exists

Эта функция проверяет наличие структуры данных данного типа с указанным индексом.

[Сигнатура и параметры ds_exists](../API/Data_Structures.md#ds_exists)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/ds_exists.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/ds_exists.htm)

<a id="p-cfc1fea26248"></a>

## ds_set_precision

Эта функция устанавливает точность значений, которые должны использоваться для целей сопоставления функций структуры данных.

[Сигнатура и параметры ds_set_precision](../API/Data_Structures.md#ds_set_precision)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Data_Structures/ds_set_precision.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Data_Structures/ds_set_precision.htm)
