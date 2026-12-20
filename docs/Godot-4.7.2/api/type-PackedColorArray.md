# PackedColorArray

[Указатель типов](README.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/PackedColorArray.xml)

Упакованный массив [Color](type-Color.md).

Массив, специально предназначенный для хранения [Color](type-Color.md). Плотно упаковывает данные, поэтому экономит память при больших размерах массивов.
**Различия между упакованными массивами, типизированными массивами и нетипизированными массивами:** Упакованные массивы, как правило, быстрее итерируются и изменяются по сравнению с типизированным массивом того же типа (например, [PackedColorArray](type-PackedColorArray.md) против `Array[Color](type-Color.md)`). Кроме того, упакованные массивы потребляют меньше памяти. В качестве недостатка, упакованные массивы менее гибкие, поскольку они не предлагают столько удобных методов, таких как `Array.map`. Типизированные массивы, в свою очередь, быстрее итерируются и изменяются, чем нетипизированные массивы.
**Примечание:** Упакованные массивы всегда передаются по ссылке. Чтобы получить копию массива, которую можно изменять независимо от исходного массива, используйте `duplicate`. Это *не* относится к встроенным свойствам и методам. В этих случаях возвращаемый упакованный массив является копией, и его изменение *не* повлияет на исходное значение. Чтобы обновить встроенное свойство этого типа, измените возвращаемый массив, а затем снова присвойте его свойству.
**Примечание:** В логическом контексте упакованный массив будет оцениваться как `false`, если он пуст. В противном случае упакованный массив всегда будет оцениваться как `true`.

## Методы

<a id="entry-fea984874fedaf"></a>

### `append(value: Color) → bool`

Добавляет элемент в конец массива (псевдоним `push_back`).

<a id="entry-ce6686064974cd"></a>

### `append_array(array: PackedColorArray) → void`

Добавляет [PackedColorArray](type-PackedColorArray.md) в конец этого массива.

<a id="entry-13d14738fefa08"></a>

### `bsearch(value: Color, before: bool = true) → int`

Модификаторы `const`

Находит индекс существующего значения (или индекс вставки, который поддерживает порядок сортировки, если значение еще не присутствует в массиве) с помощью бинарного поиска. При желании можно передать спецификатор `before`. Если `false`, возвращаемый индекс следует после всех существующих записей значения в массиве.
**Примечание:** Вызов `bsearch` для несортированного массива приводит к неожиданному поведению.

<a id="entry-4a6242806daaea"></a>

### `clear() → void`

Очищает массив. Это эквивалентно использованию `resize` с размером `0`.

<a id="entry-44e0e27eebfbae"></a>

### `count(value: Color) → int`

Модификаторы `const`

Возвращает количество раз когда элемент встречается в массиве.

<a id="entry-01850e5ce79dda"></a>

### `duplicate() → PackedColorArray`

Модификаторы `const`

Создает копию массива и возвращает ее.

<a id="entry-bcb6d32df7b615"></a>

### `erase(value: Color) → bool`

Удаляет первое вхождение значения из массива и возвращает `true`. Если значение не существует в массиве, ничего не происходит и возвращается `false`. Чтобы удалить элемент по индексу, используйте `remove_at`.

<a id="entry-9212e245446f0c"></a>

### `fill(value: Color) → void`

Присваивает заданное значение всем элементам массива. Обычно это можно использовать вместе с `resize` для создания массива с заданным размером и инициализированными элементами.

<a id="entry-8f30e7b3f72159"></a>

### `find(value: Color, from: int = 0) → int`

Модификаторы `const`

Ищет в массиве значение и возвращает его индекс или `-1`, если не найдено. При желании можно передать начальный индекс поиска.

<a id="entry-8220b5de368a4b"></a>

### `get(index: int) → Color`

Модификаторы `const`

Возвращает значение [Color](type-Color.md) по заданному `index` в массиве. Если `index` выходит за пределы массива или имеет отрицательное значение, этот метод завершается с ошибкой и возвращает `Color(0, 0, 0, 1)`.
Этот метод похож (но не идентичен) оператору `[]`. Наиболее примечательно то, что при сбое этого метода выполнение проекта не приостанавливается, если он запускается из редактора.

<a id="entry-e9d5caeb18c180"></a>

### `has(value: Color) → bool`

Модификаторы `const`

Возвращает `true`, если массив содержит `value`.

<a id="entry-861f62dc76cfb0"></a>

### `insert(at_index: int, value: Color) → int`

Вставляет новый элемент в указанную позицию в массиве. Позиция должна быть допустимой или в конце массива (`idx == size()`).

<a id="entry-f4f50df614f5fd"></a>

### `is_empty() → bool`

Модификаторы `const`

