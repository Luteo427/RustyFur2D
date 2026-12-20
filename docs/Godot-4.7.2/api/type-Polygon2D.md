# Polygon2D

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Node2D](type-Node2D.md) → [CanvasItem](type-CanvasItem.md) → [Node](type-Node.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/Polygon2D.xml)

Двумерный полигон.

Polygon2D определяется набором точек. Каждая точка соединена со следующей, а последняя точка соединена с первой, в результате чего получается замкнутый многоугольник. Polygon2D можно заполнить цветом (сплошным или градиентным) или заданной текстурой.

core · Создание экземпляра через ClassDB доступно

## Методы

<a id="entry-c3dbb5096f179a"></a>

### `add_bone(path: NodePath, weights: PackedFloat32Array) → void`

[polygon_2d.cpp, строка 567](../source/scene/1d9c4d2651c2b9.html#f38)

Добавляет кость с указанными `path` и `weights`.

<a id="entry-fe0a2991c4729e"></a>

### `clear_bones() → void`

[polygon_2d.cpp, строка 593](../source/scene/1d9c4d2651c2b9.html#f43)

Удаляет все кости из этого [Polygon2D](type-Polygon2D.md).

<a id="entry-f92a66beae15be"></a>

### `erase_bone(index: int) → void`

[polygon_2d.cpp, строка 588](../source/scene/1d9c4d2651c2b9.html#f42)

Удаляет указанную кость из этого [Polygon2D](type-Polygon2D.md).

<a id="entry-7d15e6e3efc33e"></a>

### `get_bone_count() → int`

[polygon_2d.cpp, строка 574](../source/scene/1d9c4d2651c2b9.html#f39)

Модификаторы `const`

Возвращает количество костей в этом [Polygon2D](type-Polygon2D.md).

<a id="entry-19bef06c62d380"></a>

### `get_bone_path(index: int) → NodePath`

[polygon_2d.cpp, строка 578](../source/scene/1d9c4d2651c2b9.html#f40)

Модификаторы `const`

Возвращает путь к узлу, связанному с указанной костью.

<a id="entry-b0076efea4a5f0"></a>

### `get_bone_weights(index: int) → PackedFloat32Array`

[polygon_2d.cpp, строка 583](../source/scene/1d9c4d2651c2b9.html#f41)

Модификаторы `const`

Возвращает значения веса указанной кости.

<a id="entry-020800f7099c78"></a>

### `set_bone_path(index: int, path: NodePath) → void`

[polygon_2d.cpp, строка 603](../source/scene/1d9c4d2651c2b9.html#f45)

Устанавливает путь к узлу, связанному с указанной костью.

<a id="entry-f28258aa1f430d"></a>

### `set_bone_weights(index: int, weights: PackedFloat32Array) → void`

[polygon_2d.cpp, строка 597](../source/scene/1d9c4d2651c2b9.html#f44)

Устанавливает значения веса для указанной кости.

## Свойства

<a id="entry-c0a8937e4628f1"></a>

### `antialiased`

Тип `bool` · Запись `set_antialiased` · Чтение `get_antialiased` · По умолчанию `false`

Если `true`, края полигонов будут сглажены.

<a id="entry-da950eb218d3eb"></a>

### `color`

Тип `Color` · Запись `set_color` · Чтение `get_color` · По умолчанию `Color(1, 1, 1, 1)` · keywords `colour`

Цвет заливки полигона. Если задано `texture`, оно будет умножено на этот цвет. Это также будет цвет по умолчанию для вершин, не заданных в `vertex_colors`.

<a id="entry-d7c88f8f07457c"></a>

### `internal_vertex_count`

Тип `int` · Запись `set_internal_vertex_count` · Чтение `get_internal_vertex_count` · По умолчанию `0`

Количество внутренних вершин, используемых для UV-развертки.

<a id="entry-f3ff985ae7af2a"></a>

### `invert_border`

Тип `float` · Запись `set_invert_border` · Чтение `get_invert_border` · По умолчанию `100.0`

Добавлен отступ, применяемый к ограничивающему прямоугольнику, когда `invert_enabled` установлен на `true`. Установка слишком маленького значения может привести к ошибке «Bad Polygon».

<a id="entry-419df63eff9355"></a>

### `invert_enabled`

Тип `bool` · Запись `set_invert_enabled` · Чтение `get_invert_enabled` · По умолчанию `false`

Если `true`, многоугольник будет инвертирован, включая область за пределами определенных точек и простираясь до `invert_border`.

<a id="entry-6aeaa3aa977719"></a>

### `offset`

Тип `Vector2` · Запись `set_offset` · Чтение `get_offset` · По умолчанию `Vector2(0, 0)`

Смещение, примененное к каждой вершине.

<a id="entry-dd66cfd567ea58"></a>

### `polygon`

Тип `PackedVector2Array` · Запись `set_polygon` · Чтение `get_polygon` · По умолчанию `PackedVector2Array()`

Список вершин полигона. Конечная точка будет соединена с первой.

<a id="entry-fe53a02f37ad60"></a>

### `polygons`

Тип `Array` · Запись `set_polygons` · Чтение `get_polygons` · По умолчанию `[]`

Список полигонов, в случае если представлено более одного. Каждый отдельный полигон хранится как [PackedInt32Array](type-PackedInt32Array.md), где каждое [int](type-int.md) — это индекс точки в `polygon`. Если пусто, это свойство будет проигнорировано, и полученный один полигон будет составлен из всех точек в `polygon` в том порядке, в котором они хранятся.

<a id="entry-695e8b618afa21"></a>

### `skeleton`

Тип `NodePath` · Запись `set_skeleton` · Чтение `get_skeleton` · По умолчанию `NodePath("")`

Путь к узлу [Skeleton2D](type-Skeleton2D.md), используемому для скелетных деформаций этого полигона. Если пусто или недействительно, скелетные деформации не будут использоваться.

<a id="entry-88695f6d58f6ea"></a>

### `texture`

Тип `Texture2D` · Запись `set_texture` · Чтение `get_texture`

Текстура заливки полигона. Используйте `uv` для установки координат текстуры.

<a id="entry-979976c4055ad7"></a>

### `texture_offset`

Тип `Vector2` · Запись `set_texture_offset` · Чтение `get_texture_offset` · По умолчанию `Vector2(0, 0)`

Величина смещения `texture` полигона. Если установлено значение `Vector2(0, 0)`, начало координат текстуры (ее верхний левый угол) будет размещено в позиции полигона.

<a id="entry-bd1eb8563a974a"></a>

### `texture_rotation`

Тип `float` · Запись `set_texture_rotation` · Чтение `get_texture_rotation` · По умолчанию `0.0`

Вращение текстуры в радианах.

<a id="entry-222c8d9ecd5573"></a>

### `texture_scale`

Тип `Vector2` · Запись `set_texture_scale` · Чтение `get_texture_scale` · По умолчанию `Vector2(1, 1)`

Величина для умножения координат `uv` при использовании `texture`. Большие значения делают текстуру меньше, и наоборот.

<a id="entry-1cf4f4185afb9a"></a>

### `uv`

Тип `PackedVector2Array` · Запись `set_uv` · Чтение `get_uv` · По умолчанию `PackedVector2Array()`

Координаты текстуры для каждой вершины полигона. Должно быть одно значение UV на вершину полигона. Если их меньше, неопределенные вершины будут использовать `Vector2(0, 0)`.

<a id="entry-d02e7096191700"></a>

### `vertex_colors`

Тип `PackedColorArray` · Запись `set_vertex_colors` · Чтение `get_vertex_colors` · По умолчанию `PackedColorArray()`

Цвет для каждой вершины. Цвета интерполируются между вершинами, что приводит к плавным градиентам. Должен быть один на вершину полигона. Если их меньше, неопределенные вершины будут использовать `color`.

## Дополнительные методы в дампе Windows

<a id="entry-53e37e21899886"></a>

### `set_polygon(polygon: PackedVector2Array) → void`

[polygon_2d.cpp, строка 440](../source/scene/1d9c4d2651c2b9.html#f10)

Записывает значение свойства `polygon`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-903384ed5b42fd"></a>

### `get_polygon() → PackedVector2Array`

[polygon_2d.cpp, строка 446](../source/scene/1d9c4d2651c2b9.html#f11)

Возвращает значение свойства `polygon`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-aea6e8b16a5889"></a>

### `set_uv(uv: PackedVector2Array) → void`

[polygon_2d.cpp, строка 458](../source/scene/1d9c4d2651c2b9.html#f14)

Записывает значение свойства `uv`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-98515a16ce0980"></a>

### `get_uv() → PackedVector2Array`

[polygon_2d.cpp, строка 463](../source/scene/1d9c4d2651c2b9.html#f15)

Возвращает значение свойства `uv`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-5852d14330e554"></a>

### `set_color(color: Color) → void`

[polygon_2d.cpp, строка 476](../source/scene/1d9c4d2651c2b9.html#f18)

Записывает значение свойства `color`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-465d04b33bcdb0"></a>

### `get_color() → Color`

[polygon_2d.cpp, строка 481](../source/scene/1d9c4d2651c2b9.html#f19)

Возвращает значение свойства `color`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-e1225dbd642f63"></a>

### `set_polygons(polygons: Array) → void`

[polygon_2d.cpp, строка 467](../source/scene/1d9c4d2651c2b9.html#f16)

Записывает значение свойства `polygons`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-1fd0194f47d89b"></a>

### `get_polygons() → Array`

[polygon_2d.cpp, строка 472](../source/scene/1d9c4d2651c2b9.html#f17)

Возвращает значение свойства `polygons`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-d8936b72e3563b"></a>

### `set_vertex_colors(vertex_colors: PackedColorArray) → void`

[polygon_2d.cpp, строка 485](../source/scene/1d9c4d2651c2b9.html#f20)

Записывает значение свойства `vertex_colors`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-f4b8cacc99a0d6"></a>

### `get_vertex_colors() → PackedColorArray`

[polygon_2d.cpp, строка 490](../source/scene/1d9c4d2651c2b9.html#f21)

Возвращает значение свойства `vertex_colors`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-da435adb1bf42e"></a>

### `set_texture(texture: Texture2D) → void`

[polygon_2d.cpp, строка 494](../source/scene/1d9c4d2651c2b9.html#f22)

Записывает значение свойства `texture`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-cd8d485624faab"></a>

### `get_texture() → Texture2D`

[polygon_2d.cpp, строка 499](../source/scene/1d9c4d2651c2b9.html#f23)

Возвращает значение свойства `texture`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-12cb0b54c94f12"></a>

### `set_texture_offset(texture_offset: Vector2) → void`

[polygon_2d.cpp, строка 503](../source/scene/1d9c4d2651c2b9.html#f24)

Записывает значение свойства `texture_offset`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-380058e0591f1f"></a>

### `get_texture_offset() → Vector2`

[polygon_2d.cpp, строка 508](../source/scene/1d9c4d2651c2b9.html#f25)

Возвращает значение свойства `texture_offset`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-7a1ed9f99c4aae"></a>

### `set_texture_rotation(texture_rotation: float) → void`

[polygon_2d.cpp, строка 512](../source/scene/1d9c4d2651c2b9.html#f26)

Записывает значение свойства `texture_rotation`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-fd4cfba7849f5f"></a>

### `get_texture_rotation() → float`

[polygon_2d.cpp, строка 517](../source/scene/1d9c4d2651c2b9.html#f27)

Возвращает значение свойства `texture_rotation`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-3153d6da251d92"></a>

### `set_texture_scale(texture_scale: Vector2) → void`

[polygon_2d.cpp, строка 521](../source/scene/1d9c4d2651c2b9.html#f28)

Записывает значение свойства `texture_scale`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-0a6698f8debd91"></a>

### `get_texture_scale() → Vector2`

[polygon_2d.cpp, строка 526](../source/scene/1d9c4d2651c2b9.html#f29)

Возвращает значение свойства `texture_scale`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-c9127962fb8f43"></a>

### `set_invert_enabled(invert: bool) → void`

Записывает значение свойства `invert_enabled`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-4ec23cd031efb7"></a>

### `get_invert_enabled() → bool`

Возвращает значение свойства `invert_enabled`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-12b86b6b775095"></a>

### `set_antialiased(antialiased: bool) → void`

[polygon_2d.cpp, строка 539](../source/scene/1d9c4d2651c2b9.html#f32)

Записывает значение свойства `antialiased`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-b9f48727ca62a0"></a>

### `get_antialiased() → bool`

[polygon_2d.cpp, строка 544](../source/scene/1d9c4d2651c2b9.html#f33)

Возвращает значение свойства `antialiased`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-18a3b766f4b0d3"></a>

### `set_invert_border(invert_border: float) → void`

[polygon_2d.cpp, строка 548](../source/scene/1d9c4d2651c2b9.html#f34)

Записывает значение свойства `invert_border`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-abf6551db5d9a6"></a>

### `get_invert_border() → float`

[polygon_2d.cpp, строка 553](../source/scene/1d9c4d2651c2b9.html#f35)

Возвращает значение свойства `invert_border`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-24c70a9f965827"></a>

### `set_offset(offset: Vector2) → void`

[polygon_2d.cpp, строка 557](../source/scene/1d9c4d2651c2b9.html#f36)

Записывает значение свойства `offset`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-6e5df15c6ede7f"></a>

### `get_offset() → Vector2`

[polygon_2d.cpp, строка 563](../source/scene/1d9c4d2651c2b9.html#f37)

Возвращает значение свойства `offset`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-c2a1da3fba3b17"></a>

### `set_skeleton(skeleton: NodePath) → void`

[polygon_2d.cpp, строка 629](../source/scene/1d9c4d2651c2b9.html#f48)

Записывает значение свойства `skeleton`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-54093604455ff4"></a>

### `get_skeleton() → NodePath`

[polygon_2d.cpp, строка 637](../source/scene/1d9c4d2651c2b9.html#f49)

Возвращает значение свойства `skeleton`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-a1fe8375893797"></a>

### `set_internal_vertex_count(internal_vertex_count: int) → void`

[polygon_2d.cpp, строка 450](../source/scene/1d9c4d2651c2b9.html#f12)

Записывает значение свойства `internal_vertex_count`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-73f66c0424001c"></a>

### `get_internal_vertex_count() → int`

[polygon_2d.cpp, строка 454](../source/scene/1d9c4d2651c2b9.html#f13)

Возвращает значение свойства `internal_vertex_count`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/2d/polygon_2d.cpp](../source/scene/1d9c4d2651c2b9.html)
