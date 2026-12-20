# NavigationMeshSourceGeometryData2D

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/NavigationMeshSourceGeometryData2D.xml)

Контейнер для проанализированных исходных геометрических данных, используемых при запекании навигационной сетки.

Контейнер для проанализированных исходных геометрических данных, используемых при запекании навигационной сетки.

**experimental** 

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Методы

<a id="entry-a59821bcfcaf58"></a>

### `add_obstruction_outline(shape_outline: PackedVector2Array) → void`

[navigation_mesh_source_geometry_data_2d.cpp, строка 166](../source/scene/262c14283beb2c.html#f16)

Добавляет точки контура фигуры в качестве области препятствий.

<a id="entry-f0e7a00459a47c"></a>

### `add_projected_obstruction(vertices: PackedVector2Array, carve: bool) → void`

[navigation_mesh_source_geometry_data_2d.cpp, строка 195](../source/scene/262c14283beb2c.html#f18)

Добавляет проецируемую форму препятствия к исходной геометрии. Если `carve` равен `true`, то вырезанная форма не будет затронута дополнительными смещениями (например, радиусом агента) процесса запекания навигационной сетки.

<a id="entry-b099f79a595176"></a>

### `add_traversable_outline(shape_outline: PackedVector2Array) → void`

[navigation_mesh_source_geometry_data_2d.cpp, строка 153](../source/scene/262c14283beb2c.html#f15)

Добавляет точки контура фигуры в качестве проходимой области.

<a id="entry-0d32c0296af2fc"></a>

### `append_obstruction_outlines(obstruction_outlines: PackedVector2Array[]) → void`

[navigation_mesh_source_geometry_data_2d.cpp, строка 143](../source/scene/262c14283beb2c.html#f14)

Добавляет еще один массив `obstruction_outlines` в конец существующего массива контуров препятствий.

<a id="entry-836539dd2c3c5c"></a>

### `append_traversable_outlines(traversable_outlines: PackedVector2Array[]) → void`

[navigation_mesh_source_geometry_data_2d.cpp, строка 133](../source/scene/262c14283beb2c.html#f13)

Добавляет еще один массив `traversable_outlines` в конец существующего массива проходимых контуров.

<a id="entry-4a6242806daaea"></a>

### `clear() → void`

[navigation_mesh_source_geometry_data_2d.cpp, строка 36](../source/scene/262c14283beb2c.html#f0)

Очищает внутренние данные.

<a id="entry-7728b04afe41f8"></a>

### `clear_projected_obstructions() → void`

[navigation_mesh_source_geometry_data_2d.cpp, строка 49](../source/scene/262c14283beb2c.html#f2)

Устраняет все возникающие препятствия.

<a id="entry-099404434eb1e3"></a>

### `get_bounds() → Rect2`

[navigation_mesh_source_geometry_data_2d.cpp, строка 295](../source/scene/262c14283beb2c.html#f26)

Возвращает ограничивающий прямоугольник, выровненный по осям, который охватывает все сохраненные геометрические данные. Границы вычисляются при вызове этой функции, а результат кэшируется до тех пор, пока не будут сделаны дальнейшие изменения геометрии.

<a id="entry-4e29ddef4e2cd8"></a>

### `get_obstruction_outlines() → PackedVector2Array[]`

[navigation_mesh_source_geometry_data_2d.cpp, строка 122](../source/scene/262c14283beb2c.html#f12)

Модификаторы `const`

Возвращает все массивы контуров препятствий областей.

<a id="entry-efe6962c99e30a"></a>

### `get_projected_obstructions() → Array`

[navigation_mesh_source_geometry_data_2d.cpp, строка 244](../source/scene/262c14283beb2c.html#f21)

Модификаторы `const`

Возвращает спроецированные препятствия как [Array](type-Array.md) словарей. Каждый [Dictionary](type-Dictionary.md) содержит следующие записи:
- `vertices` - [PackedFloat32Array](type-PackedFloat32Array.md), который определяет точки контура спроецированной формы.
- `carve` - [bool](type-bool.md), который определяет, как спроецированная форма влияет на запекание навигационной сетки. Если `true`, спроецированная форма не будет затронута дополнительными смещениями, например, радиусом агента.

<a id="entry-995fdd20b162d2"></a>

### `get_traversable_outlines() → PackedVector2Array[]`

[navigation_mesh_source_geometry_data_2d.cpp, строка 102](../source/scene/262c14283beb2c.html#f10)

Модификаторы `const`

Возвращает все массивы контуров проходимой области.

<a id="entry-be5b4280b5d0db"></a>

### `has_data() → bool`

[navigation_mesh_source_geometry_data_2d.cpp, строка 44](../source/scene/262c14283beb2c.html#f1)

Возвращает `true`, если существуют проанализированные исходные геометрические данные.

<a id="entry-6f39aabafb0983"></a>

### `merge(other_geometry: NavigationMeshSourceGeometryData2D) → void`

[navigation_mesh_source_geometry_data_2d.cpp, строка 179](../source/scene/262c14283beb2c.html#f17)

Добавляет данные геометрии другого [NavigationMeshSourceGeometryData2D](type-NavigationMeshSourceGeometryData2D.md) к данным запекания навигационной сетки.

<a id="entry-b343601fa03e8a"></a>

### `set_obstruction_outlines(obstruction_outlines: PackedVector2Array[]) → void`

[navigation_mesh_source_geometry_data_2d.cpp, строка 113](../source/scene/262c14283beb2c.html#f11)

Устанавливает все массивы контуров областей препятствий.

<a id="entry-c1dc5fef94ce50"></a>

### `set_projected_obstructions(projected_obstructions: Array) → void`

[navigation_mesh_source_geometry_data_2d.cpp, строка 215](../source/scene/262c14283beb2c.html#f19)

Устанавливает спроецированные препятствия с помощью массива словарей со следующими парами ключ-значение:



```gdscript
"vertices" : PackedFloat32Array
"carve" : bool
```

<a id="entry-6495225476c722"></a>

### `set_traversable_outlines(traversable_outlines: PackedVector2Array[]) → void`

[navigation_mesh_source_geometry_data_2d.cpp, строка 93](../source/scene/262c14283beb2c.html#f9)

Задает все массивы контуров проходимой области.

## Реализация в исходниках

- [scene/resources/2d/navigation_mesh_source_geometry_data_2d.cpp](../source/scene/262c14283beb2c.html)
- [scene/resources/2d/navigation_mesh_source_geometry_data_2d.h](../source/scene/1ff572f0a58738.html)