Возвращает `true` если массив пустой.

<a id="entry-a805c0eb03d6e7"></a>

### `push_back(value: Color) → bool`

Добавляет значение в массив.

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

<a id="entry-248cec1e9af8ab"></a>

### `rfind(value: Color, from: int = -1) → int`

Модификаторы `const`

Поиск в массиве в обратном порядке. При желании можно передать начальный индекс поиска. Если отрицательный, начальный индекс считается относительно конца массива.

<a id="entry-d69bd778f45272"></a>

### `set(index: int, value: Color) → void`

Изменяет [Color](type-Color.md) по указанному индексу.

<a id="entry-5f2e8df81dbe9a"></a>

### `size() → int`

Модификаторы `const`

Возвращает число элементов в массиве.

<a id="entry-8de4f227b6737e"></a>

### `slice(begin: int, end: int = 2147483647) → PackedColorArray`

Модификаторы `const`

Возвращает срез [PackedColorArray](type-PackedColorArray.md) от `begin` (включительно) до `end` (исключительно) как новый [PackedColorArray](type-PackedColorArray.md).
Абсолютное значение `begin` и `end` будет ограничено размером массива, поэтому значение по умолчанию для `end` делает его срезом по размеру массива по умолчанию (т. е. `arr.slice(1)` является сокращением для `arr.slice(1, arr.size())`).
Если `begin` или `end` отрицательны, они будут относительными к концу массива (т. е. `arr.slice(0, -2)` является сокращением для `arr.slice(0, arr.size() - 2)`).

<a id="entry-2afa618df51000"></a>

### `sort() → void`

Сортирует элементы массива в порядке возрастания.

<a id="entry-43ffde2bc86ed0"></a>

### `to_byte_array() → PackedByteArray`

Модификаторы `const`

Возвращает [PackedByteArray](type-PackedByteArray.md), в котором каждый цвет закодирован в байтах.

## Конструкторы

<a id="entry-3a25fdb5e929ff"></a>

### `PackedColorArray() → PackedColorArray`

Создает пустой [PackedColorArray](type-PackedColorArray.md).

<a id="entry-d6d19ac2177334"></a>

### `PackedColorArray(from: PackedColorArray) → PackedColorArray`

Создает [PackedColorArray](type-PackedColorArray.md) как копию заданного [PackedColorArray](type-PackedColorArray.md).

<a id="entry-a58ad0c4eb1aa2"></a>

### `PackedColorArray(from: Array) → PackedColorArray`

Создает новый [PackedColorArray](type-PackedColorArray.md). При желании вы можете передать общий [Array](type-Array.md), который будет преобразован.
**Примечание:** При инициализации [PackedColorArray](type-PackedColorArray.md) с элементами он должен быть инициализирован [Array](type-Array.md) значений [Color](type-Color.md):


```
var array = PackedColorArray([Color(0.1, 0.2, 0.3), Color(0.4, 0.5, 0.6)])
```

## Операторы

<a id="entry-513b884f91fdcc"></a>

### `operator !=(right: PackedColorArray) → bool`

Возвращает `true`, если содержимое массивов различается.

<a id="entry-592ea1d631e384"></a>

### `operator +(right: PackedColorArray) → PackedColorArray`

Возвращает новый [PackedColorArray](type-PackedColorArray.md) с содержимым `right`, добавленным в конец этого массива. Для лучшей производительности рассмотрите возможность использования `append_array` вместо этого.

<a id="entry-00b93d4b6212a2"></a>

### `operator ==(right: PackedColorArray) → bool`

Возвращает `true`, если содержимое обоих массивов одинаково, т.е. они имеют все одинаковые [Color](type-Color.md) в соответствующих индексах.

<a id="entry-6da269753a36b9"></a>

### `operator [](index: int) → Color`

Возвращает [Color](type-Color.md) по индексу `index`. Отрицательные индексы можно использовать для доступа к элементам, начиная с конца. Использование индекса за пределами массива приведет к ошибке.

## Операции бинарного интерфейса Variant

Тип значения при индексировании · `Color`

Отдельный деструктор · да. Доступ по ключу · нет.

- `PackedColorArray == Variant → bool`
- `PackedColorArray != Variant → bool`
- `PackedColorArray not  → bool`
- `PackedColorArray in Dictionary → bool`
- `PackedColorArray in Array → bool`
- `PackedColorArray == PackedColorArray → bool`
- `PackedColorArray != PackedColorArray → bool`
- `PackedColorArray + PackedColorArray → PackedColorArray`
- Конструктор ABI №0 · `PackedColorArray()`
- Конструктор ABI №1 · `PackedColorArray(from: PackedColorArray)`
- Конструктор ABI №2 · `PackedColorArray(from: Array)`
