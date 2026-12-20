# Variable Functions

[Алфавитный указатель](../Функции.md)

## array_all

`array_all(array, function, [offset], [length])` → `Bool`

**Статус** — Pure=`true`.

С помощью функции можно проверить, все ли элементы возвращают true к данному основному. Эта функция позволяет запоминать определение диапазона и обратный порядок.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `array` | `Array` | Обязательный | Ведущая, которая держит массив. |
| `function` | `Function` | Обязательный | Функция, используемая для выполнения проверки. Принимает следующие аргументы (значение, индекс) и должен вернуть булевую. |
| `offset` | `Real` | Необязательный | Отрицательные значения будут подсчитываться от конца массива. По умолчанию до 0. |
| `length` | `Real` | Необязательный | Сколько записей должно быть выполнено. Отрицательные значения будут пересекать массив в обратном порядке. По умолчанию до array_length() - 1. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can check if all of the elements return true to the given predicate. This function allows a custom range definition and reverse order.

`array` — The variable that holds the array.

`function` — The function used to perform the check. Accepts the following arguments (value, index) and should return a boolean.

`offset` — The offset to be used when executing the function. Negative values will count from the end of the array. Defaults to 0.

`length` — On how many entries should the function be executed. Negative values will traverse the array in reverse order. Defaults to array_length() - 1.

</details>

**Особенности применения**

- Эта функция возвращает true, если ваша основная функция возвращает true для всех элементов данного диапазона массива, в противном случае она возвращает false.
- Затем он создает массивные значения и добавляет к ним некоторые числа.

