# Variable Functions

[Все разделы](../Темы.md)

<a id="p-325e2f4c21f3"></a>

## Array Functions

Есть несколько функций, связанных с использованием Аррей. Они предназначены для того, чтобы придать вам гибкость в вашем коде, и позволят создавать более функциональные и динамические массивы при создании игр.

Разделы страницы — Basic Array Functions, Advanced Array Functions, Extended Array Functions, Callback Method, Predicate Method, Offset And Length.

Метод обратного вызова передается в массивную функцию, такую как array_foreach, вместе с массивом.

GameMaker использует метод обратного вызова на каждом элементе данного массива.

В методе обратного вызова вы можете использовать эти аргументы для расчета обратного значения, если функция массива требует этого (например, array_map).

ПРИМЕЧАНИЕ Все функции массива, которые принимают выключение сообщения на консоль, когда вы пытаетесь получить доступ к элементам, которые не вписываются в рамки.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Variable_Functions/Array_Functions.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Variable_Functions/Array_Functions.htm)

<a id="p-d8083292a16c"></a>

## Variable Functions

Функции на этой странице предназначены для работы со всеми различными переменными и переменными типами при использовании языка GameMaker в ваших играх. Дополнительная информация о переменных приведена на странице, посвященной переменным и переменным диапазонам.

Разделы страницы — Info Functions, Method Functions, Struct Functions, Data Type Functions.

Существуют следующие различные функции:

Нижеследующие функции обеспечивают общую информацию о переменных:

Все эти следующие функции связаны с использованием переменных методов:

ПРИМЕЧАНИЕ В качестве оптимизации составитель заменяет struct имя члена в этих функциях значением хеширования, когда обнаруживает, что это название является постоянным в момент составления.

Примечание Дополнительная информация о типах данных содержится в виде типов данных, а в таблице типов.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Variable_Functions/Variable_Functions.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Variable_Functions/Variable_Functions.htm)

<a id="p-eca2abab5a47"></a>

## array_all

Эта функция используется для проверки того, соответствуют ли все элементы данного массива одному и тому же состоянию. Проверьте, проходите ли вы через предопределённую функцию, которая работает на каждом элементе данного массива, и возвратите true или false.

