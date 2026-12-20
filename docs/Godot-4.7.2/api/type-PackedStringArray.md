# PackedStringArray

[Указатель типов](README.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/PackedStringArray.xml)

Упакованный массив [String](type-String.md).

Массив, специально предназначенный для хранения строк [String](type-String.md). Плотно упаковывает данные, поэтому экономит память при больших размерах массива.
Если вы хотите объединить строки в массиве, используйте метод `String.join`.


```
var string_array = PackedStringArray(["hello", "world"])
var string = "".join(string_array)
print(string) # "hello world"
```


**Различия между упакованными массивами, типизированными массивами и нетипизированными массивами:** Упакованные массивы, как правило, быстрее итерируются и изменяются по сравнению с типизированным массивом того же типа (например, [PackedStringArray](type-PackedStringArray.md) против `Array[String](type-String.md)`). Кроме того, упакованные массивы потребляют меньше памяти. В качестве недостатка, упакованные массивы менее гибкие, поскольку они не предлагают столько удобных методов, таких как `Array.map`. Типизированные массивы, в свою очередь, быстрее итерируются и изменяются, чем нетипизированные массивы.
**Примечание:** Упакованные массивы всегда передаются по ссылке. Чтобы получить копию массива, которую можно изменять независимо от исходного массива, используйте `duplicate`. Это *не* относится к встроенным свойствам и методам. В этих случаях возвращаемый упакованный массив является копией, и его изменение *не* повлияет на исходное значение. Чтобы обновить встроенное свойство этого типа, измените возвращаемый массив, а затем снова присвойте его свойству.
**Примечание:** В логическом контексте упакованный массив будет оцениваться как `false`, если он пуст. В противном случае упакованный массив всегда будет оцениваться как `true`.

## Руководства