[Карточка темы](../Темы/Variable_Functions.md#p-eca2abab5a47) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Variable_Functions/array_all.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Variable_Functions/array_all.htm)

## array_any

`array_any(array, function, [offset], [length])` → `Bool`

**Статус** — Pure=`true`.

С помощью функции можно проверить, возвращает ли какой-либо элемент true данному основному элементу. Эта функция допускает определение диапазона и обратный порядок.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `array` | `Array` | Обязательный | Ведущая, которая держит массив. |
| `function` | `Function` | Обязательный | Функция, используемая для выполнения проверки. Принимает следующие аргументы (значение, индекс) и должен вернуть булевую. |
| `offset` | `Real` | Необязательный | Отрицательные значения будут подсчитываться от конца массива. По умолчанию до 0. |
| `length` | `Real` | Необязательный | Сколько записей должно быть выполнено. Отрицательные значения будут пересекать массив в обратном порядке. По умолчанию до array_length() - 1. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can check if any of the elements returns true to the given predicate. This function allows a custom range definition and reverse order.

`array` — The variable that holds the array.

`function` — The function used to perform the check. Accepts the following arguments (value, index) and should return a boolean.

`offset` — The offset to be used when executing the function. Negative values will count from the end of the array. Defaults to 0.

`length` — On how many entries should the function be executed. Negative values will traverse the array in reverse order. Defaults to array_length() - 1.

</details>

**Особенности применения**

- Эта функция возвращает true, если основная функция возвращает true по крайней мере для одного из элементов в данном диапазоне массива.
- Это создает массив, содержащий строки фруктовых названий.
- Основная функция _ control_ Apple проверяет, если _val== "яблоко" и возвращает результат.

[Карточка темы](../Темы/Variable_Functions.md#p-532091fbaa69) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Variable_Functions/array_any.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Variable_Functions/array_any.htm)

## array_concat

`array_concat(array0, ...)` → `Array`

**Статус** — Pure=`true`.

С помощью функции можно связать две или более массивов в одну.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `array0` | `Array` | Обязательный | Ведущая, которая держит первый массив. |
| `...` | `Array` | Повторяемый | Ведущая, которая держит Nth select. |

Подсказка имён компилятора — `array_concat(array0,array1,...)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can concatenate two or more arrays into a single one.

`array0` — The variable that holds the first array.

`...` — The variable that holds the nth array.

</details>

[Карточка темы](../Темы/Variable_Functions.md#p-40be68ae7f18) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Variable_Functions/array_concat.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Variable_Functions/array_concat.htm)

## array_contains

`array_contains(array, value, [offset], [length])` → `Bool`

**Статус** — Pure=`true`.

Определяет, включает ли массив определенное значение в свои позиции, возвращая, соответственно, true или false.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `array` | `Array` | Обязательный | Ведущая, которая держит массив. |
| `value` | `Any` | Обязательный | Значение для проверки внутри массива. |
| `offset` | `Real` | Необязательный | Отрицательные значения будут подсчитываться от конца массива. По умолчанию до 0. |
| `length` | `Real` | Необязательный | Сколько записей нужно проверить. Отрицательные значения будут пересекать массив в обратном порядке. По умолчанию до array_length() - 1. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

Determines whether an array includes a certain value among its entries, returning true or false as appropriate.

`array` — The variable that holds the array.

`value` — The value to check inside the array.

`offset` — The offset to be used when looking through the array. Negative values will count from the end of the array. Defaults to 0.

`length` — How many entries should be checked. Negative values will traverse the array in reverse order. Defaults to array_length() - 1.

</details>

**Особенности применения**

- Для проверки того, содержит ли массив не только значение, но и значение, удовлетворяющее определенному состоянию, используйте array_any.

[Карточка темы](../Темы/Variable_Functions.md#p-e451dedb4ca5) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Variable_Functions/array_contains.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Variable_Functions/array_contains.htm)

## array_contains_ext

`array_contains_ext(array, values, [matchAll], [offset], [length])` → `Bool`

**Статус** — Pure=`true`.

Определяет, включает ли массив определенные значения в свои записи, возвращает ли он true или false в зависимости от конкретного случая. Функция не отвечает за порядок.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `array` | `Array` | Обязательный | Ведущая, которая держит массив. |
| `values` | `Array` | Обязательный | Целый ряд значений, которые должны быть найдены внутри выделенного массива. |
| `matchAll` | `Bool` | Необязательный | Должно ли совпадение быть полным частичным. |
| `offset` | `Real` | Необязательный | Отрицательные значения будут подсчитываться от конца массива. По умолчанию до 0. |
| `length` | `Real` | Необязательный | Сколько записей нужно проверить. Отрицательные значения будут пересекать массив в обратном порядке. По умолчанию до array_length() - 1. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

Determines whether an array includes certain values among its entries, returning true or false as appropriate. The function doesn't account for order.

`array` — The variable that holds the array.

`values` — An array of values to be search inside the provided array.

`matchAll` — Whether the match should be complete of partial.

`offset` — The offset to be used when looking through the array. Negative values will count from the end of the array. Defaults to 0.

`length` — How many entries should be checked. Negative values will traverse the array in reverse order. Defaults to array_length() - 1.

</details>

**Особенности применения**

- Для проверки того, содержит ли массив не только значение, но и значение, удовлетворяющее определенному состоянию, используйте array_any.
- В аргументе « Все » определяется, должны ли все значения присутствовать в массиве (правда) или же какое-либо из значений будет иметь значение (ложно).
- Диапазон значений может содержать дубликаты.

[Карточка темы](../Темы/Variable_Functions.md#p-9dae8ebed268) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Variable_Functions/array_contains_ext.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Variable_Functions/array_contains_ext.htm)

## array_copy

`array_copy(dest, dest_index, src, src_index, length)` → `Undefined`

**Статус** — Pure=`false`.

С помощью функции можно копировать все или часть массива в другом массиве в любом положении. Если копируемые данные превышают длину массива назначения, массив будет расширен для принятия данных.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `dest` | `Array` | Обязательный | Скопировать массив. |
| `dest_index` | `Real` | Обязательный | Индекс в массиве для копирования. |
| `src` | `Array` | Обязательный | Скопировать массив. |
| `src_index` | `Real` | Обязательный | Индекс с массивом, который должен начать копировать. |
| `length` | `Real` | Обязательный | Длина (число индексов массива) до копирования. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can copy all or part of an array into another array at any position. If the data being copied exceeds the length of the destination array, the array will be extended to accept the data.

`dest` — The array to copy to.

`dest_index` — The index within the array to copy to.

`src` — The array to copy from.

`src_index` — The index with the array to start copying from.

`length` — The length (number of array indices) to copy.

</details>

**Особенности применения**

- Вы поставляете как массивы источника, так и массивы назначения (оба созданы ранее), а также место в массиве источника для копирования и место в массиве назначения для копирования.
- Эта функция может также использоваться для многомерных массивов, если вы определяете, какое измерение вы хотите скопировать при представлении индекса массива, по этому шаблону:

[Карточка темы](../Темы/Variable_Functions.md#p-bbf4ec9efa1c) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Variable_Functions/array_copy.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Variable_Functions/array_copy.htm)

## array_copy_while

`array_copy_while(array, function, [offset], [length])` → `Array`

**Статус** — Pure=`true`.

С помощью функции можно создать новый массив из элементов текущего массива, пока основной файл будет совпадать. Эта функция позволяет запоминать определение диапазона и обратный порядок.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `array` | `Array` | Обязательный | Ведущая, которая держит массив. |
| `function` | `Function` | Обязательный | Функция, которая будет выполняться для каждого ввода массива. Принимает следующие аргументы (значение, индекс) и должен вернуть булеан. |
| `offset` | `Real` | Необязательный | Отрицательные значения будут подсчитываться от конца массива. По умолчанию до 0. |
| `length` | `Real` | Необязательный | Сколько записей должно быть выполнено. Отрицательные значения будут пересекать массив в обратном порядке. По умолчанию до array_length() - 1. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can create a new array from elements of the current array while the predicate is matched. This function allows a custom range definition and reverse order.

`array` — The variable that holds the array.

`function` — The function to be executed for each array entry. Accepts the following arguments (value, index) and should return a boolean.

`offset` — The offset to be used when executing the function. Negative values will count from the end of the array. Defaults to 0.

`length` — On how many entries should the function be executed. Negative values will traverse the array in reverse order. Defaults to array_length() - 1.

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ Эта функция идентична array_filter с разницей в том, что эта функция прекращает выполнение после первого возвращения основной функции false. С другой стороны, array_filter продолжает проверять элементы, даже после того, как она сталкивается с элементом, по которому основная функция возвращает false.
- Функция прекращает выполнение, как только основная функция возвращается false.

[Карточка темы](../Темы/Variable_Functions.md#p-e79d99624cda) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Variable_Functions/array_copy_while.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Variable_Functions/array_copy_while.htm)

## array_create

`array_create(size, [value])` → `Array[ArgumentIdentity]`

**Статус** — Pure=`true`.

С помощью функции можно создать 1D массив определенного размера. С помощью таких решеток каждая запись будет инициализирована до 0, если только вы не укажете (факультативно) значение инициализации (которое будет иметь более высокие накладные расходы).

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `size` | `Real` | Обязательный | Размер массива для создания. |
| `value` | `ArgumentIdentity` | Необязательный | Значение, которое следует использовать для инициализации всех индексов массива (факультативно). |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can create a 1D array of a given size. Arrays created in this way will have each entry initialised to 0 unless you specify an (optional) initialisation value (which will have a greater performance overhead).

`size` — The size of the array to create.

`value` — The value to use to initialise all array indices (optional).

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ, если значение инициализации представляет собой ссылку (например, struct или массив), каждый элемент массива будет иметь одну и ту же ссылку и, следовательно, ссылку на одну и ту же вещь в памяти из-за того, как GameMaker идентификаторы Значения и ссылки. Для инициализации каждой записи с уникальной копией этого значения вместо ссылки вы можете использовать функцию с array_create_ext.
- Вы говорите функции длину массива для создания, и она возвращает "идентификатор" для массива, который вы можете затем отправить на переменную.
- В случае решеток, созданных таким образом, каждая позиция будет инициализирована до 0, если только не указано (факультативное) значение инициализации.

[Карточка темы](../Темы/Variable_Functions.md#p-16e82f6498b5) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Variable_Functions/array_create.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Variable_Functions/array_create.htm)

## array_create_ext

`array_create_ext(size, function)` → `Array`

**Статус** — Pure=`true`.

С помощью функции можно создать набор определенного размера, и инициализировать каждый элемент с данной функцией.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `size` | `Real` | Обязательный | Размер массива для создания. |
| `function` | `Function` | Обязательный | Функция, которая будет использоваться для инициализации элемента. Принимает следующие аргументы (индекс) и должна вернуть внутреннюю величину элемента. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can create an array of a given size, initialising each element with the provided function.

`size` — The size of the array to create.

`function` — The function to be used for element initialisation. Accepts the following arguments (index) and should return the init value of the element.

</details>

**Особенности применения**

- Используя эту функцию, вы можете инициализировать массив с значениями, которые изменяются в зависимости от индекса массива.
- Затем он использует array_create_ext с функцией f, которая создает массив, заполненный целыми числами от 1 до 100.

[Карточка темы](../Темы/Variable_Functions.md#p-bcac369886c3) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Variable_Functions/array_create_ext.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Variable_Functions/array_create_ext.htm)

## array_delete

`array_delete(array, index, number)` → `Undefined`

**Статус** — Pure=`false`.

С этой функцией можно удалить значение (или значения) из массива в любом заданном положении.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `array` | `Array` | Обязательный | Ведущая, которая держит массив. |
| `index` | `Real` | Обязательный | Индекс (положение) в массиве для удаления значения (значений) с. |
| `number` | `Real` | Обязательный | Число значений, подлежащих исключению. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can delete a value (or values) from an array at any given position.

`array` — The variable that holds the array.

`index` — The index (position) in the array to delete the value(s) from.

`number` — The number of values to delete.

</details>

**Особенности применения**

- Вы предлагаете переменную, которая держит массив, индекс (положение) в массиве для удаления из и число значений для удаления.
- Функция поддерживает определение отрицательных значений индекса и числа элементов, как описано в разделе "Зачет и длина".

[Карточка темы](../Темы/Variable_Functions.md#p-f25a96c0546c) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Variable_Functions/array_delete.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Variable_Functions/array_delete.htm)

## array_equals

`array_equals(array1, array2)` → `Bool`

**Статус** — Pure=`true`.

С помощью функции можно проверить, равны ли две массивы (эквивалентные или одинаковые). Обратите внимание, что это не то же самое, что проверка того, являются ли две массивы одинаковыми, которые не будут проверять, содержат ли эти две массивы эквивалентные значения, но только чтобы посмотреть, относятся ли массивы к одному и тому же первоначальному массиву.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `array1` | `Array` | Обязательный | Индекс первого массива. |
| `array2` | `Array` | Обязательный | Индекс второго массива. |

Подсказка имён компилятора — `array_equals(var1,var2)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can check to see if two arrays are equal (equivalent or the same). Note that this is not the same as checking if two arrays are the same using ==, which will not check to see if the two arrays hold equivalent values, but only to see if the arrays are referencing the same initial array.

`array1` — The index of the first array.

`array2` — The index of the second array.

</details>

**Особенности применения**

- Вы даете два массива для проверки, и функция возвращает true, если они равны (либо эквивалентны, либо одинаковы) или false, если они не равны.
- Проверка производится рекурсивно, т.е. проверяются также и гнезданые массивы.

[Карточка темы](../Темы/Variable_Functions.md#p-964dfe9d6fe4) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Variable_Functions/array_equals.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Variable_Functions/array_equals.htm)

## array_filter

`array_filter(array, function, [offset], [length])` → `Array`

**Статус** — Pure=`true`.

С помощью функции можно создать новый массив с только элементами, которые возвращают true к данному основному. Эта функция позволяет запоминать определение диапазона и обратный порядок.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `array` | `Array` | Обязательный | Ведущая, которая держит массив. |
| `function` | `Function` | Обязательный | Функция, которая будет выполняться в качестве фильтра. Принимает следующие аргументы (значение, индекс) и должен вернуть булевую. |
| `offset` | `Real` | Необязательный | Отрицательные значения будут подсчитываться от конца массива. По умолчанию до 0. |
| `length` | `Real` | Необязательный | Сколько записей должно быть выполнено. Отрицательные значения будут пересекать массив в обратном порядке. По умолчанию до array_length() - 1. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can create a new array with only the elements that return true to the given predicate. This function allows a custom range definition and reverse order.

`array` — The variable that holds the array.

`function` — The function to be executed as filter. Accepts the following arguments (value, index) and should return a boolean.

`offset` — The offset to be used when executing the function. Negative values will count from the end of the array. Defaults to 0.

`length` — On how many entries should the function be executed. Negative values will traverse the array in reverse order. Defaults to array_length() - 1.

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ См. array_copy_while, которая аналогична, но прекращает исполнение после возвращения основной функции в первом пункте false.
- Вы поставляете функцию, которая работает для всех элементов массива.
- Элементы, для которых основная функция возвращает true, включаются в возвращенный массив, а те, которые получают false, игнорируются.
- По умолчанию функция проверяет весь массив.

[Карточка темы](../Темы/Variable_Functions.md#p-9773573e73b9) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Variable_Functions/array_filter.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Variable_Functions/array_filter.htm)

## array_filter_ext

`array_filter_ext(array, function, [offset], [length])` → `Real`

**Статус** — Pure=`false`.

С помощью функции можно мутировать существующий массив для фильтрации элементов, которые возвращают true к данному основному. Эта функция возвращает количество фильтрованных элементов. Отфильтрованные элементы будут добавлены для смещения и порядка по направлению траверза. Эта функция позволяет запоминать определение диапазона и обратный порядок.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `array` | `Array` | Обязательный | Ведущая, которая держит массив. |
| `function` | `Function` | Обязательный | Функция, которая будет выполняться в качестве фильтра. Принимает следующие аргументы (значение, индекс) и должен вернуть булевую. |
| `offset` | `Real` | Необязательный | Отрицательные значения будут подсчитываться от конца массива. По умолчанию до 0. |
| `length` | `Real` | Необязательный | Сколько записей должно быть выполнено. Отрицательные значения будут пересекать массив в обратном порядке. По умолчанию до array_length() - 1. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can mutate an existing array to filter the elements that return true to the given predicate. This function returns the number of filtered elements. The filtered elements will be padded to offset and order by the traversing direction. This function allows a custom range definition and reverse order.

`array` — The variable that holds the array.

`function` — The function to be executed as filter. Accepts the following arguments (value, index) and should return a boolean.

`offset` — The offset to be used when executing the function. Negative values will count from the end of the array. Defaults to 0.

`length` — On how many entries should the function be executed. Negative values will traverse the array in reverse order. Defaults to array_length() - 1.

</details>

**Особенности применения**

- Вы поставляете функцию, которая работает для всех элементов массива.
- Первый элемент, по которому основная функция возвращает true, записывается в индексе, полученном путем смещения, а другие - в последующих индексах (в направлении, указанном знаком параметра длины).
- Эта функция возвращает новое число действительных элементов начиная с данного положения смещения и в направлении, определенном аргументом длины.

[Карточка темы](../Темы/Variable_Functions.md#p-b3184c59b35f) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Variable_Functions/array_filter_ext.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Variable_Functions/array_filter_ext.htm)

## array_find_index

`array_find_index(array, function, [offset], [length])` → `Real`

**Статус** — Pure=`true`.

С помощью функции можно найти индекс первого элемента, который возвращает true к данному основному элементу. Эта функция допускает определение диапазона и обратный порядок.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `array` | `Array` | Обязательный | Ведущая, которая держит массив. |
| `function` | `Function` | Обязательный | Функция, используемая для поиска. Принимает следующие аргументы (значение, индекс) и должен вернуть булеан. |
| `offset` | `Real` | Необязательный | Отрицательные значения будут подсчитываться от конца массива. По умолчанию до 0. |
| `length` | `Real` | Необязательный | Сколько записей должно быть выполнено. Отрицательные значения будут пересекать массив в обратном порядке. По умолчанию до array_length() - 1. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can find the index of the first element that returns true to the given predicate. This function allows a custom range definition and reverse order.

`array` — The variable that holds the array.

`function` — The function used to perform the search. Accepts the following arguments (value, index) and should return a boolean.

`offset` — The offset to be used when executing the function. Negative values will count from the end of the array. Defaults to 0.

`length` — On how many entries should the function be executed. Negative values will traverse the array in reverse order. Defaults to array_length() - 1.

</details>

**Особенности применения**

- TIP Если вы используете смещение 1 и отрицательную длину (в бесконечности), то эта функция будет искать назад от конца массива, по сути, позволяя вам найти последний элемент массива, который удовлетворяет основному соусловию.
- Вы поставляете функцию, которая работает для всех элементов массива.
- Как только основная функция возвращает true для элемента, функция останавливается и возвращает индекс этого элемента.
- Если основной элемент не возвращает true на любом элементе, функция возвращает -1.

[Карточка темы](../Темы/Variable_Functions.md#p-a2ca1a4e827f) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Variable_Functions/array_find_index.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Variable_Functions/array_find_index.htm)

## array_first

`array_first(array)` → `ArgumentIdentity`

**Статус** — Pure=`true`.

С помощью функции можно вернуть первый элемент массива, или undefined, если массив пуст.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `array` | `Array` | Обязательный | Ведущая, которая держит массив. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can return the first element of the array, or undefined if the array is empty.

`array` — The variable that holds the array.

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ Используйте array_shift для удаления первого элемента из массива.

[Карточка темы](../Темы/Variable_Functions.md#p-e3a0f8fde50d) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Variable_Functions/array_first.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Variable_Functions/array_first.htm)

## array_foreach

`array_foreach(array, function, [offset], [length])` → `Undefined`

**Статус** — Pure=`false`.

С помощью функции можно выполнить метод на всех или ряде элементов в массиве. Эта функция позволяет запоминать определение диапазона и обратный порядок.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `array` | `Array` | Обязательный | Ведущая, которая держит массив. |
| `function` | `Function` | Обязательный | Функция, которая будет выполняться для каждого ввода массива. Принимает следующие аргументы (значение, индекс). |
| `offset` | `Real` | Необязательный | Отрицательные значения будут подсчитываться от конца массива. По умолчанию до 0. |
| `length` | `Real` | Необязательный | Сколько записей должно быть выполнено. Отрицательные значения будут пересекать массив в обратном порядке. По умолчанию до array_length() - 1. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can execute a method on all or a range of elements in the array. This function allows a custom range definition and reverse order.

`array` — The variable that holds the array.

`function` — The function to be executed for each array entry. Accepts the following arguments (value, index).

`offset` — The offset to be used when executing the function. Negative values will count from the end of the array. Defaults to 0.

`length` — On how many entries should the function be executed. Negative values will traverse the array in reverse order. Defaults to array_length() - 1.

</details>

**Особенности применения**

- Вы не можете использовать эту функцию для прямого изменения элементов массива, т.е. посредством записи элемента = значение; в функции. Вы можете внести изменения, если элемент массива ссылается на что-то другое (например, когда элемент массива сам по себе является массивом или struct).
- Затем она определяет временную функцию x_to_index, которая принимает элемент и индекс, и устанавливает элемент x к этому индексу.

[Карточка темы](../Темы/Variable_Functions.md#p-7ed5cce0036a) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Variable_Functions/array_foreach.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Variable_Functions/array_foreach.htm)

## array_get

`array_get(array, index)` → `Any`

**Статус** — Pure=`true`.

С помощью функции можно получить значение из индекса в массиве. Заметьте, что если индекс массива не установлен, то игра разобьётся с ошибкой.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `array` | `Array` | Обязательный | Ведущая, которая держит массив. |
| `index` | `Real` | Обязательный | Индекс массива для получения значения. |

Подсказка имён компилятора — `array_get(variable,index)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can retrieve the value from an index in an array. Note that if the array index given is out of bounds then the game will crash with an error.

`array` — The variable that holds the array.

`index` — The index of the array to get the value from.

</details>

[Карточка темы](../Темы/Variable_Functions.md#p-9e8094318689) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Variable_Functions/array_get.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Variable_Functions/array_get.htm)

## array_get_index

`array_get_index(array, value, [offset], [length])` → `Real`

**Статус** — Pure=`true`.

Эта функция возвращает первый индекс, при котором данный элемент может быть найден в массиве (или подразделе). Если значение не найдено, функция возвращает -1.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `array` | `Array` | Обязательный | Ведущая, которая держит массив. |
| `value` | `Any` | Обязательный | Цена поиска. |
| `offset` | `Real` | Необязательный | Отрицательные значения будут подсчитываться от конца массива. По умолчанию до 0. |
| `length` | `Real` | Необязательный | Сколько записей нужно искать. Отрицательные значения будут пересекать массив в обратном порядке. По умолчанию до array_length() - 1. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function returns the first index at which a given element can be found in the array (or subsection). If the value is not found the function returns -1.

`array` — The variable that holds the array.

`value` — The value to search for.

`offset` — The offset to be used when searching the array. Negative values will count from the end of the array. Defaults to 0.

`length` — How many entries should be searched. Negative values will traverse the array in reverse order. Defaults to array_length() - 1.

</details>

**Особенности применения**

- TIP Если вы ищете индекс первого массивного элемента, который удовлетворяет условиям, используйте array_find_index.
- В факультативном порядке для определения диапазона массива, в котором можно искать, может быть предусмотрен параметр смещения и длины.
- Если значение не найдено, -1 возвращается.

[Карточка темы](../Темы/Variable_Functions.md#p-b2a27ee6bf9c) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Variable_Functions/array_get_index.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Variable_Functions/array_get_index.htm)

## array_height_2d

`array_height_2d(variable)` → `Real`

**Статус** — устаревшее объявление, Pure=`true`.

ВРЕМЯ! Эта функция депретируется (и заменяется на array_length()), поскольку массивы уже не ограничиваются только 1 или 2 измерениями, и как таковая эта функция предоставляется только для поддержки унаследованных проектов.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `variable` | `Array` | Обязательный | Проверяемая переменная. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>



</details>

**Особенности применения**

- С помощью функции можно получить высоту (число вложений) первого измерения 2D массива.

[Карточка темы](../Темы/Variable_Functions.md#p-4080f45213ed) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Variable_Functions/array_height_2d.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Variable_Functions/array_height_2d.htm)

## array_insert

`array_insert(array, index, ...)` → `Undefined`

**Статус** — Pure=`false`.

С помощью функции можно вставить значение (или значения) в массив в любом заданном положении.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `array` | `Array` | Обязательный | Ведущая, которая держит массив. |
| `index` | `Real` | Обязательный | Индекс (положение) в массиве для включения значения (значений) |
| `...` | `ArgumentIdentity` | Повторяемый | Значение, которое следует вставить |

Подсказка имён компилятора — `array_insert(array,index,val,...)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can insert a value (or values) into an array at any given position.

`array` — The variable that holds the array.

`index` — The index (position) in the array to insert the value(s)

`...` — The value to insert

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ, если данный индекс не соответствует длине массива, значения добавляются в данном индексе, и любые пустые слоты в массиве между его последним значением и вставленными значениями устанавливаются по умолчанию на 0.
- Вы предоставляете массив, индекс (положение) в массиве для вставки в, а также по крайней мере одно значение для вставки, хотя вы можете факультативно представить дополнительные аргументы и все они будут вставлены в массив в последовательном порядке из данного индекса.

[Карточка темы](../Темы/Variable_Functions.md#p-a83585219a38) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Variable_Functions/array_insert.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Variable_Functions/array_insert.htm)

## array_intersection

`array_intersection(array0, ...)` → `Array`

**Статус** — Pure=`true`.

С помощью функции можно создать набор элементов, общих для всех входных массивов, удаляя дубликаты.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `array0` | `Array` | Обязательный | Ведущая, которая держит первый массив. |
| `...` | `Array` | Повторяемый | Ведущая, которая держит Nth select. |

Подсказка имён компилятора — `array_intersection(array0,array1,...)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can create an array of elements common to all the input arrays, removing duplicates.

`array0` — The variable that holds the first array.

`...` — The variable that holds the nth array.

</details>

**Особенности применения**

- Функция также удаляет все дублиации, найденные на перекрестке, поэтому она возвращает только уникальные значения.
- Диапазон_аррай_пересекаемого будет установлен на [1, 7], поскольку это уникальные значения, присутствующие во всех трех массивах.

[Карточка темы](../Темы/Variable_Functions.md#p-20961cd70d7e) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Variable_Functions/array_intersection.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Variable_Functions/array_intersection.htm)

## array_last

`array_last(array)` → `ArgumentIdentity`

**Статус** — Pure=`true`.

С помощью функции можно вернуть последний элемент массива, или undefined, если массив пуст.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `array` | `Array` | Обязательный | Ведущая, которая держит массив. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can return the last element of the array, or undefined if the array is empty.

`array` — The variable that holds the array.

</details>

**Особенности применения**

- Эта функция не изменяет массив.

[Карточка темы](../Темы/Variable_Functions.md#p-ef951ea29351) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Variable_Functions/array_last.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Variable_Functions/array_last.htm)

## array_length

`array_length(array)` → `Real`

**Статус** — Pure=`true`.

Возвращает число элементов переданного массива. Для непустого массива последний допустимый индекс на единицу меньше результата.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `array` | `Array` | Обязательный | Указатель массива для проверки. |

Подсказка имён компилятора — `array_length(variable)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can get the length (number of entries) of an array dimension. This function can also be used for multi-dimensional arrays, as long as you specify which dimension you want to get the length of when you supply the array index.

`array` — The index of the array to check.

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ Функция возвращает 0 на случай, если тип данных, не являющийся Аррей, будет передан ей.
- Вы поставляете массив и функция возвращает целое значение, представляющее число входов, в которое входит массив.

[Карточка темы](../Темы/Variable_Functions.md#p-96767dfe76fb) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Variable_Functions/array_length.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Variable_Functions/array_length.htm)

## array_length_1d

`array_length_1d(variable)` → `Real`

**Статус** — устаревшее объявление, Pure=`true`.

ВРЕМЯ! Эта функция депретируется (и заменяется на array_length()), поскольку массивы уже не ограничиваются только 1 или 2 измерениями, и как таковая эта функция предоставляется только для поддержки унаследованных проектов.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `variable` | `Array` | Обязательный | Проверяемая переменная. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>



</details>

**Особенности применения**

- : Если массив имеет более 32 000 записей, то эта функция возвращает ошибочное значение и не должна использоваться.
- С помощью функции можно получить длину (число вписок) 1D массива.

[Карточка темы](../Темы/Variable_Functions.md#p-7a0ab6b57cc0) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Variable_Functions/array_length_1d.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Variable_Functions/array_length_1d.htm)

## array_length_2d

`array_length_2d(variable, index)` → `Real`

**Статус** — устаревшее объявление, Pure=`true`.

ВРЕМЯ! Эта функция депретируется (и заменяется на array_length()), поскольку массивы уже не ограничиваются только 1 или 2 измерениями, и как таковая эта функция предоставляется только для поддержки унаследованных проектов.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `variable` | `Array` | Обязательный | Проверяемая переменная. |
| `index` | `Real` | Обязательный | Индекс элемента. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>



</details>

**Особенности применения**

- С помощью функции можно получить длину (число вложений) второго измерения массива.

[Карточка темы](../Темы/Variable_Functions.md#p-76564cdce5b9) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Variable_Functions/array_length_2d.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Variable_Functions/array_length_2d.htm)

## array_map

`array_map(array, function, [offset], [length])` → `Array`

**Статус** — Pure=`true`.

С помощью функции можно создать новый массив, отражая текущие элементы массива с помощью данного основного параметра. Эта функция позволяет запоминать определение диапазона и обратный порядок.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `array` | `Array` | Обязательный | Ведущая, которая держит массив. |
| `function` | `Function` | Обязательный | Функция, которая будет выполняться для составления карт значений. Принимает следующие аргументы (значение, индекс) и должна вернуть отражаемое значение. |
| `offset` | `Real` | Необязательный | Отрицательные значения будут подсчитываться от конца массива. По умолчанию до 0. |
| `length` | `Real` | Необязательный | Сколько записей должно быть выполнено. Отрицательные значения будут пересекать массив в обратном порядке. По умолчанию до array_length() - 1. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can create a new array by mapping the current array elements using the given predicate. This function allows a custom range definition and reverse order.

`array` — The variable that holds the array.

`function` — The function to be executed for mapping the values. Accepts the following arguments (value, index) and should return the mapped value.

`offset` — The offset to be used when executing the function. Negative values will count from the end of the array. Defaults to 0.

`length` — On how many entries should the function be executed. Negative values will traverse the array in reverse order. Defaults to array_length() - 1.

</details>

**Особенности применения**

- Вы предоставляете массив и метод звонка, который требуется для каждого элемента данного массива.
- После выполнения вызова для всех элементов модифицированный массив (или затронутый диапазон) возвращается в качестве нового массива.

[Карточка темы](../Темы/Variable_Functions.md#p-da348d5f6bd4) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Variable_Functions/array_map.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Variable_Functions/array_map.htm)

## array_map_ext

`array_map_ext(array, function, [offset], [length])` → `Real`

**Статус** — Pure=`false`.

С помощью функции можно мутировать существующий массив путем отображения значений элементов с помощью данного основного элемента. Эта функция возвращает количество картированных элементов. Картографические элементы сохранят свое первоначальное положение на массиве. Эта функция позволяет запоминать определение диапазона и последовательность.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `array` | `Array` | Обязательный | Ведущая, которая держит массив. |
| `function` | `Function` | Обязательный | Функция, которая будет выполняться для составления карт значений. Принимает следующие аргументы (значение, индекс) и должна вернуть отражаемое значение. |
| `offset` | `Real` | Необязательный | Отрицательные значения будут подсчитываться от конца массива. По умолчанию до 0. |
| `length` | `Real` | Необязательный | Сколько записей должно быть выполнено. Отрицательные значения будут пересекать массив в обратном порядке. По умолчанию до array_length() - 1. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can mutate an existing array by mapping the element values using the given predicate. This function returns the number of mapped elements. The mapped elements will keep their original position on the array. This function allows a custom range definition and reverse order.

`array` — The variable that holds the array.

`function` — The function to be executed for mapping the values. Accepts the following arguments (value, index) and should return the mapped value.

`offset` — The offset to be used when executing the function. Negative values will count from the end of the array. Defaults to 0.

`length` — On how many entries should the function be executed. Negative values will traverse the array in reverse order. Defaults to array_length() - 1.

</details>

**Особенности применения**

- Вы поставляете функцию звонка, которая работает для всех элементов в массиве.
- Эта функция возвращает новое число действительных элементов начиная с данного положения смещения и в направлении, определенном аргументом длины.

[Карточка темы](../Темы/Variable_Functions.md#p-f6be23eadc2d) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Variable_Functions/array_map_ext.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Variable_Functions/array_map_ext.htm)

## array_pop

`array_pop(array)` → `ArgumentIdentity`

**Статус** — Pure=`false`.

Удаляет последний элемент переданного массива и возвращает его. Для пустого массива результат равен undefined.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `array` | `Array` | Обязательный | Ведущая, которая держит массив. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will remove the last element in the given array and return its value. If the array is empty undefined is returned.

`array` — The variable that holds the array.

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ Прочитать только последний элемент в массиве без его удаления, использовать array_last.
- Функция работает точно так же, как array_shift, но удаляет и возвращает последний элемент вместо первого.

[Карточка темы](../Темы/Variable_Functions.md#p-decc87ad51c2) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Variable_Functions/array_pop.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Variable_Functions/array_pop.htm)

## array_push

`array_push(array, ...)` → `Undefined`

**Статус** — Pure=`false`.

Добавляет одно или несколько значений в конец переданного массива. Значения располагаются в порядке следования аргументов.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `array` | `Array` | Обязательный | Ведущая, которая держит массив. |
| `...` | `ArgumentIdentity` | Повторяемый | Значение (или значения), которое нужно для того, чтобы нажать на конец массива |

Подсказка имён компилятора — `array_push(array,val,...)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can push a value (or values) onto the end of an array without having to know the length of the array.

`array` — The variable that holds the array.

`...` — The value (or values) to push onto the end of the array

</details>

[Карточка темы](../Темы/Variable_Functions.md#p-a780744ceec9) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Variable_Functions/array_push.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Variable_Functions/array_push.htm)

## array_reduce

`array_reduce(array, function, [init], [offset], [length])` → `Any`

**Статус** — Pure=`true`.

Обрабатывает элементы массива функцией обратного вызова и накапливает результат. Значение, возвращённое для одного элемента, передаётся при обработке следующего.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `array` | `Array` | Обязательный | Ведущая, которая держит массив. |
| `function` | `Function` | Обязательный | Функция, которая будет выполняться для каждого ввода массива. Принимает следующие аргументы (прев, значение, индекс) и должен вернуть новый "prev". |
| `init` | `Any` | Необязательный | Первоначальное значение, которое должно использоваться для предыдущего элемента. Если будет допущена первая итерация, то будут пропущены по умолчанию [выключены] массива. |
| `offset` | `Real` | Необязательный | Отрицательные значения будут подсчитываться от конца массива. По умолчанию до 0. |
| `length` | `Real` | Необязательный | Сколько записей должно быть выполнено. Отрицательные значения будут пересекать массив в обратном порядке. По умолчанию до array_length() - 1. |

Подсказка имён компилятора — `array_reduce(array,function,[init_value],[offset],[length])`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can traverse the array/range performing a cumulative operation on its elements. This function allows a custom range definition and reverse order.

`array` — The variable that holds the array.

`function` — The function to be executed for each array entry. Accepts the following arguments (prev, value, index) and should return a new 'prev'.

`init` — The initial value to be used for the previous element. Defaults to array[offset], if ommitted first iteration will be skipped.

`offset` — The offset to be used when executing the function. Negative values will count from the end of the array. Defaults to 0.

`length` — On how many entries should the function be executed. Negative values will traverse the array in reverse order. Defaults to array_length() - 1.

</details>

**Особенности применения**

- Вы поставляете метод звонка, который работает для каждого элемента данного массива.
- Первый раз, когда называется эта функция обратной связи, ее предыдущий аргумент установлен на значение первого массивного элемента (или элемента при заданном переключении), и первая итерация диапазона диапазонов пропущена, что означает, что звонки начинаются со второго элемента данного диапазона.
- Если вы поставите параметр встроенной функции, первая итерация не будет пропущена, и предыдущий параметр для вызова первого элемента будет установлен на значение в интах, которое вы передали.

[Карточка темы](../Темы/Variable_Functions.md#p-79b299a39b88) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Variable_Functions/array_reduce.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Variable_Functions/array_reduce.htm)

## array_resize

`array_resize(array, new_size)` → `Undefined`

**Статус** — Pure=`false`.

С помощью функции можно переоформить размер существующего массива на новый размер. Обратите внимание, что эта функция предназначена для изменения массива до меньшей длины, так как вы можете изменить размер просто путем установки нового индекса в массиве. Если вы используете его для размера массива, то любые новые индексы будут установлены по умолчанию на 0.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `array` | `Array` | Обязательный | Индекс массива для изменения размера. |
| `new_size` | `Real` | Обязательный | Новый размер массива (полный, начиная с 0). |

Подсказка имён компилятора — `array_resize(variable,newsize)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can resize an existing array dimension to a new size. Note that this function is designed for resizing an array down to a smaller length as you can resize up by simply setting a new index in the array. If you do use it to size up an array, any new indices will be set to the default value of 0.

`array` — The index of the array to resize.

`new_size` — The new size for the array (an integer, starting from 0).

</details>

**Особенности применения**

- Эта функция может также использоваться для многомерных массивов, если вы определяете, какое измерение вы хотите изменить размер, когда вы подаете индекс массива, следуя этому шаблону:
- Код указывает, что только первое слот второго измерения умножается, поскольку слоты в любом конкретном измерении массива не взаимосвязаны и могут иметь разные размеры; например:
- В вышеуказанном коде длина второго измерения массива составляет 10 в первом слоте, а 22 во втором слоте.

[Карточка темы](../Темы/Variable_Functions.md#p-d2215b3d4a8d) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Variable_Functions/array_resize.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Variable_Functions/array_resize.htm)

## array_reverse

`array_reverse(array, [offset], [length])` → `Array`

**Статус** — Pure=`true`.

С помощью функции можно создать новый массив с элементами в обратном порядке. Эта функция позволяет определить диапазон.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `array` | `Array` | Обязательный | Ведущая, которая держит массив. |
| `offset` | `Real` | Необязательный | Отрицательные значения будут подсчитываться от конца массива. По умолчанию до 0. |
| `length` | `Real` | Необязательный | Сколько записей должно быть выполнено. Отрицательные значения будут пересекать массив в обратном порядке. По умолчанию до array_length() - 1. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can create a new array with the elements in reverse order. This function allows a custom range definition.

`array` — The variable that holds the array.

`offset` — The offset to be used when executing the function. Negative values will count from the end of the array. Defaults to 0.

`length` — On how many entries should the function be executed. Negative values will traverse the array in reverse order. Defaults to array_length() - 1.

</details>

**Особенности применения**

- Вы также можете обратить только часть массива, поставив значения Смещен и Длина.

[Карточка темы](../Темы/Variable_Functions.md#p-f79ebefe5b7f) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Variable_Functions/array_reverse.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Variable_Functions/array_reverse.htm)

## array_reverse_ext

`array_reverse_ext(array, [offset], [length])` → `Real`

**Статус** — Pure=`false`.

С помощью функции можно мутировать существующий массив, переворачивающий порядок элементов. Эта функция возвращает количество перевернутых элементов. Эта функция позволяет запоминать определение диапазона.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `array` | `Array` | Обязательный | Ведущая, которая держит массив. |
| `offset` | `Real` | Необязательный | Отрицательные значения будут подсчитываться от конца массива. По умолчанию до 0. |
| `length` | `Real` | Необязательный | Сколько записей должно быть выполнено. Отрицательные значения будут пересекать массив в обратном порядке. По умолчанию до array_length() - 1. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can mutate an existing array reversing the elements order. This function returns the number of reversed elements. This function allows a custom range definition.

`array` — The variable that holds the array.

`offset` — The offset to be used when executing the function. Negative values will count from the end of the array. Defaults to 0.

`length` — On how many entries should the function be executed. Negative values will traverse the array in reverse order. Defaults to array_length() - 1.

</details>

**Особенности применения**

- По умолчанию, он переворачивает весь массив.
- Функция возвращает количество элементов, которые были изменены в массиве.

[Карточка темы](../Темы/Variable_Functions.md#p-518f5788ec79) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Variable_Functions/array_reverse_ext.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Variable_Functions/array_reverse_ext.htm)

## array_set

`array_set(array, index, value)` → `Undefined`

**Статус** — Pure=`false`.

С помощью функции можно установить значение индекса в массиве к значению. Эта функция может также использоваться для многомерных массивов, если вы определяете какое измерение вы хотите установить при постановке индекса массива.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `array` | `Array` | Обязательный | Ведущая, которая держит массив. |
| `index` | `Real` | Обязательный | Индекс массива для установления значения. |
| `value` | `Any` | Обязательный | Значение для установки. |

Подсказка имён компилятора — `array_set(variable,index,val)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can set the value of an index in an array to a value. This function can also be used for multi-dimensional arrays, as long as you specify which dimension you want to set when you supply the array index.

`array` — The variable that holds the array.

`index` — The index of the array to set the value for.

`value` — The value to set.

</details>

[Карточка темы](../Темы/Variable_Functions.md#p-41fc4f8b2287) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Variable_Functions/array_set.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Variable_Functions/array_set.htm)

## array_shift

`array_shift(array)` → `ArgumentIdentity`

**Статус** — Pure=`false`.

Эта функция удалит первый элемент в данном массиве и возвратит его значение. Если массив пуст undefined, будет возвращен.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `array` | `Array` | Обязательный | Ведущая, которая держит массив. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will remove the first element in the given array and return its value. If the array is empty undefined is returned.

`array` — The variable that holds the array.

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ Используйте array_first для получения первого элемента без удаления его из массива.
- В силу этого все другие элементы переносятся на левое место, т.е. значение при индексе 0 удаляется, значение при индексе 1 переходит к индексу 0, значение при индексе 2 переходит к индексу 1 и т.д.
- Функция работает точно так же, как array_pop, но удаляет и возвращает первый элемент вместо последнего.

[Карточка темы](../Темы/Variable_Functions.md#p-7e7f40db1ab6) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Variable_Functions/array_shift.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Variable_Functions/array_shift.htm)

## array_shuffle

`array_shuffle(array, [offset], [length])` → `Array`

**Статус** — Pure=`true`.

С помощью функции можно перетасовать массив (или подраздел), новый массив возвращается, который является копией оригинала с заглушенными позициями.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `array` | `Array` | Обязательный | Ведущая, которая держит массив. |
| `offset` | `Real` | Необязательный | Отрицательные значения будут подсчитываться от конца массива. По умолчанию до 0. |
| `length` | `Real` | Необязательный | Сколько записей должно быть перемешано. По умолчанию array_length() - 1. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can shuffle an array (or subsection), a new array is returned that is a copy of the original with the entries shuffled.

`array` — The variable that holds the array.

`offset` — The offset to be used when shuffling the array. Negative values will count from the end of the array. Defaults to 0.

`length` — How many entries should be shuffled. Defaults to array_length() - 1.

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ Функция, изменяющая первоначальный массив, см. array_shuffle_ext.
- Эта функция переталкивает элементы в одни и те же позиции каждый раз, когда игра запускается снова из-за того, что GameMaker генерирует один и тот же первоначальный случайный семечко каждый раз, чтобы сделать отладочный код намного легче. Чтобы избежать использования этого поведения, использование случайности в начале игры.
- Когда будет предоставлено значение "зачет и длина", возвращенный массив будет иметь такое же число элементов, как и в диапазоне оригинального массива, которое будет определено этими значениями.

[Карточка темы](../Темы/Variable_Functions.md#p-6e08fc206f1a) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Variable_Functions/array_shuffle.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Variable_Functions/array_shuffle.htm)

## array_shuffle_ext

`array_shuffle_ext(array, [offset], [length])` → `Undefined`

**Статус** — Pure=`false`.

С помощью функции можно перетасовать массив (или подраздел) на место, и ничего не возвращается.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `array` | `Array` | Обязательный | Ведущая, которая держит массив. |
| `offset` | `Real` | Необязательный | Отрицательные значения будут подсчитываться от конца массива. По умолчанию до 0. |
| `length` | `Real` | Необязательный | Сколько записей должно быть перемешано. Отрицательные значения будут пересекать массив в обратном порядке. По умолчанию до array_length() - 1. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can shuffle an array (or subsection) in place, nothing is returned.

`array` — The variable that holds the array.

`offset` — The offset to be used when shuffling the array. Negative values will count from the end of the array. Defaults to 0.

`length` — How many entries should be shuffled. Negative values will traverse the array in reverse order. Defaults to array_length() - 1.

</details>

**Особенности применения**

- Эта функция переталкивает элементы в одни и те же позиции каждый раз, когда игра запускается снова из-за того, что GameMaker генерирует один и тот же первоначальный случайный семечко каждый раз, чтобы сделать отладочный код намного легче. Чтобы избежать использования этого поведения, использование случайности в начале игры.

[Карточка темы](../Темы/Variable_Functions.md#p-64acd8c164fd) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Variable_Functions/array_shuffle_ext.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Variable_Functions/array_shuffle_ext.htm)

## array_sort

`array_sort(array, sorttype_or_function)` → `Undefined`

**Статус** — Pure=`false`.

С этой функцией можно сортировать массив в порядке восхождения или нисхода или использовать заказную функцию для определения порядка сортировки.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `array` | `Array` | Обязательный | Ведущая, которая держит массив. |
| `sorttype_or_function` | `Any` | Обязательный | Тип (true для восхождения или false для нисхода) или ссылка на функцию для сортировки. |

Подсказка имён компилятора — `array_sort(array,sortType_or_function)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can sort an array in ascending order or descending order or using a custom function to define the sort order.

`array` — The variable that holds the array.

`sorttype_or_function` — The sort type (true for ascending or false for descending) or a function reference to use for sorting.

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ Значение, возвращаемое вашей традиционной функцией, должно быть целым. Значения точки плавления менее 1 будут читаться как 0, поэтому вы должны использовать sign() или round(), если ваша функция работает с значениями точки плавания.
- ПРИМЕЧАНИЕ Когда ваша запатентованная функция возвращает 0 для пары элементов (или пара равна при использовании восхода/опущенного порядка), порядок этой пары может не быть сохранен, поскольку используемый алгоритм сортировки (qsort) не является стабильным.
- Эта функция изменит содержимое изначального массива, который был поставлен.
- Если вы используете функцию сортировки, то для этого необходимо использовать два аргумента, которые будут получать значения текущего и следующего элементов соответственно.

[Карточка темы](../Темы/Variable_Functions.md#p-0c28cbcd80f5) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Variable_Functions/array_sort.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Variable_Functions/array_sort.htm)

## array_union

`array_union(array0, ...)` → `Array`

**Статус** — Pure=`true`.

С помощью функции можно объединить два или более массивов в один, удалить дубликаты.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `array0` | `Array` | Обязательный | Ведущая, которая держит первый массив. |
| `...` | `Array` | Повторяемый | Ведущая, которая держит Nth select. |

Подсказка имён компилятора — `array_union(array0,array1,...)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can join two or more arrays into a single one, removing the duplicates.

`array0` — The variable that holds the first array.

`...` — The variable that holds the nth array.

</details>

[Карточка темы](../Темы/Variable_Functions.md#p-f325f1019e27) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Variable_Functions/array_union.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Variable_Functions/array_union.htm)

## array_unique

`array_unique(array, [offset], [length])` → `Array`

**Статус** — Pure=`true`.

С помощью функции можно создать новый массив с только уникальными значениями. Эта функция позволяет запоминать определение диапазона и обратный порядок.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `array` | `Array` | Обязательный | Ведущая, которая держит массив. |
| `offset` | `Real` | Необязательный | Отрицательные значения будут подсчитываться от конца массива. По умолчанию до 0. |
| `length` | `Real` | Необязательный | Сколько записей должно быть выполнено. Отрицательные значения будут пересекать массив в обратном порядке. По умолчанию до array_length() - 1. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can create a new array with only unique values. This function allows a custom range definition and reverse order.

`array` — The variable that holds the array.

`offset` — The offset to be used when executing the function. Negative values will count from the end of the array. Defaults to 0.

`length` — On how many entries should the function be executed. Negative values will traverse the array in reverse order. Defaults to array_length() - 1.

</details>

**Особенности применения**

- Затем он звонит array_unique и хранит результат в временной переменной values_unique.

[Карточка темы](../Темы/Variable_Functions.md#p-6d0b31b98cb8) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Variable_Functions/array_unique.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Variable_Functions/array_unique.htm)

## array_unique_ext

`array_unique_ext(array, [offset], [length])` → `Real`

**Статус** — Pure=`false`.

С помощью функции можно мутировать существующий массив с только уникальным значением. Эта функция возвращает количество уникальных элементов. Картографические элементы будут дополнены для смещения и порядка по направлению траверс. Эта функция позволяет запоминать определение диапазона и обратное последовательность.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `array` | `Array` | Обязательный | Ведущая, которая держит массив. |
| `offset` | `Real` | Необязательный | Отрицательные значения будут подсчитываться от конца массива. По умолчанию до 0. |
| `length` | `Real` | Необязательный | Сколько записей должно быть выполнено. Отрицательные значения будут пересекать массив в обратном порядке. По умолчанию до array_length() - 1. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can mutate an existing array with only unique value. This function returns the number of unique elements. The mapped elements will be padded to offset and order by the traversing direction. This function allows a custom range definition and reverse order.

`array` — The variable that holds the array.

`offset` — The offset to be used when executing the function. Negative values will count from the end of the array. Defaults to 0.

`length` — On how many entries should the function be executed. Negative values will traverse the array in reverse order. Defaults to array_length() - 1.

</details>

**Особенности применения**

- Функция будет изменять массив, начиная с смещения, записывать только уникальные значения, которые он находит в массиве, и игнорировать дубликаты.
- Он возвращает количество элементов, записанных обратно в массив.

[Карточка темы](../Темы/Variable_Functions.md#p-bfd2a7bc4fb3) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Variable_Functions/array_unique_ext.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Variable_Functions/array_unique_ext.htm)

## bool

`bool(n)` → `Bool`

**Статус** — Pure=`true`.

Эта функция попытается преобразовать данное значение в булевый тип данных, где это значение будет возвращено как true, если оно превышает 0,5 и false в противном случае.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `n` | `Any` | Обязательный | Значение для преобразования. |

Подсказка имён компилятора — `bool(val)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will attempt to convert a given value into a boolean data type, where the value will be returned as true if it is greater than 0.5 and false otherwise.

`n` — The value to convert.

</details>

[Карточка темы](../Темы/Variable_Functions.md#p-c0cf9d878fb4) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Variable_Functions/bool.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Variable_Functions/bool.htm)

## handle_parse

`handle_parse(value_string)` → `Asset`

**Статус** — Pure=`true`.

Эта функция попытается преобразовать строку в тип идентификатора, который будет использоваться, когда идентификатор преобразуется в строку и вы хотите пересчитать его обратно. Примечание: подтверждение обратного значения не производится, поэтому он не гарантирован.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `value_string` | `String` | Обязательный | Строка, чтобы обратить. |

Подсказка имён компилятора — `handle_parse(val_string)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will attempt to convert a string into a handle data type, to be used when a handle has been converted to a string and you want to convert it back. Note: No validation is done on the value returned so it is not guaranteed to be valid.

`value_string` — The string to convert.

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ Вы можете использовать строку, чтобы получить изображение строк идентификатора и реальный, чтобы получить индексный номер, который он содержит.
- Идентификатор представлен в строке с таким форматом: .

[Карточка темы](../Темы/Variable_Functions.md#p-8e5b96dbd1f4) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Variable_Functions/handle.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Variable_Functions/handle.htm)

## instanceof

`instanceof(struct)` → `String`

**Статус** — Pure=`true`.

Функция служит для получения имени функции, которая была использована для создания struct, когда struct был создан с помощью функции конструктора и нового оператора. Функция возвращает либо строку с именем функции, либо undefined. Обратите внимание, что если вы пройдете функцию с буквой struct, то она просто возвратит строку "struct". Эта функция также может быть использована для проверки того, является ли ссылка struct слабой или нет, и в этом случае функция возвратит строку "слабый" вместо названия функции, которая создала struct для дополнительной информации, см. функцию weak_ref_create()).

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `struct` | `Struct` | Обязательный | Ссылка на использование struct. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to get the name of the function that was used to create a struct when the struct was created using a constructor function and the new operator. The function will return either a string with the function name or undefined. Note that if you pass the function a struct literal it will simply return the string "struct". This function can also be used to check if a struct reference is a weak reference or not, in which case the function will return the string "weakref" instead of the name of the function that created the struct for more information, see the function weak_ref_create()).

`struct` — The struct reference to use.

</details>

**Особенности применения**

- TIP Рекомендуется использовать is_instanceof, чтобы проверить строитель struct, поскольку он дополнительно позволяет вам проверять с помощью исходных строительниц (т.е. строительные компании, которые могут быть унаследованы от struct). is_instanceof также позволяет вам проверить использование ссылки на функцию строительницы непосредственно вместо струн.
- В этом примере мы должны сначала определить функцию, которая будет использоваться в качестве конструктора для нашего struct.
- Затем эта функция может использоваться вместе с новым оператором для создания struct и наложения ее переменными, установленными значениями аргументов, используемых в функции:

[Карточка темы](../Темы/Variable_Functions.md#p-42cd2f301f67) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Variable_Functions/instanceof.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Variable_Functions/instanceof.htm)

## int64

`int64(val)` → `Real`

**Статус** — Pure=`true`.

Эта функция попытается преобразовать данное значение в 64 битное целое, где значение должно быть либо реальным, струной, инт64, ин-32 или pt. Все остальное приведет к крушению игры с сообщением об ошибке.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `val` | `Any` | Обязательный | Значение для преобразования. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will attempt to convert a given value into a 64bit integer, where the value must be either a real, a string, an int64, an int32, or a ptr. Anything else will cause the game to crash with an error message.

`val` — The value to convert.

</details>

[Карточка темы](../Темы/Variable_Functions.md#p-9db8e8c1a193) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Variable_Functions/int64.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Variable_Functions/int64.htm)

## is_array

`is_array(n)` → `Bool`

**Статус** — Pure=`true`.

Эта функция может использоваться для проверки и определения того, содержит ли переменная массив (true) или нет (false).

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `n` | `Any` | Обязательный | Переносчик для проверки. |

Подсказка имён компилятора — `is_array(val)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to check and see if a variable holds an array (true) or not (false).

`n` — The variable to check.

</details>

[Карточка темы](../Темы/Variable_Functions.md#p-0d4decb6477c) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Variable_Functions/is_array.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Variable_Functions/is_array.htm)

## is_bool

`is_bool(n)` → `Bool`

**Статус** — Pure=`true`.

Эта функция возвращает, является ли та или иная переменная булевым (true или false) или нет.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `n` | `Any` | Обязательный | Спорить надо. |

Подсказка имён компилятора — `is_bool(val)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function returns whether a given variable is a boolean (true or false) or not.

`n` — The argument to check.

</details>

[Карточка темы](../Темы/Variable_Functions.md#p-6d9d942b950c) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Variable_Functions/is_bool.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Variable_Functions/is_bool.htm)

## is_callable

`is_callable(n)` → `Bool`

**Статус** — Pure=`true`.

Эта функция возвращает, может ли быть названа та или иная переменная (либо как метод, либо как действительный индекс функции).

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `n` | `Any` | Обязательный | Спорить надо. |

Подсказка имён компилятора — `is_callable(val)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function returns whether a given variable can be called (either being a method or a valid function index).

`n` — The argument to check.

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ Для проверки только того, является ли значение методом, см. is_method.
- Индекс функции может относиться либо к встроенной функции, либо к функции Script или к функции Script Asset.

[Карточка темы](../Темы/Variable_Functions.md#p-8d9fea69d7e7) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Variable_Functions/is_callable.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Variable_Functions/is_callable.htm)

## is_handle

`is_handle(n)` → `Bool`

**Статус** — Pure=`true`.

Эта функция возвращает, является ли та или иная переменная идентификатором, в котором содержится ссылка на внутренний тип.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `n` | `Any` | Обязательный | Спорить надо. |

Подсказка имён компилятора — `is_handle(val)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function returns whether a given variable is a handle that references an internal type.

`n` — The argument to check.

</details>

**Особенности применения**

- Читайте об идентификаторах на странице для типов данных.

[Карточка темы](../Темы/Variable_Functions.md#p-6c329e9779e3) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Variable_Functions/is_handle.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Variable_Functions/is_handle.htm)

## is_infinity

`is_infinity(n)` → `Bool`

**Статус** — Pure=`true`.

Эта функция возвращает, является ли та или иная переменная бесконечностью (бесконечное число) или нет, возвращая true, если это так, и false, если нет.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `n` | `Any` | Обязательный | Спорить надо. |

Подсказка имён компилятора — `is_infinity(val)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function returns whether a given variable is infinity (an infinite number) or not, returning true if it is, and false if it is not.

`n` — The argument to check.

</details>

[Карточка темы](../Темы/Variable_Functions.md#p-0785c189f1f9) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Variable_Functions/is_infinity.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Variable_Functions/is_infinity.htm)

## is_instanceof

`is_instanceof(struct, constructor_name)` → `Bool`

**Статус** — Pure=`true`.

Эта функция возвращает, является ли данный struct "объективным примером" данного конструктора. Вы можете использовать эту функцию для проверки того, был ли строитель, использовавшийся для создания вашего struct, тем же самым, что вы представили во втором аргументе, или это детский конструктор данного строительа.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `struct` | `Struct` | Обязательный | Ссылка на struct, чтобы проверить. |
| `constructor_name` | `Function,Asset.GMScript` | Обязательный | Ссылка на строитель для проверки |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function returns whether the given struct is an "instance of" the given constructor. You can use this function to check if the constructor used to create your struct was the same one as you supplied in the second argument, or if it's a child constructor of your given constructor.

`struct` — The struct reference to check.

`constructor_name` — The constructor reference to check against

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ: Если вы используете static_set для замены статической цепи struct, то она изменит поведение этой функции на этом struct, поскольку она проверяет статическую цепь для определения наследства. Использование static_set не рекомендуется, кроме случаев дезертиризации, когда анонимный struct загружен в рамках иерархии.
- Это означает, что если ваш struct был создан из строительницы В, а строитель В - это ребенок строительницы А, звонок is_instanceof(struct_of_B, A) возвратит true.
- Эта функция работает, проверяя статичную цепь вашего struct, чтобы узнать, включен ли ваш строитель в эту цепочку.

[Карточка темы](../Темы/Variable_Functions.md#p-a00dbf559d79) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Variable_Functions/is_instanceof.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Variable_Functions/is_instanceof.htm)

## is_int32

`is_int32(n)` → `Bool`

**Статус** — Pure=`true`.

Эта функция возвращает, является ли указанная переменная 32 битным целым или нет.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `n` | `Any` | Обязательный | Спорить надо. |

Подсказка имён компилятора — `is_int32(val)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function returns whether a given variable is a 32bit integer or not.

`n` — The argument to check.

</details>

**Особенности применения**

- В некоторых случаях вы хотите проверить и посмотреть, какие данные тип переменной содержит в GameMaker и именно тогда вы используете эту функцию.

[Карточка темы](../Темы/Variable_Functions.md#p-e5e5bab48c34) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Variable_Functions/is_int32.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Variable_Functions/is_int32.htm)

## is_int64

`is_int64(n)` → `Bool`

**Статус** — Pure=`true`.

Эта функция возвращает, является ли указанная переменная 64 битным целым или нет.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `n` | `Any` | Обязательный | Спорить надо. |

Подсказка имён компилятора — `is_int64(val)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function returns whether a given variable is a 64bit integer or not.

`n` — The argument to check.

</details>

**Особенности применения**

- В некоторых случаях вы хотите проверить и посмотреть, какие данные тип переменной содержит в GameMaker и именно тогда вы используете эту функцию.

[Карточка темы](../Темы/Variable_Functions.md#p-9add5db962c0) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Variable_Functions/is_int64.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Variable_Functions/is_int64.htm)

## is_method

`is_method(n)` → `Bool`

**Статус** — Pure=`true`.

Эта функция может использоваться для проверки и определения того, является ли переменная переменной методом (true) или нет (false).

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `n` | `Any` | Обязательный | Переносчик для проверки. |

Подсказка имён компилятора — `is_method(val)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to check and see if a variable is a method variable (true) or not (false).

`n` — The variable to check.

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ Для проверки приемлемости значения (т.е. означает метод или функцию), см. is_callable.

[Карточка темы](../Темы/Variable_Functions.md#p-2578b56bc1f1) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Variable_Functions/is_method.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Variable_Functions/is_method.htm)

## is_nan

`is_nan(n)` → `Bool`

**Статус** — Pure=`true`.

Эта функция возвращает, является ли та или иная переменная NaN (не число) или нет, возвращая true, если это так, и false, если нет.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `n` | `Any` | Обязательный | Спорить надо. |

Подсказка имён компилятора — `is_nan(val)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function returns whether a given variable is NaN (not a number) or not, returning true if it is, and false if it is not.

`n` — The argument to check.

</details>

[Карточка темы](../Темы/Variable_Functions.md#p-06878b67567d) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Variable_Functions/is_nan.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Variable_Functions/is_nan.htm)

## is_numeric

`is_numeric(n)` → `Bool`

**Статус** — Pure=`true`.

Эта функция возвращает, является ли та или иная переменная цифровым значением (реальным, инт32, ин64 или булеан) или нет.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `n` | `Any` | Обязательный | Ввод для проверки. |

Подсказка имён компилятора — `is_numeric(val)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function returns whether a given variable is a numeric value (real, int32, int64 or boolean) or not.

`n` — The input to check.

</details>

[Карточка темы](../Темы/Variable_Functions.md#p-573664dae142) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Variable_Functions/is_numeric.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Variable_Functions/is_numeric.htm)

## is_ptr

`is_ptr(n)` → `Bool`

**Статус** — Pure=`true`.

Эта функция возвращает, является ли та или иная переменная указателем.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `n` | `Any` | Обязательный | Спорить надо. |

Подсказка имён компилятора — `is_ptr(val)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function returns whether a given variable is a pointer or not.

`n` — The argument to check.

</details>

[Карточка темы](../Темы/Variable_Functions.md#p-a2335ab69cd1) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Variable_Functions/is_ptr.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Variable_Functions/is_ptr.htm)

## is_real

`is_real(n)` → `Bool`

**Статус** — Pure=`true`.

Эта функция возвращает, является ли та или иная переменная числом в плавающей точке (одиноким, двойным или целым) или нет.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `n` | `Any` | Обязательный | Спорить надо. |

Подсказка имён компилятора — `is_real(val)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function returns whether a given variable is a real number (single, double or integer) or not.

`n` — The argument to check.

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ Эта функция возвращает false для любых значений энев, которые хранятся в качестве ин64. Правильная функция проверки для данного типа данных - is_int64().

[Карточка темы](../Темы/Variable_Functions.md#p-0b3a9ba5b5d6) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Variable_Functions/is_real.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Variable_Functions/is_real.htm)

## is_string

`is_string(n)` → `Bool`

**Статус** — Pure=`true`.

Эта функция возвращает, является ли та или иная переменная строкой.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `n` | `Any` | Обязательный | Спорить надо. |

Подсказка имён компилятора — `is_string(val)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function returns whether a given variable is a string or not.

`n` — The argument to check.

</details>

**Особенности применения**

- В некоторых случаях вы хотите проверить и посмотреть, содержит ли переменная в GameMaker строки, а не реальность, и именно тогда вы используете эту функцию.

[Карточка темы](../Темы/Variable_Functions.md#p-58ad8ae52e02) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Variable_Functions/is_string.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Variable_Functions/is_string.htm)

## is_struct

`is_struct(val)` → `Bool`

**Статус** — Pure=`true`.

Эта функция проверяет, если поставляемое значение составляет struct.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `val` | `Any` | Обязательный | Цена, которую нужно проверить. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function checks if the supplied value is a struct.

`val` — The value to check.

</details>

**Особенности применения**

- Обратите внимание, что переменные метода также вернут true, а объектные объекты - false.

[Карточка темы](../Темы/Variable_Functions.md#p-ed2bae009a39) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Variable_Functions/is_struct.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Variable_Functions/is_struct.htm)

## is_undefined

`is_undefined(n)` → `Bool`

**Статус** — Pure=`true`.

Эта функция проверяет, равно ли данное значение значению undefined или нет.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `n` | `Any` | Обязательный | Спорить надо. |

Подсказка имён компилятора — `is_undefined(val)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function checks whether a given value is equal to the value undefined or not.

`n` — The argument to check.

</details>

**Особенности применения**

- Примечание Эта функция не может использоваться для проверки наличия переменной. Вместо этого используйте переменные_инсенсации_секс или переменные_глобальные_сексизмы.

[Карточка темы](../Темы/Variable_Functions.md#p-a42a91fa8fd9) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Variable_Functions/is_undefined.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Variable_Functions/is_undefined.htm)

## method

`method(struct_ref_or_instance_id, function)` → `Function`

**Статус** — Pure=`true`.

С помощью функции можно связывать любую функцию, которая ранее была определена для данного объекта или struct, создавая переменную метода, которая может быть использована позже. Функция возвращает метод, который может быть призван из переменной, к которой она отведена. Обратите внимание, что вы можете связывать встроенные функции, а также определенные пользователем функции, и вы также можете предоставить специальную константу undefined в качестве аргумента объекта struct, означающего, что для привязки будет использоваться нынешняя самоцель.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `struct_ref_or_instance_id` | `Any` | Обязательный | Уникальное справочное или идентификационное значение struct или экземпляр объекта для использования (или undefined для себя) |
| `function` | `Function` | Обязательный | Идентификатор функции, которую следует использовать |

Подсказка имён компилятора — `method(struct_ref_or_instance_id,func)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can bind any function that has previously been defined to a given instance or struct, creating a method variable that can be used later. The function will return a method which can be called from the variable it is assigned to. Note that you can bind built-in functions as well as user-defined functions, and you can also supply the special constant undefined as the instance/struct argument meaning that the current self scope will be used for the binding.

`struct_ref_or_instance_id` — The unique reference or ID value of the struct or instance to use (or undefined for self)

`function` — The ID of the function to use

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ Функция метода называется имплицитно при определении новых переменных методов (для присвоения новой функции себе) и при определении новых struct и линейных массивов. В силу этого вы можете видеть дополнительные звонки к функции метода в отладчике в дополнение к любым прямым звонкам, которые косвенно делаются для определения вышеупомянутых ресурсов.
- Вы предлагаете ID объекта для использования (пример объекта, который активирован в комнате, а не индекс объекта) или ссылку struct, а также функцию ID (или метод), которую вы хотите связать.
- Метод возврата будет "связан" к данному объекту или struct, что означает, что он всегда будет исполняться в пределах этого объекта случая struct.
- Вы можете связывать встроенные функции, а также определенные пользователем функции/методы, и вы можете также предоставить undefined как объект struct аргумент, означающий, что нынешняя самоцель будет использована для связывания.

[Карточка темы](../Темы/Variable_Functions.md#p-529f8473f62c) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Variable_Functions/method.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Variable_Functions/method.htm)

## method_call

`method_call(method, [array_args], [offset], [num_args])` → `Any`

**Статус** — Pure=`false`.

Эта функция ссылается на метод в своем обязательном контексте, с аргументами, взятыми из массива или диапазона в массиве.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `method` | `Function` | Обязательный | метод/функция, которую вы хотите назвать |
| `array_args` | `Array` | Необязательный | Диапазон, содержащий аргументы для функции/списка |
| `offset` | `Real` | Необязательный | ФАКУЛЬТАТИВНО! |
| `num_args` | `Real` | Необязательный | ФАКУЛЬТАТИВНОЕ! |

Подсказка имён компилятора — `method_call(method,[array],[offset=0],[num_args=array_length(array)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function calls a method in its bound context, with the arguments taken from an array or a range in an array.

`method` — method/function that you want to call

`array_args` — The array containing the arguments for the function/script

`offset` — OPTIONAL! The offset into the argument array

`num_args` — OPTIONAL! The number of arguments to (from the offset onwards)

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ Вы можете использовать script_execute_ext для вызова метода в контексте вызова объекта или struct вместо связующего контекста метода.
- Параметры array_args являются факультативными и могут быть опущены, если при этом методе нет аргументов.

[Карточка темы](../Темы/Variable_Functions.md#p-5eebb5505179) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Variable_Functions/method_call.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Variable_Functions/method_call.htm)

## method_get_index

`method_get_index(method)` → `Asset.GMScript`

**Статус** — Pure=`true`.

С помощью функции можно получить индекс сценария для сценария, где был определен метод. Если метод не был определен в скрипте, функция вернется -1, иначе он возвратит значение индекса для сценария.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `method` | `Function` | Обязательный | Метод проверки |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can retrieve the script index for the script where the method was defined. If the method was not defined in a script then the function will return -1, otherwise it will return the index value for the script.

`method` — The method variable to check

</details>

**Особенности применения**

- При передаче недействительного значения (например, не метод) это возвращает undefined.

[Карточка темы](../Темы/Variable_Functions.md#p-0e8d187c4c1c) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Variable_Functions/method_get_index.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Variable_Functions/method_get_index.htm)

## method_get_self

`method_get_self(method)` → `Struct,Id.Instance`

**Статус** — Pure=`true`.

С помощью функции можно получить ID объекта или ссылку struct, которая является контекстом себя, используемым при названии метода. Если переменная не является методом, то функция возвратит undefined.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `method` | `Function` | Обязательный | Метод проверки. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can retrieve the instance ID or struct reference which is the self context used when the method is called. If the variable is not a method then the function will return undefined.

`method` — The method variable to check.

</details>

[Карточка темы](../Темы/Variable_Functions.md#p-75d743cc0bcf) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Variable_Functions/method_get_self.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Variable_Functions/method_get_self.htm)

## nameof

`nameof(name)` → `String`

**Статус** — Pure=`true`.

Возвращает аргумент как строки, решенный в момент компилирования.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `name` | `Any` | Обязательный | Имя для преобразования в строки. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

Returns the argument as a string, resolved at compile time.

`name` — The name to convert to string.

</details>

**Особенности применения**

- Более конкретно, эта функция возвращает имя идентификатора, который вы передаете ему; любое имя для идентификации того, что используется в вашем коде GML: имя актива, имя переменной, имя функции, имя энума (или одного из его членов) или макроимя.
- GameMaker урегулирует значения при компилировании игры, т.е. во время компилирования.

[Карточка темы](../Темы/Variable_Functions.md#p-cf738b1f7c68) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Variable_Functions/nameof.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Variable_Functions/nameof.htm)

## ptr

`ptr(n)` → `Pointer`

**Статус** — Pure=`true`.

Эта функция попытается преобразовать данное значение в ориентир-тип данных, где значение должно быть либо реальным, струной, инт64, ин-32 или ptr; что угодно еще, это приведет к крушению игры с сообщением об ошибке.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `n` | `Any` | Обязательный | Значение для преобразования. |

Подсказка имён компилятора — `ptr(val)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will attempt to convert a given value into a pointer data type, where the value must be either a real, a string, an int64, an int32, or a ptr; anything else will cause the game to crash with an error message.

`n` — The value to convert.

</details>

[Карточка темы](../Темы/Variable_Functions.md#p-6324d31992cb) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Variable_Functions/ptr.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Variable_Functions/ptr.htm)

## real

`real(string)` → `Real`

**Статус** — Pure=`true`.

Функция служит для преобразования данной строки в число плавающей точки. При использовании этой функции принимают во внимание числа, минус знаки, десятичные точки и экспоненциальное содержание частей строки, в то время как другие символы (такие, как буквы) вызывают ошибку. Если у строки есть какие-либо другие символы, то вы можете использовать string_digits() для удаления всех нецифровых символов, прежде чем использовать эту функцию для преобразования итоговой строки в число плавающей точки.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `string` | `Any` | Обязательный | Строка, которая должна быть преобразована в реальную стоимость. |

Подсказка имён компилятора — `real(val)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to turn a given string into a real number. When using this function, numbers, minus signs, decimal points and exponential parts in the string are taken into account, while other characters (such as letters) will cause an error to be thrown. If a string has any other characters then you can use string_digits() to remove all non-numeric characters, before using this function to turn the resulting string into a real number.

`string` — The string to be converted to a real value.

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ Гексадековые числа также поддерживаются в строчке. Эти строки должны иметь формат "0x00F".
- ПРИМЕЧАНИЕ Эта функция может также использоваться для преобразования данных из ин64 (подписанного 64-битного целого) типа в Real.
- При использовании этой функции на струне учитываются числа, минус знаки, десятичные точки и экспоненциальное число частей в строке, а другие символы (такие как буквы) вызывают ошибку.

[Карточка темы](../Темы/Variable_Functions.md#p-2288c93fb59b) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Variable_Functions/real.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Variable_Functions/real.htm)

## ref_create

`ref_create(dbgrefOrStruct, dbgrefOrName, [index])` → `Id.DbgRef`

**Статус** — Pure=`false`.

Create отладочная ссылка на живую переменную

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `dbgrefOrStruct` | `Id.DbgRef,Id.Instance,Struct` | Обязательный | ссылка на деферентность |
| `dbgrefOrName` | `Id.DbgRef,String` | Обязательный | - ссылка на переменную индекса или название переменной, отменяющее ее. |
| `index` | `Real` | Необязательный | Индексное значение для ссылок на массивы. |

Подсказка имён компилятора — `ref_create(dbgrefOrStruct,dbgrefOrName,[index],...)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

Create a debug reference to a live variable

`dbgrefOrStruct` — reference to the thing to derefernce

`dbgrefOrName` — reference to the index variable or the name of the variable to dereference.

`index` — Index value to use for array references.

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ Значение может быть изменено посредством ссылки в "The Debug Overlay".
- ПРЕДУПРЕЖДЕНИЕ Вы не можете создавать ссылки на местные переменные, поскольку они существуют лишь временно и не могут быть упомянуты.
- Вы предоставляете struct или объект, к которому принадлежит переменная, или ссылку на нее, и название переменной (как строки) или ссылку на переменную, которая хранит имя или индекс.
- Для Arrays индекс может быть представлен в качестве третьего аргумента, указывающего, на какой индекс можно было бы сделать ссылку.
- Можно создать более сложные справочные материалы.

[Карточка темы](../Темы/Variable_Functions.md#p-c0ea4c518d09) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Variable_Functions/ref_create.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Variable_Functions/ref_create.htm)

## static_get

`static_get(struct)` → `Struct`

**Статус** — Pure=`true`.

Возвращает статический struct для данного struct или функции/скрипта, возвращает undefined, если не установлен статический struct.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `struct` | `Struct,Function,Asset.GMScript` | Обязательный | struct или ссылку на функцию использования. |

Подсказка имён компилятора — `static_get(struct_or_func_name)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

Returns the static struct for the given struct or function / script, returns undefined if no static struct is set.

`struct` — The struct or Function reference to use.

</details>

**Особенности применения**

- После прохождения а struct значение возврата будет зависеть от самого struct:
- Статичный struct для этой функции возвращается и хранится в переменной (_static_come).

[Карточка темы](../Темы/Variable_Functions.md#p-6d45bae5c8d4) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Variable_Functions/static_get.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Variable_Functions/static_get.htm)

## static_set

`static_set(struct, static_struct)` → `Undefined`

**Статус** — Pure=`false`.

Устанавливает статический struct на данном struct.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `struct` | `Struct` | Обязательный | Ссылка на установку struct. |
| `static_struct` | `Struct` | Обязательный | struct для установки в качестве статического |

Подсказка имён компилятора — `static_set(struct, struct)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

Sets the static struct on the given struct.

`struct` — The struct reference to set.

`static_struct` — The struct to set as the static

</details>

**Особенности применения**

- Не рекомендуется использовать эту функцию, за исключением вариантов использования для дезертиризации, где нужно загрузить struct и применить к нему строитель.
- ПРИМЕЧАНИЕ: Вы не можете перейти на другую функцию. Однако методы хранятся как структы (см.: Methods Are Structs), но статическая функция struct отключена для них, поэтому эта функция ничего не сделает, когда какой-либо метод будет принят.
- Это отменяет статическую цепочку struct, которая используется для определения того, к какому(ым) строительу(ам) принадлежит(ы) struct, используя is_instanceof.

[Карточка темы](../Темы/Variable_Functions.md#p-598b1a2159fc) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Variable_Functions/static_set.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Variable_Functions/static_set.htm)

## struct_exists

`struct_exists(struct, name)` → `Bool`

**Статус** — Pure=`true`.

С помощью функции можно проверить, существует ли переменная в данном struct или нет.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `struct` | `Struct` | Обязательный | Ссылка на struct для проверки |
| `name` | `String` | Обязательный | Название переменной struct для проверки (как строки) |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can check whether a variable exists within the given struct or not.

`struct` — The struct reference to check

`name` — The name of the struct variable to check for (as a string)

</details>

[Карточка темы](../Темы/Variable_Functions.md#p-06c9460142b7) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Variable_Functions/variable_struct_exists.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Variable_Functions/variable_struct_exists.htm)

## struct_exists_from_hash

`struct_exists_from_hash(struct, hash)` → `Bool`

**Статус** — Pure=`true`.

С помощью функции можно проверить, существует ли переменная в данном struct или нет.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `struct` | `Struct` | Обязательный | Ссылка на struct для проверки |
| `hash` | `Real` | Обязательный | Гашиш из struct переменной для проверки |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can check whether a variable exists within the given struct or not.

`struct` — The struct reference to check

`hash` — The hash of the struct variable to check for

</details>

**Особенности применения**

- Вы можете получить хэш переменной с помощью variable_get_hash.

[Карточка темы](../Темы/Variable_Functions.md#p-dfef16165de7) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Variable_Functions/struct_exists_from_hash.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Variable_Functions/struct_exists_from_hash.htm)

## struct_foreach

`struct_foreach(struct, func)` → `Undefined`

**Статус** — Pure=`false`.

Вызывает переданную функцию для полей структуры. Она принимает имя поля и его значение.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `struct` | `Struct` | Обязательный | Эта переменная содержит struct. |
| `func` | `Function` | Обязательный | функция для выполнения каждого члена struct; функция обратной связи может принимать следующие аргументы - ключ и значение (в этом порядке). |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can execute a method on all of the members in the struct.

`struct` — The variable that holds the struct.

`func` — the function to execute on each member of the struct; the callback function can accept the following arguments - key and value (in this order).

</details>

**Особенности применения**

- Примечание Название и значение члена могут быть использованы в функции обратной связи, однако через нее их не следует изменять.

[Карточка темы](../Темы/Variable_Functions.md#p-db4aff4604a4) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Variable_Functions/struct_foreach.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Variable_Functions/struct_foreach.htm)

## struct_get

`struct_get(struct, name)` → `Any`

**Статус** — Pure=`true`.

С помощью функции можно получить значение от указанной переменной в пределах struct. Функция возвращает значение, удерживаемое переменной или undefined, если названная переменная не существует.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `struct` | `Struct` | Обязательный | Ссылка на использование struct |
| `name` | `String` | Обязательный | Название переменной для получения |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can get the value from a given named variable within a struct. The function will return the value held by the variable or undefined if the named variable does not exist.

`struct` — The struct reference to use

`name` — The name of the variable to get

</details>

**Особенности применения**

- Если переменная, которую вы получаете, не существует, то функция возвращает ключевые слова undefined и вы можете получить ошибки, которые остановят игру, так что если вы сомневаетесь использовать функцию struct_exists сначала.
- Вы предлагаете ссылку на struct, а также название переменной для получения значения как строки (см. пример кода ниже).

[Карточка темы](../Темы/Variable_Functions.md#p-4750c75db2e2) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Variable_Functions/variable_struct_get.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Variable_Functions/variable_struct_get.htm)

## struct_get_from_hash

`struct_get_from_hash(struct, hash)` → `Any`

**Статус** — Pure=`true`.

С помощью функции можно получить значение от указанной переменной в пределах struct. Функция возвращает значение, удерживаемое переменной или undefined, если названная переменная не существует.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `struct` | `Struct` | Обязательный | Ссылка на использование struct |
| `hash` | `Real` | Обязательный | Гашиш переменной, поступающей в обращение (возвращен с variable_get_hash()) |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can get the value from a given named variable within a struct. The function will return the value held by the variable or undefined if the named variable does not exist.

`struct` — The struct reference to use

`hash` — The hash of the variable being accessed (returned from variable_get_hash())

</details>

**Особенности применения**

- Компилятор автоматически заменяет переменные имена, которые он не может обнаружить когда игра работает (т.е. они являются постоянными в момент компилирования), их значением. Может быть полезно получить хэш, если вы знаете только имя переменной, которая доступна во время игры (т.е. в режиме запуска).

[Карточка темы](../Темы/Variable_Functions.md#p-8d2249bf247c) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Variable_Functions/struct_get_from_hash.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Variable_Functions/struct_get_from_hash.htm)

## struct_get_names

`struct_get_names(struct)` → `Array[String]`

**Статус** — Pure=`true`.

С помощью функции можно получить массив с переменными именами из struct.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `struct` | `Struct` | Обязательный | Ссылка на struct, чтобы проверить. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can retrieve an array populated with the variable names from a struct.

`struct` — The struct reference to check.

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ Эта функция не возвращает статические переменные struct. Они относятся к его Статической Структуре, которую вы можете использовать static_get.
- ПРИМЕЧАНИЕ Порядок изменения имен, возвращенных в массив, не гарантирован и может не соответствовать порядку инициализации struct переменных. Поэтому вы не должны полагаться на порядок возврата имен.
- ПРИМЕЧАНИЕ В том случае, если struct получает статические переменные от цепи или иерархии статических строк, вам нужно будет пройти цепочку статических струк, чтобы получить названия всех статических переменных.
- Вы проходите через ссылку struct для проверки, и каждый вход в массив будет Стрингом переменных имен, которые содержат struct.

[Карточка темы](../Темы/Variable_Functions.md#p-24fff99e063b) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Variable_Functions/variable_struct_get_names.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Variable_Functions/variable_struct_get_names.htm)

## struct_names_count

`struct_names_count(struct_id)` → `Real`

**Статус** — Pure=`true`.

С помощью функции можно найти общее число переменных, определенных для struct. Функция возвращает целое значение для числа встретившихся переменных, или -1, если не существует struct указанного идентификатора.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `struct_id` | `Struct` | Обязательный | Уникальное идентификационное значение struct для проверки. |

Подсказка имён компилятора — `struct_names_count(struct)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can find the total number of variables defined for a struct. The function will return an integer value for the number of variables encountered, or -1 if no struct of the given ID exists.

`struct_id` — The unique ID value of the struct to check.

</details>

**Особенности применения**

- Вы поставляете ID struct для проверки, и функция возвращает целое значение для числа встретившихся переменных, или (если не существует struct указанного ID) -1.

[Карточка темы](../Темы/Variable_Functions.md#p-7cfab9cefa68) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Variable_Functions/variable_struct_names_count.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Variable_Functions/variable_struct_names_count.htm)

## struct_remove

`struct_remove(struct, name)` → `Undefined`

**Статус** — Pure=`false`.

С помощью функции можно удалить переменную из struct.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `struct` | `Struct` | Обязательный | Ссылка на struct для удаления переменной из |
| `name` | `String` | Обязательный | Название переменной для удаления |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can remove a variable from a struct.

`struct` — The struct reference to remove the variable from

`name` — The name of the variable to remove

</details>

[Карточка темы](../Темы/Variable_Functions.md#p-2fa1861a0dac) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Variable_Functions/variable_struct_remove.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Variable_Functions/variable_struct_remove.htm)

## struct_remove_from_hash

`struct_remove_from_hash(struct, hash)` → `Undefined`

**Статус** — Pure=`false`.

С помощью функции можно удалить переменную из struct.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `struct` | `Struct` | Обязательный | Ссылка на struct для удаления переменной из |
| `hash` | `Real` | Обязательный | Гашиш переменной удаляется (обращается с 'variable_get_hash') |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can remove a variable from a struct.

`struct` — The struct reference to remove the variable from

`hash` — The hash of the variable being removed (returned from 'variable_get_hash')

</details>

**Особенности применения**

- Вы можете получить хэш переменной с помощью variable_get_hash.

[Карточка темы](../Темы/Variable_Functions.md#p-9a664611cc30) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Variable_Functions/struct_remove_from_hash.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Variable_Functions/struct_remove_from_hash.htm)

## struct_set

`struct_set(struct, name, val)` → `Undefined`

**Статус** — Pure=`false`.

С помощью функции можно установить значение данной переменной в struct. Если переменная еще не существует в struct, она будет создана и затем будет присвоена значение.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `struct` | `Struct` | Обязательный | Ссылка на установку struct |
| `name` | `String` | Обязательный | Название переменной для установки |
| `val` | `Any` | Обязательный | Значение для установки переменной в |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can set the value of a given variable in a struct. If the variable does not exist already in the struct it will be created and then assigned the value.

`struct` — The struct reference to set

`name` — The name of the variable to set

`val` — The value to set the variable to

</details>

[Карточка темы](../Темы/Variable_Functions.md#p-ec6bf6a649f2) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Variable_Functions/variable_struct_set.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Variable_Functions/variable_struct_set.htm)

## struct_set_from_hash

`struct_set_from_hash(struct, hash, val)` → `Undefined`

**Статус** — Pure=`false`.

С помощью функции можно установить значение данной переменной в struct. Если переменная еще не существует в struct, она будет создана и затем будет присвоена значение.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `struct` | `Struct` | Обязательный | Ссылка на установку struct |
| `hash` | `Real` | Обязательный | Гашиш переменной установлен (обращается с 'variable_get_hash') |
| `val` | `Any` | Обязательный | Значение для установки переменной в |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can set the value of a given variable in a struct. If the variable does not exist already in the struct it will be created and then assigned the value.

`struct` — The struct reference to set

`hash` — The hash of the variable being set (returned from 'variable_get_hash')

`val` — The value to set the variable to

</details>

**Особенности применения**

- Компилятор автоматически заменяет переменные имена, которые он не может обнаружить когда игра работает (т.е. они являются постоянными в момент компилирования), их значением. Может быть полезно получить хэш, если вы знаете только имя переменной, которая доступна во время игры (т.е. в режиме запуска).

[Карточка темы](../Темы/Variable_Functions.md#p-a35a14c0896d) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Variable_Functions/struct_set_from_hash.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Variable_Functions/struct_set_from_hash.htm)

## typeof

`typeof(variable)` → `String`

**Статус** — Pure=`true`.

Эта функция возвращает тип данных любой переменной в качестве строки.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `variable` | `Any` | Обязательный | Ведущая для получения типа данных. |

Подсказка имён компилятора — `typeof(val)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function returns the data type of any given variable as a string.

`variable` — The variable to get the data type of.

</details>

**Особенности применения**

- В таблице ниже перечислены возможные показатели возврата:
- Просьба иметь в виду, что существуют случаи, когда эта функция может не вернуть правильное значение для того или иного метода.
- Технически, эти методы считаются методами, поскольку они связывают функцию с переменной, однако вызов типа функции b будет означать возврат "ref", а не "метод", назвав его "метод".

[Карточка темы](../Темы/Variable_Functions.md#p-cbaf5c95239c) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Variable_Functions/typeof.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Variable_Functions/typeof.htm)

## variable_clone

`variable_clone(value, [depth])` → `Any`

**Статус** — Pure=`true`.

Эта функция может принимать любой вид данных в качестве своего первого параметра, который представляет собой переменную или структуру данных, подлежащих клонированию (не работает для объектов). Второй параметр, "глубина" применим только к массивам и структам и устанавливает уровень глубины, к которой должен осуществляться процесс клонирования (максимальное значение 128).

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `value` | `Any` | Обязательный | Значение, которое нужно клонировать |
| `depth` | `Real` | Необязательный | Глубина, которая будет использоваться в процессе клонирования (недостаток максимум 128) |

Подсказка имён компилятора — `variable_clone(var,[depth])`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can accept any kind of data as its first parameter, which represents the variable or data structure to be cloned (won't work for instances). The second parameter, "depth" is applicable only for arrays and structs and sets the level of depth to which the cloning process should be performed (with a maximum value of 128).

`value` — The value to be cloned

`depth` — The depth to be used during the cloning process (defaults to the maximum of 128)

</details>

**Особенности применения**

- Он клонирует гнезда и массивы до определенной глубины (128 по умолчанию), которую можно отключить, предоставив факультативное значение глубины.
- Чтобы создать неглубокую копию массива или struct, пройдите 0 в качестве параметра глубины.
- Это создает копию массива без дублирования массива и struct.

[Карточка темы](../Темы/Variable_Functions.md#p-88dadef42eb8) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Variable_Functions/variable_clone.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Variable_Functions/variable_clone.htm)

## variable_get_hash

`variable_get_hash(name)` → `Real`

**Статус** — Pure=`true`.

С помощью функции можно рассчитать хэш данного struct или члена объекта, что позволит быстрее получить доступ (см. struct_get_from_hash() и struct_set_from_hash()).

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `name` | `Any` | Обязательный | Название переменной для расчета хэш- |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can compute the hash of a given struct or instance member allowing for faster access (see struct_get_from_hash() and struct_set_from_hash()).

`name` — The name of the variable to compute the hash of

</details>

**Особенности применения**

- Компилятор автоматически заменяет переменные имена, которые он не может обнаружить когда игра работает (т.е. они являются постоянными в момент компилирования), их значением. Может быть полезно получить хэш, если вы знаете только имя переменной, которая доступна во время игры (т.е. в режиме запуска).

[Карточка темы](../Темы/Variable_Functions.md#p-7977fbad7a0a) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Variable_Functions/variable_get_hash.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Variable_Functions/variable_get_hash.htm)

## variable_global_exists

`variable_global_exists(name)` → `Bool`

**Статус** — Pure=`true`.

С помощью функции можно проверить, существует ли глобальная переменная области охвата.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `name` | `String` | Обязательный | Название глобальной переменной для проверки (как строки) |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can check whether a global scope variable exists or not.

`name` — The name of the global variable to check for (as a string)

</details>

[Карточка темы](../Темы/Variable_Functions.md#p-1a0228f8b0cc) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Variable_Functions/variable_global_exists.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Variable_Functions/variable_global_exists.htm)

## variable_global_get

`variable_global_get(name)` → `Any`

**Статус** — Pure=`true`.

С помощью функции можно получить значение от указанной глобальной переменной. Функция возвращает значение, удерживаемое глобальной переменной или undefined, если переменной не существует.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `name` | `String` | Обязательный | Название глобальной переменной для получения (как строки) |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can get the value from a given named global variable. The function will return the value held by the global variable or undefined if the variable does not exist.

`name` — The name of the global variable to get (as a string)

</details>

**Особенности применения**

- Если глобальная переменная, которую вы получаете, не существует, то функция возвращает ключевые слова undefined и вы можете получить ошибки, которые остановят игру, так что, если вы сомневаетесь использовать функцию variable_global_exists сначала.

[Карточка темы](../Темы/Variable_Functions.md#p-cc9832fd18d2) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Variable_Functions/variable_global_get.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Variable_Functions/variable_global_get.htm)

## variable_global_set

`variable_global_set(name, val)` → `Undefined`

**Статус** — Pure=`false`.

С помощью функции можно установить значение данной глобальной переменной. Если глобальная переменная не существует в игре, она будет создана и затем будет присвоена значение.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `name` | `String` | Обязательный | Название глобальной переменной для установки (как строки) |
| `val` | `Any` | Обязательный | Значение для установления глобальной переменной |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can set the value of a given global variable. If the global variable does not exist already in the game it will be created and then assigned the value.

`name` — The name of the global variable to set (as a string)

`val` — The value to set the global variable to

</details>

[Карточка темы](../Темы/Variable_Functions.md#p-9dae809de0f3) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Variable_Functions/variable_global_set.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Variable_Functions/variable_global_set.htm)

## variable_instance_exists

`variable_instance_exists(instance_id, name)` → `Bool`

**Статус** — Pure=`true`.

С помощью функции можно проверить, существует ли переменная области охвата объекта.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `instance_id` | `Struct,Id.Instance` | Обязательный | Уникальное идентификационное значение объекта для проверки |
| `name` | `String` | Обязательный | Название переменной для проверки (как строки) |

Подсказка имён компилятора — `variable_instance_exists(id,name)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can check whether an instance scope variable exists or not.

`instance_id` — The unique ID value of the instance to check

`name` — The name of the variable to check for (as a string)

</details>

[Карточка темы](../Темы/Variable_Functions.md#p-d7ef5f3a0202) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Variable_Functions/variable_instance_exists.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Variable_Functions/variable_instance_exists.htm)

## variable_instance_get

`variable_instance_get(instance_id, name)` → `Any`

**Статус** — Pure=`true`.

С помощью функции можно получить значение от указанной переменной. Функция возвращает значение, удерживаемое переменной, или undefined, если переменная не существует.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `instance_id` | `Struct,Id.Instance,Constant.All` | Обязательный | Уникальное идентификационное значение объекта |
| `name` | `String` | Обязательный | Название переменной для получения (как строки) |

Подсказка имён компилятора — `variable_instance_get(id,name)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can get the value from a given named variable. The function will return the value held by the variable, or undefined if the variable does not exist.

`instance_id` — The unique ID value of the instance to use

`name` — The name of the variable to get (as a string)

</details>

**Особенности применения**

- Если переменная, которую вы получаете, не существует, то функция возвращает ключевые слова undefined и вы можете получить ошибки, которые остановят игру, так что если вы сомневаетесь использовать функцию variable_instance_exists сначала.

[Карточка темы](../Темы/Variable_Functions.md#p-62451b419bb5) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Variable_Functions/variable_instance_get.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Variable_Functions/variable_instance_get.htm)

## variable_instance_get_names

`variable_instance_get_names(instance_id/global)` → `Array[String]`

**Статус** — Pure=`true`.

С помощью функции можно получить массив с переменными именами объекта для примера объекта, или глобальными переменными для игры. Когда вы проходите в идентификаторе объекта, каждая запись в массиве будет строкой переменного имени, которая соответствует переменной области объекта, созданной в примере объекта. Однако если вы проходите в ключевые слова, то каждая запись в массиве будет строкой переменного имени, которая соответствует глобальной переменной области.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `instance_id/global` | `Struct,Id.Instance,Constant.All` | Обязательный | Уникальное идентификационное значение объекта для проверки или ключевые слова глобального |

Подсказка имён компилятора — `variable_instance_get_names(id)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can retrieve an array populated with the instance variable names for an instance, or the global variables for a game. When you pass in an instance ID value, each entry in the array will be a string of the variable name that corresponds to an instance scope variable that has been created in the instance. However if you pass in the keyword global, each entry in the array will be a string of the variable name that corresponds to a global scope variable.

`instance_id/global` — The unique ID value of the instance to check or the keyword global

</details>

[Карточка темы](../Темы/Variable_Functions.md#p-f43d33b72197) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Variable_Functions/variable_instance_get_names.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Variable_Functions/variable_instance_get_names.htm)

## variable_instance_names_count

`variable_instance_names_count(instance_id)` → `Real`

**Статус** — Pure=`true`.

С помощью функции можно найти общее число переменных, определенных для случая объекта. Функция возвращает целое значение для числа встретившихся переменных, или -1, если объектный пример данного идентификатора не существует.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `instance_id` | `Struct,Id.Instance` | Обязательный | Уникальное идентификационное значение образца объекта для проверки. |

Подсказка имён компилятора — `variable_instance_names_count(id)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can find the total number of variables defined for an instance. The function will return an integer value for the number of variables encountered, or -1 if no instance of the given ID exists.

`instance_id` — The unique ID value of the instance to check.

</details>

**Особенности применения**

- Вы предлагаете ID объекта для проверки, и функция возвращает целое значение для числа встретившихся переменных, или (в случае отсутствия объекта ID) -1.

[Карточка темы](../Темы/Variable_Functions.md#p-f7b0faa50c10) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Variable_Functions/variable_instance_names_count.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Variable_Functions/variable_instance_names_count.htm)

## variable_instance_set

`variable_instance_set(instance_id, name, val)` → `Undefined`

**Статус** — Pure=`false`.

С помощью функции можно установить значение данной переменной в случае объекта. Если переменная еще не существует в случае объекта, она будет создана и затем будет присвоена значение.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `instance_id` | `Struct,Id.Instance` | Обязательный | Уникальное идентификационное значение объекта |
| `name` | `String` | Обязательный | Название переменной для установки (как строки) |
| `val` | `Any` | Обязательный | Значение для установки переменной в |

Подсказка имён компилятора — `variable_instance_set(id,name,val)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can set the value of a given variable in an instance. If the variable does not exist already in the instance it will be created and then assigned the value.

`instance_id` — The unique ID value of the instance to use

`name` — The name of the variable to set (as a string)

`val` — The value to set the variable to

</details>

[Карточка темы](../Темы/Variable_Functions.md#p-cffbffd3411b) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Variable_Functions/variable_instance_set.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Variable_Functions/variable_instance_set.htm)

## variable_struct_exists

`variable_struct_exists(struct, name)` → `Bool`

**Статус** — Pure=`true`.

С помощью функции можно проверить, существует ли переменная в данном struct или нет.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `struct` | `Struct` | Обязательный | Ссылка на struct для проверки |
| `name` | `Any` | Обязательный | Название переменной struct для проверки (как строки) |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can check whether a variable exists within the given struct or not.

`struct` — The struct reference to check

`name` — The name of the struct variable to check for (as a string)

</details>

[Карточка темы](../Темы/Variable_Functions.md#p-06c9460142b7) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Variable_Functions/variable_struct_exists.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Variable_Functions/variable_struct_exists.htm)

## variable_struct_get

`variable_struct_get(struct, name)` → `Any`

**Статус** — Pure=`true`.

С помощью функции можно получить значение от указанной переменной в пределах struct. Функция возвращает значение, удерживаемое переменной или undefined, если названная переменная не существует.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `struct` | `Struct` | Обязательный | Ссылка на использование struct |
| `name` | `Any` | Обязательный | Название переменной для получения (как строки) |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can get the value from a given named variable within a struct. The function will return the value held by the variable or undefined if the named variable does not exist.

`struct` — The struct reference to use

`name` — The name of the variable to get (as a string)

</details>

**Особенности применения**

- Если переменная, которую вы получаете, не существует, то функция возвращает ключевые слова undefined и вы можете получить ошибки, которые остановят игру, так что если вы сомневаетесь использовать функцию struct_exists сначала.
- Вы предлагаете ссылку на struct, а также название переменной для получения значения как строки (см. пример кода ниже).

[Карточка темы](../Темы/Variable_Functions.md#p-4750c75db2e2) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Variable_Functions/variable_struct_get.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Variable_Functions/variable_struct_get.htm)

## variable_struct_get_names

`variable_struct_get_names(struct)` → `Array[String]`

**Статус** — Pure=`true`.

С помощью функции можно получить массив с переменными именами из struct.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `struct` | `Struct` | Обязательный | Ссылка на struct, чтобы проверить. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can retrieve an array populated with the variable names from a struct.

`struct` — The struct reference to check.

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ Эта функция не возвращает статические переменные struct. Они относятся к его Статической Структуре, которую вы можете использовать static_get.
- ПРИМЕЧАНИЕ Порядок изменения имен, возвращенных в массив, не гарантирован и может не соответствовать порядку инициализации struct переменных. Поэтому вы не должны полагаться на порядок возврата имен.
- ПРИМЕЧАНИЕ В том случае, если struct получает статические переменные от цепи или иерархии статических строк, вам нужно будет пройти цепочку статических струк, чтобы получить названия всех статических переменных.
- Вы проходите через ссылку struct для проверки, и каждый вход в массив будет Стрингом переменных имен, которые содержат struct.

[Карточка темы](../Темы/Variable_Functions.md#p-24fff99e063b) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Variable_Functions/variable_struct_get_names.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Variable_Functions/variable_struct_get_names.htm)

## variable_struct_names_count

`variable_struct_names_count(struct_id)` → `Real`

**Статус** — Pure=`true`.

С помощью функции можно найти общее число переменных, определенных для struct. Функция возвращает целое значение для числа встретившихся переменных, или -1, если не существует struct указанного идентификатора.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `struct_id` | `Struct` | Обязательный | Уникальное идентификационное значение struct для проверки. |

Подсказка имён компилятора — `variable_struct_names_count(struct)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can find the total number of variables defined for a struct. The function will return an integer value for the number of variables encountered, or -1 if no struct of the given ID exists.

`struct_id` — The unique ID value of the struct to check.

</details>

**Особенности применения**

- Вы поставляете ID struct для проверки, и функция возвращает целое значение для числа встретившихся переменных, или (если не существует struct указанного ID) -1.

[Карточка темы](../Темы/Variable_Functions.md#p-7cfab9cefa68) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Variable_Functions/variable_struct_names_count.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Variable_Functions/variable_struct_names_count.htm)

## variable_struct_remove

`variable_struct_remove(struct, name)` → `Undefined`

**Статус** — Pure=`false`.

С помощью функции можно удалить переменную из struct.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `struct` | `Struct` | Обязательный | Ссылка на struct для удаления переменной из |
| `name` | `Any` | Обязательный | Название переменной, которая удаляется (как строки) |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can remove a variable from a struct.

`struct` — The struct reference to remove the variable from

`name` — The name of the variable to remove (as a string)

</details>

[Карточка темы](../Темы/Variable_Functions.md#p-2fa1861a0dac) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Variable_Functions/variable_struct_remove.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Variable_Functions/variable_struct_remove.htm)

## variable_struct_set

`variable_struct_set(struct, name, val)` → `Undefined`

**Статус** — Pure=`false`.

С помощью функции можно установить значение данной переменной в struct. Если переменная еще не существует в struct, она будет создана и затем будет присвоена значение.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `struct` | `Struct` | Обязательный | Ссылка на установку struct |
| `name` | `Any` | Обязательный | Название переменной для установки (как строки) |
| `val` | `Any` | Обязательный | Значение для установки переменной в |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can set the value of a given variable in a struct. If the variable does not exist already in the struct it will be created and then assigned the value.

`struct` — The struct reference to set

`name` — The name of the variable to set (as a string)

`val` — The value to set the variable to

</details>

[Карточка темы](../Темы/Variable_Functions.md#p-ec6bf6a649f2) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Variable_Functions/variable_struct_set.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Variable_Functions/variable_struct_set.htm)