[Сигнатура и параметры array_all](../API/Variable_Functions.md#array_all)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Variable_Functions/array_all.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Variable_Functions/array_all.htm)

<a id="p-532091fbaa69"></a>

## array_any

Эта функция используется для проверки того, соответствует ли какой-либо элемент в данном массиве условиям. Проверьте, проходите ли вы эту функцию через каждый элемент данного массива, и возвратите true или false.

[Сигнатура и параметры array_any](../API/Variable_Functions.md#array_any)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Variable_Functions/array_any.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Variable_Functions/array_any.htm)

<a id="p-40be68ae7f18"></a>

## array_concat

Эта функция принимает несколько массивов в качестве аргументов, соединяет их вместе (в порядке аргументов) и возвращает соединенный массив.

[Сигнатура и параметры array_concat](../API/Variable_Functions.md#array_concat)

| Поле или значение | Тип из таблицы | Назначение |
| --- | --- | --- |
| array0 | Array | Первый массив, который соберет |
| array1 | Array | Второй массив, чтобы созерцать |
| [array2, ... array_n] | Array | Дополнительные массивы для конкатирования (по одному массиву на аргумент) |

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Variable_Functions/array_concat.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Variable_Functions/array_concat.htm)

<a id="p-e451dedb4ca5"></a>

## array_contains

Эта функция проверяет, существует ли данное значение в массиве или в его части. Она возвращает true, если существует значение, или false, если нет.

[Сигнатура и параметры array_contains](../API/Variable_Functions.md#array_contains)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Variable_Functions/array_contains.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Variable_Functions/array_contains.htm)

<a id="p-9dae8ebed268"></a>

## array_contains_ext

Эта функция проверяет, содержит ли данный массив (или его часть) какое-либо или все данные значения.

[Сигнатура и параметры array_contains_ext](../API/Variable_Functions.md#array_contains_ext)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Variable_Functions/array_contains_ext.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Variable_Functions/array_contains_ext.htm)

<a id="p-bbf4ec9efa1c"></a>

## array_copy

Эта функция копирует все или часть массива в другое массив в любом положении.

[Сигнатура и параметры array_copy](../API/Variable_Functions.md#array_copy)

Разделы страницы — Usage Notes.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Variable_Functions/array_copy.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Variable_Functions/array_copy.htm)

<a id="p-e79d99624cda"></a>

## array_copy_while

Эта функция создает новый массив и добавляет элементы входного массива к нему в то время (или до тех пор, пока) основная функция возвращает true.

[Сигнатура и параметры array_copy_while](../API/Variable_Functions.md#array_copy_while)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Variable_Functions/array_copy_while.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Variable_Functions/array_copy_while.htm)

<a id="p-16e82f6498b5"></a>

## array_create

С помощью функции можно создать массив определенного размера.

[Сигнатура и параметры array_create](../API/Variable_Functions.md#array_create)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Variable_Functions/array_create.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Variable_Functions/array_create.htm)

<a id="p-bcac369886c3"></a>

## array_create_ext

Эта функция создает массив из указанного размера. Для каждого элемента нового массива она называет заданную функцию обратного вызова и применяет значение возврата к этому элементу.

[Сигнатура и параметры array_create_ext](../API/Variable_Functions.md#array_create_ext)

Разделы страницы — Callback function.

| Поле или значение | Тип из таблицы | Назначение |
| --- | --- | --- |
| index | Real | Текущий индекс массива |
| size | Real | Размер массива |
| function | Function | Функция обратной связи, используемая для инициализации каждой записи |

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Variable_Functions/array_create_ext.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Variable_Functions/array_create_ext.htm)

<a id="p-f25a96c0546c"></a>

## array_delete

Эта функция удаляет одно значение или диапазон значений из массива в любом данном положении.

[Сигнатура и параметры array_delete](../API/Variable_Functions.md#array_delete)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Variable_Functions/array_delete.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Variable_Functions/array_delete.htm)

<a id="p-964dfe9d6fe4"></a>

## array_equals

Эта функция проверяется, если две серии равны (эквивалентные или одинаковые).

[Сигнатура и параметры array_equals](../API/Variable_Functions.md#array_equals)

Разделы страницы — Usage Notes.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Variable_Functions/array_equals.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Variable_Functions/array_equals.htm)

<a id="p-9773573e73b9"></a>

## array_filter

Эта функция возвращает новый массив, который является фильтрованной версией данного массива (или диапазоном его).

[Сигнатура и параметры array_filter](../API/Variable_Functions.md#array_filter)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Variable_Functions/array_filter.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Variable_Functions/array_filter.htm)

<a id="p-b3184c59b35f"></a>

## array_filter_ext

Эта функция похожа на array_filter, но вместо того, чтобы вернуть новый массив, она модифицирует оригинальный массив, который был передан в качестве аргумента.

[Сигнатура и параметры array_filter_ext](../API/Variable_Functions.md#array_filter_ext)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Variable_Functions/array_filter_ext.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Variable_Functions/array_filter_ext.htm)

<a id="p-a2ca1a4e827f"></a>

## array_find_index

Эта функция используется для поиска индекса первого массивного элемента, который удовлетворяет условиям.

[Сигнатура и параметры array_find_index](../API/Variable_Functions.md#array_find_index)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Variable_Functions/array_find_index.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Variable_Functions/array_find_index.htm)

<a id="p-e3a0f8fde50d"></a>

## array_first

Эта функция возвращает элемент в начале массива, т.е. первый элемент на индекс 0.

[Сигнатура и параметры array_first](../API/Variable_Functions.md#array_first)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Variable_Functions/array_first.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Variable_Functions/array_first.htm)

<a id="p-7ed5cce0036a"></a>

## array_foreach

Эта функция вращается через массив (или диапазон) и выполняет метод вызова для каждого элемента.

[Сигнатура и параметры array_foreach](../API/Variable_Functions.md#array_foreach)

Разделы страницы — Callback Function.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Variable_Functions/array_foreach.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Variable_Functions/array_foreach.htm)

<a id="p-9e8094318689"></a>

## array_get

С помощью функции можно получить значение из индекса в массиве. Функция требует, чтобы вы предоставили переменную, которая держит массив и индекс для получения значения из этого массива.

[Сигнатура и параметры array_get](../API/Variable_Functions.md#array_get)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Variable_Functions/array_get.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Variable_Functions/array_get.htm)

<a id="p-b2a27ee6bf9c"></a>

## array_get_index

Эта функция получает индекс конкретного значения в данном массиве.

[Сигнатура и параметры array_get_index](../API/Variable_Functions.md#array_get_index)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Variable_Functions/array_get_index.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Variable_Functions/array_get_index.htm)

<a id="p-4080f45213ed"></a>

## array_height_2d

ВРЕМЯ! Эта функция депретируется (и заменяется на array_length()), поскольку массивы уже не ограничиваются только 1 или 2 измерениями, и как таковая эта функция предоставляется только для поддержки унаследованных проектов.

[Сигнатура и параметры array_height_2d](../API/Variable_Functions.md#array_height_2d)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Variable_Functions/array_height_2d.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Variable_Functions/array_height_2d.htm)

<a id="p-a83585219a38"></a>

## array_insert

Эта функция вставляет значение (или несколько значений) в массив в любом заданном положении.

[Сигнатура и параметры array_insert](../API/Variable_Functions.md#array_insert)

| Поле или значение | Тип из таблицы | Назначение |
| --- | --- | --- |
| variable | Array | Ведущая, которая держит массив. |
| index | Real | Индекс (положение) в массиве для включения значения (значений). |
| value | Any | Значение, которое следует вставить |
| [value], [value], [etc...] | Any | Дополнительные значения для включения в массив |

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Variable_Functions/array_insert.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Variable_Functions/array_insert.htm)

<a id="p-20961cd70d7e"></a>

## array_intersection

Эта функция возвращает новый массив с пересечкой всех массивов, которые вы предоставляете ему. Перекресток означает все значения, которые присутствуют во всех имеющихся массивах.

[Сигнатура и параметры array_intersection](../API/Variable_Functions.md#array_intersection)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Variable_Functions/array_intersection.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Variable_Functions/array_intersection.htm)

<a id="p-ef951ea29351"></a>

## array_last

Эта функция возвращает последний элемент в данном массиве, т.е. последний элемент в индексе array_length (арест)-1.

[Сигнатура и параметры array_last](../API/Variable_Functions.md#array_last)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Variable_Functions/array_last.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Variable_Functions/array_last.htm)

<a id="p-96767dfe76fb"></a>

## array_length

Эта функция получает длину (число вписок) массива.

[Сигнатура и параметры array_length](../API/Variable_Functions.md#array_length)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Variable_Functions/array_length.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Variable_Functions/array_length.htm)

<a id="p-7a0ab6b57cc0"></a>

## array_length_1d

ВРЕМЯ! Эта функция депретируется (и заменяется на array_length()), поскольку массивы уже не ограничиваются только 1 или 2 измерениями, и как таковая эта функция предоставляется только для поддержки унаследованных проектов.

[Сигнатура и параметры array_length_1d](../API/Variable_Functions.md#array_length_1d)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Variable_Functions/array_length_1d.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Variable_Functions/array_length_1d.htm)

<a id="p-76564cdce5b9"></a>

## array_length_2d

ВРЕМЯ! Эта функция депретируется (и заменяется на array_length()), поскольку массивы уже не ограничиваются только 1 или 2 измерениями, и как таковая эта функция предоставляется только для поддержки унаследованных проектов.

[Сигнатура и параметры array_length_2d](../API/Variable_Functions.md#array_length_2d)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Variable_Functions/array_length_2d.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Variable_Functions/array_length_2d.htm)

<a id="p-da348d5f6bd4"></a>

## array_map

Эта функция возвращает новый массив, который является модифицированной версией данного массива (или диапазоном его), на основе функции обратной связи.

[Сигнатура и параметры array_map](../API/Variable_Functions.md#array_map)

Разделы страницы — Callback Function.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Variable_Functions/array_map.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Variable_Functions/array_map.htm)

<a id="p-f6be23eadc2d"></a>

## array_map_ext

Эта функция похожа на array_map, но вместо того, чтобы вернуть новый массив, она модифицирует оригинальный массив, который был передан в качестве аргумента.

[Сигнатура и параметры array_map_ext](../API/Variable_Functions.md#array_map_ext)

Разделы страницы — Callback Function.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Variable_Functions/array_map_ext.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Variable_Functions/array_map_ext.htm)

<a id="p-decc87ad51c2"></a>

## array_pop

Эта функция удаляет последний элемент в данном массиве и возвращает его значение. Если массив пуст, undefined возвращается.

[Сигнатура и параметры array_pop](../API/Variable_Functions.md#array_pop)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Variable_Functions/array_pop.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Variable_Functions/array_pop.htm)

<a id="p-a780744ceec9"></a>

## array_push

С помощью функции можно нажать значение (или значения) на конец массива без необходимости знать длину массива. Функция требует, чтобы вы предоставили переменную, которая держит массив, а также по крайней мере одно значение для нажатия, хотя вы можете факультативно представить дополнительные аргументы и все они будут нажиматься на массив в последовательном порядке.

[Сигнатура и параметры array_push](../API/Variable_Functions.md#array_push)

| Поле или значение | Тип из таблицы | Назначение |
| --- | --- | --- |
| variable | Array | Ведущая, которая держит массив. |
| value | Any | Значение, которое нужно нажать на конец массива |
| [value], [value], [etc...] | Any | Дополнительные значения, которые следует перенести на массив |

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Variable_Functions/array_push.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Variable_Functions/array_push.htm)

<a id="p-79b299a39b88"></a>

## array_reduce

Эта функция используется для получения одного значения от массива, посредством обработки всех элементов массива по отдельности.

[Сигнатура и параметры array_reduce](../API/Variable_Functions.md#array_reduce)

Разделы страницы — Callback Function.

| Поле или значение | Тип из таблицы | Назначение |
| --- | --- | --- |
| previous | Any | Значение, возвращенное предыдущей итерацией |
| current | Any | Значение элемента течения |
| index | Real | Индекс течения итерации |
| array | Array | Комплект, который будет использоваться |
| function | Function | Функция, которую следует использовать для каждого элемента |
| init | Any | Начальное значение, используемое в качестве первого значения, пересчитанного в балансовой форме. |
| offset | Real | Смещение или стартовый индекс в массиве. |
| length | Real | Количество элементов, переходящих через границу. |

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Variable_Functions/array_reduce.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Variable_Functions/array_reduce.htm)

<a id="p-d2215b3d4a8d"></a>

## array_resize

С помощью функции можно переоформить существующий размер массива на новый размер. Вы поставляете массив для изменения размера, а также новое число индексов массива, и функция будет переоценивать массив.

[Сигнатура и параметры array_resize](../API/Variable_Functions.md#array_resize)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Variable_Functions/array_resize.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Variable_Functions/array_resize.htm)

<a id="p-f79ebefe5b7f"></a>

## array_reverse

Эта функция возвращает новый массив со всеми элементами данного массива (или диапазоном) в обратном порядке.

[Сигнатура и параметры array_reverse](../API/Variable_Functions.md#array_reverse)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Variable_Functions/array_reverse.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Variable_Functions/array_reverse.htm)

<a id="p-518f5788ec79"></a>

## array_reverse_ext

Эта функция похожа на array_reverse, но вместо того, чтобы возвращать модифицированный массив, она изменяет оригинальный массив, который вы перешли в функцию.

[Сигнатура и параметры array_reverse_ext](../API/Variable_Functions.md#array_reverse_ext)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Variable_Functions/array_reverse_ext.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Variable_Functions/array_reverse_ext.htm)

<a id="p-41fc4f8b2287"></a>

## array_set

С помощью функции можно установить значение индекса в массиве к значению. Функция требует, чтобы вы представляли переменную, которая держит массив, а также индекс для установки и значение для его настройки.

[Сигнатура и параметры array_set](../API/Variable_Functions.md#array_set)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Variable_Functions/array_set.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Variable_Functions/array_set.htm)

<a id="p-7e7f40db1ab6"></a>

## array_shift

Эта функция удаляет первый элемент из данного массива и возвращает его.

[Сигнатура и параметры array_shift](../API/Variable_Functions.md#array_shift)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Variable_Functions/array_shift.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Variable_Functions/array_shift.htm)

<a id="p-6e08fc206f1a"></a>

## array_shuffle

Эта функция возвращает новый массив, в котором элементы оригинального массива (или диапазон его) произвольно перезаписаны.

[Сигнатура и параметры array_shuffle](../API/Variable_Functions.md#array_shuffle)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Variable_Functions/array_shuffle.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Variable_Functions/array_shuffle.htm)

<a id="p-64acd8c164fd"></a>

## array_shuffle_ext

Эта функция перетасовывает существующий массив, т.е. он изменяет (или мутирует) существующий массив.

[Сигнатура и параметры array_shuffle_ext](../API/Variable_Functions.md#array_shuffle_ext)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Variable_Functions/array_shuffle_ext.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Variable_Functions/array_shuffle_ext.htm)

<a id="p-0c28cbcd80f5"></a>

## array_sort

С этой функцией можно сортировать массив в порядке восхождения или нисхода или используя заказную функцию для определения порядка сортировки. Функция требует от вас предоставить массив для сортировки, и затем любой из следующих элементов:

[Сигнатура и параметры array_sort](../API/Variable_Functions.md#array_sort)

Разделы страницы — Using a custom function.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Variable_Functions/array_sort.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Variable_Functions/array_sort.htm)

<a id="p-f325f1019e27"></a>

## array_union

Эта функция возвращает новый массив, который является объединением всех имеющихся массивов. Союз означает все элементы в распределенных массивах с удалением дубликатов.

[Сигнатура и параметры array_union](../API/Variable_Functions.md#array_union)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Variable_Functions/array_union.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Variable_Functions/array_union.htm)

<a id="p-6d0b31b98cb8"></a>

## array_unique

Эта функция возвращает новый массив, содержащий значения входного массива (или диапазон его) с удалением любых дублирующих значений.

[Сигнатура и параметры array_unique](../API/Variable_Functions.md#array_unique)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Variable_Functions/array_unique.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Variable_Functions/array_unique.htm)

<a id="p-bfd2a7bc4fb3"></a>

## array_unique_ext

Эта функция похожа на array_unique, но вместо того, чтобы возвращать модифицированный массив, она изменяет оригинальный массив, который вы перешли в функцию.

[Сигнатура и параметры array_unique_ext](../API/Variable_Functions.md#array_unique_ext)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Variable_Functions/array_unique_ext.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Variable_Functions/array_unique_ext.htm)

<a id="p-c0cf9d878fb4"></a>

## bool

Эта функция попытается преобразовать данное значение в булевый тип данных, где это значение будет возвращено как true, если оно превышает 0,5, и как-то иначе false.

[Сигнатура и параметры bool](../API/Variable_Functions.md#bool)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Variable_Functions/bool.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Variable_Functions/bool.htm)

<a id="p-8e5b96dbd1f4"></a>

## handle_parse

Эта функция обобщает строку для создания ссылки на идентификатор.

[Сигнатура и параметры handle_parse](../API/Variable_Functions.md#handle_parse)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Variable_Functions/handle.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Variable_Functions/handle.htm)

<a id="p-42cd2f301f67"></a>

## instanceof

Функция служит для получения имени функции конструктора, которая использовалась для создания struct. Сам struct должен был быть создан с помощью нового оператора вместе с самим конструктором.

[Сигнатура и параметры instanceof](../API/Variable_Functions.md#instanceof)

Разделы страницы — Usage Notes, Extended Example.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Variable_Functions/instanceof.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Variable_Functions/instanceof.htm)

<a id="p-9db8e8c1a193"></a>

## int64

Эта функция попытается преобразовать данное значение в подписываемое 64-битное целое, где значение должно быть либо реальным, струной, инт64, ин-32 или ptr. Всё остальное приведет к крушению игры с сообщением об ошибке.

[Сигнатура и параметры int64](../API/Variable_Functions.md#int64)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Variable_Functions/int64.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Variable_Functions/int64.htm)

<a id="p-0d4decb6477c"></a>

## is_array

Эта функция может использоваться для проверки и определения того, содержит ли переменная массив (он возвратит true) или нет (в этом случае он возвратит false).

[Сигнатура и параметры is_array](../API/Variable_Functions.md#is_array)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Variable_Functions/is_array.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Variable_Functions/is_array.htm)

<a id="p-6d9d942b950c"></a>

## is_bool

Эта функция возвращает, является ли та или иная переменная буолеаном (true ior false) или нет. В некоторых случаях вы хотите проверить и посмотреть, содержит ли переменная в GameMaker булевое значение, и именно тогда вы используете эту функцию.

[Сигнатура и параметры is_bool](../API/Variable_Functions.md#is_bool)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Variable_Functions/is_bool.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Variable_Functions/is_bool.htm)

<a id="p-8d9fea69d7e7"></a>

## is_callable

Эта функция возвращает, является ли данный аргумент зовущим, т.е. является методом или относится к индексу функции.

[Сигнатура и параметры is_callable](../API/Variable_Functions.md#is_callable)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Variable_Functions/is_callable.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Variable_Functions/is_callable.htm)

<a id="p-6c329e9779e3"></a>

## is_handle

Эта функция проверяет, является ли поставляемое значение идентификатором. Она возвращает true, если это так, в противном случае она возвращает false.

[Сигнатура и параметры is_handle](../API/Variable_Functions.md#is_handle)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Variable_Functions/is_handle.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Variable_Functions/is_handle.htm)

<a id="p-0785c189f1f9"></a>

## is_infinity

Эта функция возвращает, является ли та или иная переменная бесконечностью (бесконечное число) или нет, возвращая true, если это так, и false, если нет.

[Сигнатура и параметры is_infinity](../API/Variable_Functions.md#is_infinity)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Variable_Functions/is_infinity.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Variable_Functions/is_infinity.htm)

<a id="p-a00dbf559d79"></a>

## is_instanceof

Эта функция возвращает, является ли данный struct "объективным примером" данного конструктора. Вы можете использовать эту функцию для проверки того, был ли строитель, использовавшийся для создания вашего struct, тем же самым, что вы представили во втором аргументе, или это детский конструктор данного строительа.

[Сигнатура и параметры is_instanceof](../API/Variable_Functions.md#is_instanceof)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Variable_Functions/is_instanceof.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Variable_Functions/is_instanceof.htm)

<a id="p-e5e5bab48c34"></a>

## is_int32

Эта функция возвращает, является ли указанная переменная 32 битным целым или нет.

[Сигнатура и параметры is_int32](../API/Variable_Functions.md#is_int32)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Variable_Functions/is_int32.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Variable_Functions/is_int32.htm)

<a id="p-9add5db962c0"></a>

## is_int64

Эта функция возвращает, является ли указанная переменная 64 битным целым или нет.

[Сигнатура и параметры is_int64](../API/Variable_Functions.md#is_int64)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Variable_Functions/is_int64.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Variable_Functions/is_int64.htm)

<a id="p-2578b56bc1f1"></a>

## is_method

Эта функция может использоваться для проверки и определения того, является ли переменная переменной методом (он возвращает true) или нет (в этом случае он возвращает false).

[Сигнатура и параметры is_method](../API/Variable_Functions.md#is_method)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Variable_Functions/is_method.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Variable_Functions/is_method.htm)

<a id="p-06878b67567d"></a>

## is_nan

Эта функция возвращает, является ли та или иная переменная NaN (не число) или нет, возвращая true, если это так, и false, если нет.

[Сигнатура и параметры is_nan](../API/Variable_Functions.md#is_nan)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Variable_Functions/is_nan.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Variable_Functions/is_nan.htm)

<a id="p-573664dae142"></a>

## is_numeric

Эта функция возвращает, является ли указанная переменная цифровым значением (настоящим, инт32, ин64 или булеан) или нет. В некоторых случаях вы хотите проверить и посмотреть, содержит ли переменная в GameMaker цифровое значение, и именно тогда вы используете эту функцию.

[Сигнатура и параметры is_numeric](../API/Variable_Functions.md#is_numeric)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Variable_Functions/is_numeric.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Variable_Functions/is_numeric.htm)

<a id="p-a2335ab69cd1"></a>

## is_ptr

Эта функция возвращает, является ли та или иная переменная указателем или нет. В некоторых случаях вы хотите проверить и посмотреть, какой тип данных эта переменная содержит в GameMaker, и именно тогда вы используете эту функцию.

[Сигнатура и параметры is_ptr](../API/Variable_Functions.md#is_ptr)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Variable_Functions/is_ptr.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Variable_Functions/is_ptr.htm)

<a id="p-0b3a9ba5b5d6"></a>

## is_real

Эта функция возвращает, является ли та или иная переменная числом в плавающей точке (одинокий, двойной или полный). В некоторых случаях вы хотите проверить и посмотреть, содержит ли эта переменная число в плавающей точке, и именно тогда вы используете эту функцию.

[Сигнатура и параметры is_real](../API/Variable_Functions.md#is_real)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Variable_Functions/is_real.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Variable_Functions/is_real.htm)

<a id="p-58ad8ae52e02"></a>

## is_string

Эта функция возвращает, является ли та или иная переменная строкой.

[Сигнатура и параметры is_string](../API/Variable_Functions.md#is_string)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Variable_Functions/is_string.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Variable_Functions/is_string.htm)

<a id="p-ed2bae009a39"></a>

## is_struct

Эта функция проверяет, если поставляемое значение - struct. Она возвращает true, если это так, а в противном случае - false.

[Сигнатура и параметры is_struct](../API/Variable_Functions.md#is_struct)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Variable_Functions/is_struct.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Variable_Functions/is_struct.htm)

<a id="p-a42a91fa8fd9"></a>

## is_undefined

Эта функция проверяет, равно ли данное значение значению undefined или нет. В некоторых случаях вы хотите проверить и посмотреть, какой тип данных имеет переменная в GameMaker, и именно тогда вы используете эту функцию.

[Сигнатура и параметры is_undefined](../API/Variable_Functions.md#is_undefined)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Variable_Functions/is_undefined.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Variable_Functions/is_undefined.htm)

<a id="p-529f8473f62c"></a>

## method

С помощью функции можно привязать существующую функцию (или метод) к данному объектному случаю или struct, создавая новую переменную метода, которая может быть использована позже.

[Сигнатура и параметры method](../API/Variable_Functions.md#method)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Variable_Functions/method.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Variable_Functions/method.htm)

<a id="p-5eebb5505179"></a>

## method_call

Эта функция ссылается на метод в своем обязательном контексте, с аргументами, взятыми из массива или диапазона в массиве.

[Сигнатура и параметры method_call](../API/Variable_Functions.md#method_call)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Variable_Functions/method_call.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Variable_Functions/method_call.htm)

<a id="p-0e8d187c4c1c"></a>

## method_get_index

Эта функция дает вам ссылку на функцию Script для данного метода. Она может быть использована для извлечения оригинальной функции за методом, связанным с объектом или struct.

[Сигнатура и параметры method_get_index](../API/Variable_Functions.md#method_get_index)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Variable_Functions/method_get_index.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Variable_Functions/method_get_index.htm)

<a id="p-75d743cc0bcf"></a>

## method_get_self

Эта функция извлекает экземпляр объекта или ссылку struct, которая является контекстом самосохранения, используемым при названии метода. Если переменная не является методом, то функция возвращает undefined.

[Сигнатура и параметры method_get_self](../API/Variable_Functions.md#method_get_self)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Variable_Functions/method_get_self.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Variable_Functions/method_get_self.htm)

<a id="p-cf738b1f7c68"></a>

## nameof

Эта функция возвращает имя аргумента, который вы передаете ему как строки.

[Сигнатура и параметры nameof](../API/Variable_Functions.md#nameof)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Variable_Functions/nameof.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Variable_Functions/nameof.htm)

<a id="p-6324d31992cb"></a>

## ptr

Эта функция попытается преобразовать данное значение в ориентир-тип данных, где значение должно быть либо реальным, струной, инт64, ин-32 или pt. Все остальное приведет к крушению игры с сообщением об ошибке.

[Сигнатура и параметры ptr](../API/Variable_Functions.md#ptr)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Variable_Functions/ptr.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Variable_Functions/ptr.htm)

<a id="p-2288c93fb59b"></a>

## real

Эта функция может использоваться для преобразования значения в число плавучих точек.

[Сигнатура и параметры real](../API/Variable_Functions.md#real)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Variable_Functions/real.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Variable_Functions/real.htm)

<a id="p-c0ea4c518d09"></a>

## ref_create

Эта функция создает ссылку на переменную в примере struct или объекте.

[Сигнатура и параметры ref_create](../API/Variable_Functions.md#ref_create)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Variable_Functions/ref_create.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Variable_Functions/ref_create.htm)

<a id="p-6d45bae5c8d4"></a>

## static_get

Эта функция возвращает Static Struct для данной функции или struct.

[Сигнатура и параметры static_get](../API/Variable_Functions.md#static_get)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Variable_Functions/static_get.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Variable_Functions/static_get.htm)

<a id="p-598b1a2159fc"></a>

## static_set

Эта функция используется для изменения статического struct от а struct. Вы поставляете struct для изменения, и новый статический struct для приложения к struct.

[Сигнатура и параметры static_set](../API/Variable_Functions.md#static_set)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Variable_Functions/static_set.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Variable_Functions/static_set.htm)

<a id="p-dfef16165de7"></a>

## struct_exists_from_hash

Эта функция возвращает переменную, упомянутую хэшом, в данном struct или нет.

[Сигнатура и параметры struct_exists_from_hash](../API/Variable_Functions.md#struct_exists_from_hash)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Variable_Functions/struct_exists_from_hash.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Variable_Functions/struct_exists_from_hash.htm)

<a id="p-db4aff4604a4"></a>

## struct_foreach

Эта функция ссылается на предоставленную функцию обратной связи для каждого члена struct.

[Сигнатура и параметры struct_foreach](../API/Variable_Functions.md#struct_foreach)

Разделы страницы — Callback Function.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Variable_Functions/struct_foreach.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Variable_Functions/struct_foreach.htm)

<a id="p-8d2249bf247c"></a>

## struct_get_from_hash

Эта функция получает значение struct члена с использованием хэша, возвращенного на variable_get_hash.

[Сигнатура и параметры struct_get_from_hash](../API/Variable_Functions.md#struct_get_from_hash)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Variable_Functions/struct_get_from_hash.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Variable_Functions/struct_get_from_hash.htm)

<a id="p-9a664611cc30"></a>

## struct_remove_from_hash

Эта функция удаляет переменную, упомянутую данным хешом, из struct.

[Сигнатура и параметры struct_remove_from_hash](../API/Variable_Functions.md#struct_remove_from_hash)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Variable_Functions/struct_remove_from_hash.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Variable_Functions/struct_remove_from_hash.htm)

<a id="p-a35a14c0896d"></a>

## struct_set_from_hash

Эта функция устанавливает значение struct члена, указанного в данном гаше, которое было возвращено по предыдущему звонку на variable_get_hash.

[Сигнатура и параметры struct_set_from_hash](../API/Variable_Functions.md#struct_set_from_hash)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Variable_Functions/struct_set_from_hash.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Variable_Functions/struct_set_from_hash.htm)

<a id="p-cbaf5c95239c"></a>

## typeof

Эта функция возвращает тип данных любой переменной в качестве строки.

[Сигнатура и параметры typeof](../API/Variable_Functions.md#typeof)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Variable_Functions/typeof.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Variable_Functions/typeof.htm)

<a id="p-88dadef42eb8"></a>

## variable_clone

Эта функция клонирует значение, которое вы передаете, и возвращает новый клон.

[Сигнатура и параметры variable_clone](../API/Variable_Functions.md#variable_clone)

Разделы страницы — Usage Notes.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Variable_Functions/variable_clone.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Variable_Functions/variable_clone.htm)

<a id="p-7977fbad7a0a"></a>

## variable_get_hash

Эта функция возвращает хэш для данной строки. Этот хеш может использоваться с struct_get_from_hash и struct_set_from_hash функциями.

[Сигнатура и параметры variable_get_hash](../API/Variable_Functions.md#variable_get_hash)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Variable_Functions/variable_get_hash.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Variable_Functions/variable_get_hash.htm)

<a id="p-1a0228f8b0cc"></a>

## variable_global_exists

С помощью функции можно проверить, существует или нет глобальная переменная. Вы поставляете глобальную переменную имя для проверки как строки (см. пример кода ниже), и функция возвращает true, если глобальная переменная с указанным именем существует или false иначе.

[Сигнатура и параметры variable_global_exists](../API/Variable_Functions.md#variable_global_exists)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Variable_Functions/variable_global_exists.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Variable_Functions/variable_global_exists.htm)

<a id="p-cc9832fd18d2"></a>

## variable_global_get

С помощью функции можно получить значение от заданной глобальной переменной. Вы предлагаете название глобальной переменной для получения значения как строки (см. пример кода ниже), и функция возвращает значение, удерживаемое глобальной переменной или undefined, если переменной не существует.

[Сигнатура и параметры variable_global_get](../API/Variable_Functions.md#variable_global_get)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Variable_Functions/variable_global_get.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Variable_Functions/variable_global_get.htm)

<a id="p-9dae809de0f3"></a>

## variable_global_set

С помощью функции можно установить значение данной глобальной переменной. Вы предлагаете название глобальной переменной для установления значения как строки (см. пример кода ниже), а затем значение для настройки (может быть любым действительным типом данных).

[Сигнатура и параметры variable_global_set](../API/Variable_Functions.md#variable_global_set)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Variable_Functions/variable_global_set.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Variable_Functions/variable_global_set.htm)

<a id="p-d7ef5f3a0202"></a>

## variable_instance_exists

С помощью функции можно проверить, существует ли переменная области охвата объекта или нет. Вы подаете уникальное идентификационное значение объекта (которое может быть найдено из свойств объекта в редакторе комнаты или возвращено, когда вы называете функцию instance_create_layer()), а также имя переменной для проверки как строку (см. пример кода ниже).

[Сигнатура и параметры variable_instance_exists](../API/Variable_Functions.md#variable_instance_exists)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Variable_Functions/variable_instance_exists.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Variable_Functions/variable_instance_exists.htm)

<a id="p-62451b419bb5"></a>

## variable_instance_get

С помощью функции можно получить значение из данной названной переменной. Вы подаете уникальное ID-образное значение объекта (которое может быть найдено из свойств объекта в редакторе комнаты или возвращено, когда вы называете функцию instance_create_layer()), а также имя переменной для получения значения как строки (см. пример кода ниже).

[Сигнатура и параметры variable_instance_get](../API/Variable_Functions.md#variable_instance_get)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Variable_Functions/variable_instance_get.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Variable_Functions/variable_instance_get.htm)

<a id="p-f43d33b72197"></a>

## variable_instance_get_names

С помощью функции можно получить массив, населённый переменными имени объекта для примера объекта или глобальными переменными для игры. Когда вы проходите в идентификаторе объекта, каждая запись в массиве будет строкой переменного имени, которая соответствует переменной области объекта, созданной в примере объекта.

[Сигнатура и параметры variable_instance_get_names](../API/Variable_Functions.md#variable_instance_get_names)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Variable_Functions/variable_instance_get_names.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Variable_Functions/variable_instance_get_names.htm)

<a id="p-f7b0faa50c10"></a>

## variable_instance_names_count

Эта функция возвращает общее число переменных, определенных для случая объекта.

[Сигнатура и параметры variable_instance_names_count](../API/Variable_Functions.md#variable_instance_names_count)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Variable_Functions/variable_instance_names_count.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Variable_Functions/variable_instance_names_count.htm)

<a id="p-cffbffd3411b"></a>

## variable_instance_set

С помощью функции можно установить значение данной переменной в случае объекта. Вы подаете уникальное ID-значение объекта (которое может быть найдено из свойств объекта в редакторе комнаты или возвращено, когда вы называете функцию instance_create_layer()), а также имя переменной для установления значения как строки (см. пример кода ниже), и, наконец, значение для настройки (может быть любым действительным типом данных).

[Сигнатура и параметры variable_instance_set](../API/Variable_Functions.md#variable_instance_set)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Variable_Functions/variable_instance_set.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Variable_Functions/variable_instance_set.htm)

<a id="p-06c9460142b7"></a>

## struct_exists

Эта функция проверяет, существует ли переменная в данном struct или нет. Вы предлагаете struct ссылку на использование, а также переменное имя для проверки как строку (см. пример кода ниже).

[Сигнатура и параметры variable_struct_exists](../API/Variable_Functions.md#variable_struct_exists)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Variable_Functions/variable_struct_exists.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Variable_Functions/variable_struct_exists.htm)

<a id="p-4750c75db2e2"></a>

## struct_get

Эта функция получает значение от указанной переменной в пределах struct.

[Сигнатура и параметры variable_struct_get](../API/Variable_Functions.md#variable_struct_get)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Variable_Functions/variable_struct_get.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Variable_Functions/variable_struct_get.htm)

<a id="p-24fff99e063b"></a>

## struct_get_names

Эта функция возвращает массив с переменными именами из struct.

[Сигнатура и параметры variable_struct_get_names](../API/Variable_Functions.md#variable_struct_get_names)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Variable_Functions/variable_struct_get_names.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Variable_Functions/variable_struct_get_names.htm)

<a id="p-7cfab9cefa68"></a>

## struct_names_count

Эта функция получает общее число переменных, определенных в struct.

[Сигнатура и параметры variable_struct_names_count](../API/Variable_Functions.md#variable_struct_names_count)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Variable_Functions/variable_struct_names_count.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Variable_Functions/variable_struct_names_count.htm)

<a id="p-2fa1861a0dac"></a>

## struct_remove

Эта функция удаляет переменную из struct. Вы поставляете ID struct для удаления переменной из и имени строки переменной, которую нужно удалить.

[Сигнатура и параметры variable_struct_remove](../API/Variable_Functions.md#variable_struct_remove)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Variable_Functions/variable_struct_remove.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Variable_Functions/variable_struct_remove.htm)

<a id="p-ec6bf6a649f2"></a>

## struct_set

С помощью функции можно установить значение данной переменной в struct. Вы подаете ссылку на struct, а также имя переменной для установления значения как строки (см. пример кода ниже), и, наконец, значение для настройки (может быть любым действительным типом данных).

[Сигнатура и параметры variable_struct_set](../API/Variable_Functions.md#variable_struct_set)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Variable_Functions/variable_struct_set.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Variable_Functions/variable_struct_set.htm)