- [Operating System Testing Demo](https://godotengine.org/asset-library/asset/2789)

## Методы

<a id="entry-8ae6f2797db7ad"></a>

### `append(value: String) → bool`

Добавляет элемент в конец массива (псевдоним `push_back`).

<a id="entry-70e68b5182c85b"></a>

### `append_array(array: PackedStringArray) → void`

Добавляет [PackedStringArray](type-PackedStringArray.md) в конец этого массива.

<a id="entry-1550c47087c354"></a>

### `bsearch(value: String, before: bool = true) → int`

Модификаторы `const`

Находит индекс существующего значения (или индекс вставки, который поддерживает порядок сортировки, если значение еще не присутствует в массиве) с помощью бинарного поиска. При желании можно передать спецификатор `before`. Если `false`, возвращаемый индекс следует после всех существующих записей значения в массиве.
**Примечание:** Вызов `bsearch` для несортированного массива приводит к неожиданному поведению.

<a id="entry-4a6242806daaea"></a>

### `clear() → void`

Очищает массив. Это эквивалентно использованию `resize` с размером `0`.

<a id="entry-6247b89db8a3e0"></a>

### `count(value: String) → int`

Модификаторы `const`

Возвращает количество раз когда элемент встречается в массиве.

<a id="entry-c417d20562d850"></a>

### `duplicate() → PackedStringArray`

Модификаторы `const`

Создает копию массива и возвращает ее.

<a id="entry-daeecb66e32b8d"></a>

### `erase(value: String) → bool`

Удаляет первое вхождение значения из массива и возвращает `true`. Если значение не существует в массиве, ничего не происходит и возвращается `false`. Чтобы удалить элемент по индексу, используйте `remove_at`.

<a id="entry-9c69e7c0c6eb8a"></a>

### `fill(value: String) → void`

Присваивает заданное значение всем элементам массива. Обычно это можно использовать вместе с `resize` для создания массива с заданным размером и инициализированными элементами.

<a id="entry-31b5710772d842"></a>

### `find(value: String, from: int = 0) → int`

Модификаторы `const`

Ищет в массиве значение и возвращает его индекс или `-1`, если не найдено. При желании можно передать начальный индекс поиска.

<a id="entry-7762199ec94858"></a>

### `get(index: int) → String`

Модификаторы `const`

Возвращает строку [String](type-String.md) по заданному `index` в массиве. Если `index` выходит за пределы массива или отрицателен, этот метод завершается с ошибкой и возвращает пустую строку.
Этот метод похож (но не идентичен) оператору `[]`. Наиболее примечательно то, что при сбое этого метода выполнение проекта не приостанавливается, если он запускается из редактора.

<a id="entry-fdcb0b40118eec"></a>

### `has(value: String) → bool`

Модификаторы `const`

Возвращает `true`, если массив содержит `value`.

<a id="entry-6f5743dc237008"></a>

### `insert(at_index: int, value: String) → int`

Вставляет новый элемент в указанную позицию в массиве. Позиция должна быть допустимой или в конце массива (`idx == size()`).

<a id="entry-f4f50df614f5fd"></a>

### `is_empty() → bool`

Модификаторы `const`

Возвращает `true` если массив пустой.

<a id="entry-c7be2995af1c97"></a>

### `push_back(value: String) → bool`

Добавляет строковый элемент в конец массива.

<a id="entry-9e12fb08af5c82"></a>

### `remove_at(index: int) → void`

Удаляет элемент из массива по индексу.

<a id="entry-17025b5320702c"></a>

### `resize(new_size: int) → int`

Устанавливает размер массива. Если массив увеличивается, резервирует элементы в конце массива. Если массив уменьшается, усекает массив до нового размера. Вызов `resize` один раз и назначение новых значений быстрее, чем добавление новых элементов по одному. 
Возвращает `OK` в случае успеха или одну из следующих констант `Error`, если этот метод не удался: `ERR_INVALID_PARAMETER`, если размер отрицательный, или `ERR_OUT_OF_MEMORY`, если выделение памяти не удается. Используйте `size`, чтобы узнать фактический размер массива после изменения размера.

<a id="entry-e0d7b6901ef649"></a>

### `reverse() → void`

Инвертирует порядок элементов в массиве.

<a id="entry-1abd844d84b0d5"></a>

### `rfind(value: String, from: int = -1) → int`

Модификаторы `const`

Поиск в массиве в обратном порядке. При желании можно передать начальный индекс поиска. Если отрицательный, начальный индекс считается относительно конца массива.

<a id="entry-316b9792ce87c2"></a>

### `set(index: int, value: String) → void`

Изменяет [String](type-String.md) по указанному индексу.

<a id="entry-5f2e8df81dbe9a"></a>

### `size() → int`

Модификаторы `const`

Возвращает число элементов в массиве.

<a id="entry-c794ff1410940e"></a>

### `slice(begin: int, end: int = 2147483647) → PackedStringArray`

Модификаторы `const`

Возвращает срез [PackedStringArray](type-PackedStringArray.md) от `begin` (включительно) до `end` (исключительно) как новый [PackedStringArray](type-PackedStringArray.md).
Абсолютное значение `begin` и `end` будет ограничено размером массива, поэтому значение по умолчанию для `end` делает его срезом по размеру массива по умолчанию (т. е. `arr.slice(1)` является сокращением для `arr.slice(1, arr.size())`).
Если `begin` или `end` отрицательны, они будут относительными к концу массива (т. е. `arr.slice(0, -2)` является сокращением для `arr.slice(0, arr.size() - 2)`).

<a id="entry-2afa618df51000"></a>

### `sort() → void`

Сортирует элементы массива в порядке возрастания.

<a id="entry-43ffde2bc86ed0"></a>

### `to_byte_array() → PackedByteArray`

Модификаторы `const`

Возвращает [PackedByteArray](type-PackedByteArray.md) с каждой строкой, закодированной как UTF-8. Строки заканчиваются `null`.

## Конструкторы

<a id="entry-ebcd2a8d83bd16"></a>

### `PackedStringArray() → PackedStringArray`

Создает пустой [PackedStringArray](type-PackedStringArray.md).

<a id="entry-f26cdf0a97d4ed"></a>

### `PackedStringArray(from: PackedStringArray) → PackedStringArray`

Создает [PackedStringArray](type-PackedStringArray.md) как копию заданного [PackedStringArray](type-PackedStringArray.md).

<a id="entry-25569559fd6d1d"></a>

### `PackedStringArray(from: Array) → PackedStringArray`

Создает новый [PackedStringArray](type-PackedStringArray.md). При желании можно передать универсальный [Array](type-Array.md), который будет преобразован.

## Операторы

<a id="entry-ef3022edc5fccf"></a>

### `operator !=(right: PackedStringArray) → bool`

Возвращает `true`, если содержимое массивов различается.

<a id="entry-7047636e595296"></a>

### `operator +(right: PackedStringArray) → PackedStringArray`

Возвращает новый [PackedStringArray](type-PackedStringArray.md) с содержимым `right`, добавленным в конец этого массива. Для лучшей производительности рассмотрите возможность использования `append_array` вместо этого.

<a id="entry-33037945d3aa54"></a>

### `operator ==(right: PackedStringArray) → bool`

Возвращает `true`, если содержимое обоих массивов одинаково, т.е. они имеют все одинаковые [String](type-String.md) в соответствующих индексах.

<a id="entry-7dca92f34d46bf"></a>

### `operator [](index: int) → String`

Возвращает [String](type-String.md) по индексу `index`. Отрицательные индексы можно использовать для доступа к элементам, начиная с конца. Использование индекса за пределами массива приведет к ошибке.

## Операции бинарного интерфейса Variant

Тип значения при индексировании · `String`

Отдельный деструктор · да. Доступ по ключу · нет.

- `PackedStringArray == Variant → bool`
- `PackedStringArray != Variant → bool`
- `PackedStringArray not  → bool`
- `PackedStringArray in Dictionary → bool`
- `PackedStringArray in Array → bool`
- `PackedStringArray == PackedStringArray → bool`
- `PackedStringArray != PackedStringArray → bool`
- `PackedStringArray + PackedStringArray → PackedStringArray`
- Конструктор ABI №0 · `PackedStringArray()`
- Конструктор ABI №1 · `PackedStringArray(from: PackedStringArray)`
- Конструктор ABI №2 · `PackedStringArray(from: Array)`
