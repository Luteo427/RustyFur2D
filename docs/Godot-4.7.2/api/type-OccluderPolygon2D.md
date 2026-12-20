# OccluderPolygon2D

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/OccluderPolygon2D.xml)

Определяет 2D-полигон для LightOccluder2D.

Редактор, который поможет вам нарисовать 2D-полигон, используемый в качестве ресурса для [LightOccluder2D](type-LightOccluder2D.md).

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Свойства

<a id="entry-8d8c6a3c521b8c"></a>

### `closed`

Тип `bool` · Запись `set_closed` · Чтение `is_closed` · По умолчанию `true`

Если `true`, закрывает многоугольник. Закрытый OccluderPolygon2D закрывает свет, идущий с любого направления. Открытый OccluderPolygon2D закрывает свет только в направлении своего контура.

<a id="entry-d7143d537af87e"></a>

### `cull_mode`

Тип `int` · Запись `set_cull_mode` · Чтение `get_cull_mode` · Перечисление `OccluderPolygon2D.CullMode` · По умолчанию `0`

Режим отбраковки, который следует использовать.

<a id="entry-dd66cfd567ea58"></a>

### `polygon`

Тип `PackedVector2Array` · Запись `set_polygon` · Чтение `get_polygon` · По умолчанию `PackedVector2Array()`

Массив [Vector2](type-Vector2.md) с индексом положений вершин многоугольника.

## Константы и перечисления

<a id="entry-519ae620da6f0c"></a>

### `CULL_DISABLED`

Значение `0` · Перечисление `CullMode`

Отбраковка отключена. См. `cull_mode`.

<a id="entry-ec0d0b473d888a"></a>

### `CULL_CLOCKWISE`

Значение `1` · Перечисление `CullMode`

Отбраковка производится по часовой стрелке. См. `cull_mode`.

<a id="entry-c735b845482dd3"></a>

### `CULL_COUNTER_CLOCKWISE`

Значение `2` · Перечисление `CullMode`

Отбраковка производится против часовой стрелки. См. `cull_mode`.

## Дополнительные методы в дампе Windows

<a id="entry-d204b5cf28cf25"></a>

### `set_closed(closed: bool) → void`

[light_occluder_2d.cpp, строка 103](../source/scene/04aa31074fd3f3.html#f4)

Записывает значение свойства `closed`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-6bff07b25121a8"></a>

### `is_closed() → bool`

[light_occluder_2d.cpp, строка 114](../source/scene/04aa31074fd3f3.html#f5)

Возвращает значение свойства `closed`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-92013cfac29e78"></a>

### `set_cull_mode(cull_mode: enum::OccluderPolygon2D.CullMode) → void`

[light_occluder_2d.cpp, строка 118](../source/scene/04aa31074fd3f3.html#f6)

Записывает значение свойства `cull_mode`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-c2ba1e07b9c064"></a>

### `get_cull_mode() → enum::OccluderPolygon2D.CullMode`

[light_occluder_2d.cpp, строка 123](../source/scene/04aa31074fd3f3.html#f7)

Возвращает значение свойства `cull_mode`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-53e37e21899886"></a>

### `set_polygon(polygon: PackedVector2Array) → void`

[light_occluder_2d.cpp, строка 91](../source/scene/04aa31074fd3f3.html#f2)

Записывает значение свойства `polygon`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-903384ed5b42fd"></a>

### `get_polygon() → PackedVector2Array`

[light_occluder_2d.cpp, строка 99](../source/scene/04aa31074fd3f3.html#f3)

Возвращает значение свойства `polygon`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/2d/light_occluder_2d.cpp](../source/scene/04aa31074fd3f3.html)
