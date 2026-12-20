# NavigationPathQueryResult3D

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/NavigationPathQueryResult3D.xml)

Представляет собой результат запроса на поиск трехмерного пути.

Этот класс хранит результат запроса пути трехмерной навигации из [NavigationServer3D](type-NavigationServer3D.md).

**experimental** 

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Руководства

- [Using NavigationPathQueryObjects](../manual/tutorials/navigation/navigation_using_navigationpathqueryobjects.html)

## Методы

<a id="entry-fdb0b93d8bfbc8"></a>

### `reset() → void`

[navigation_path_query_result_3d.cpp, строка 67](../source/servers/007e9c02d0ce1d.html#f8)

Сбросить объект результата в исходное состояние. Это полезно для повторного использования объекта в нескольких запросах.

## Свойства

<a id="entry-35f35ca3f42084"></a>

### `path`

Тип `PackedVector3Array` · Запись `set_path` · Чтение `get_path` · По умолчанию `PackedVector3Array()`

Результирующий массив путей из навигационного запроса. Все позиции массива путей находятся в глобальных координатах. Без настраиваемых параметров запроса это тот же путь, который возвращается `NavigationServer3D.map_get_path`.

<a id="entry-503d524b86ed09"></a>

### `path_length`

Тип `float` · Запись `set_path_length` · Чтение `get_path_length` · По умолчанию `0.0`

Возвращает длину пути.

<a id="entry-b044ba8e71a3d8"></a>

### `path_owner_ids`

Тип `PackedInt64Array` · Запись `set_path_owner_ids` · Чтение `get_path_owner_ids` · По умолчанию `PackedInt64Array()`

`ObjectID` [Object](type-Object.md), которые управляют регионами и связями, через которые проходит каждая точка пути.

<a id="entry-648590bab93e10"></a>

### `path_rids`

Тип `RID[]` · Запись `set_path_rids` · Чтение `get_path_rids` · По умолчанию `[]`

[RID](type-RID.md) регионов и связей, через которые проходит каждая точка пути.

<a id="entry-c517a2092d7be5"></a>

### `path_types`

Тип `PackedInt32Array` · Запись `set_path_types` · Чтение `get_path_types` · По умолчанию `PackedInt32Array()`

Тип навигационного примитива (регион или ссылка), через который проходит каждая точка пути.

## Константы и перечисления

<a id="entry-47970cb7196f68"></a>

### `PATH_SEGMENT_TYPE_REGION`

Значение `0` · Перечисление `PathSegmentType`

Этот участок пути проходит через регион.

<a id="entry-02297cafb8c19e"></a>

### `PATH_SEGMENT_TYPE_LINK`

Значение `1` · Перечисление `PathSegmentType`

Этот участок пути проходит через ссылку.

## Дополнительные методы в дампе Windows

<a id="entry-07fc004bf1bdc8"></a>

### `set_path(path: PackedVector3Array) → void`

[navigation_path_query_result_3d.cpp, строка 35](../source/servers/007e9c02d0ce1d.html#f0)

Записывает значение свойства `path`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-c0146c3bdff557"></a>

### `get_path() → PackedVector3Array`

[navigation_path_query_result_3d.cpp, строка 39](../source/servers/007e9c02d0ce1d.html#f1)

Возвращает значение свойства `path`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-ecca113c6a7694"></a>

### `set_path_types(path_types: PackedInt32Array) → void`

[navigation_path_query_result_3d.cpp, строка 43](../source/servers/007e9c02d0ce1d.html#f2)

Записывает значение свойства `path_types`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-9de2526cf6727b"></a>

### `get_path_types() → PackedInt32Array`

[navigation_path_query_result_3d.cpp, строка 47](../source/servers/007e9c02d0ce1d.html#f3)

Возвращает значение свойства `path_types`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-2097eb3a29125b"></a>

### `set_path_rids(path_rids: typedarray::RID) → void`

[navigation_path_query_result_3d.cpp, строка 51](../source/servers/007e9c02d0ce1d.html#f4)

Записывает значение свойства `path_rids`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-b29d97238567a0"></a>

### `get_path_rids() → typedarray::RID`

[navigation_path_query_result_3d.cpp, строка 55](../source/servers/007e9c02d0ce1d.html#f5)

Возвращает значение свойства `path_rids`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-b81214da59940c"></a>

### `set_path_owner_ids(path_owner_ids: PackedInt64Array) → void`

[navigation_path_query_result_3d.cpp, строка 59](../source/servers/007e9c02d0ce1d.html#f6)

Записывает значение свойства `path_owner_ids`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-8157dde399b727"></a>

### `get_path_owner_ids() → PackedInt64Array`

[navigation_path_query_result_3d.cpp, строка 63](../source/servers/007e9c02d0ce1d.html#f7)

Возвращает значение свойства `path_owner_ids`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-e1a49b4431e116"></a>

### `set_path_length(length: float) → void`

[navigation_path_query_result_3d.cpp, строка 115](../source/servers/007e9c02d0ce1d.html#f10)

Записывает значение свойства `path_length`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-38e2008e821003"></a>

### `get_path_length() → float`

[navigation_path_query_result_3d.cpp, строка 119](../source/servers/007e9c02d0ce1d.html#f11)

Возвращает значение свойства `path_length`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [servers/navigation_3d/navigation_path_query_result_3d.cpp](../source/servers/007e9c02d0ce1d.html)
