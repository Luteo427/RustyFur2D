# NavigationMeshSourceGeometryData3D

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/NavigationMeshSourceGeometryData3D.xml)

Контейнер для проанализированных исходных геометрических данных, используемых при запекании навигационной сетки.

Контейнер для проанализированных исходных геометрических данных, используемых при запекании навигационной сетки.

**experimental** 

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Методы

<a id="entry-d31a3d554388aa"></a>

### `add_faces(faces: PackedVector3Array, xform: Transform3D) → void`

[navigation_mesh_source_geometry_data_3d.cpp, строка 221](../source/scene/9341a28c89f43b.html#f14)

Добавляет массив позиций вершин к геометрическим данным для запекания навигационной сетки для формирования триангулированных граней. Для каждой грани массив должен иметь три позиции вершин в порядке обхода по часовой стрелке. Поскольку ресурсы [NavigationMesh](type-NavigationMesh.md) не имеют преобразования, все позиции вершин должны быть смещены преобразованием узла с помощью `xform`.

<a id="entry-efe7af88a59791"></a>

### `add_mesh(mesh: Mesh, xform: Transform3D) → void`

[navigation_mesh_source_geometry_data_3d.cpp, строка 200](../source/scene/9341a28c89f43b.html#f12)

Добавляет геометрические данные ресурса [Mesh](type-Mesh.md) к данным запекания навигационной сетки. Сетка должна иметь допустимые данные триангулированной сетки, чтобы ее можно было рассмотреть. Поскольку ресурсы [NavigationMesh](type-NavigationMesh.md) не имеют преобразования, все позиции вершин должны быть смещены преобразованием узла с помощью `xform`.

<a id="entry-88280b8b74d0e5"></a>

### `add_mesh_array(mesh_array: Array, xform: Transform3D) → void`

[navigation_mesh_source_geometry_data_3d.cpp, строка 214](../source/scene/9341a28c89f43b.html#f13)

Добавляет [Array](type-Array.md) размером `Mesh.ARRAY_MAX` и с вершинами в индексе `Mesh.ARRAY_VERTEX` и индексами в индексе `Mesh.ARRAY_INDEX` к данным запекания навигационной сетки. Массив должен иметь допустимые данные триангулированной сетки, чтобы быть рассмотренным. Поскольку ресурсы [NavigationMesh](type-NavigationMesh.md) не имеют преобразования, все позиции вершин должны быть смещены преобразованием узла с помощью `xform`.

<a id="entry-fc60ccc61ab304"></a>

### `add_projected_obstruction(vertices: PackedVector3Array, elevation: float, height: float, carve: bool) → void`

[navigation_mesh_source_geometry_data_3d.cpp, строка 252](../source/scene/9341a28c89f43b.html#f16)

Добавляет проецируемую форму препятствия к исходной геометрии. Вершины `vertices` считаются спроецированными на плоскость с осями xz, расположенными на глобальной оси y `elevation` и выдавленными на величину `height`. Если `carve` имеет значение `true`, то вырезанная форма не будет затронута дополнительными смещениями (например, радиусом агента) процесса запекания навигационной сетки.

<a id="entry-1e1e2a6cd28b5d"></a>

### `append_arrays(vertices: PackedFloat32Array, indices: PackedInt32Array) → void`

[navigation_mesh_source_geometry_data_3d.cpp, строка 59](../source/scene/9341a28c89f43b.html#f4)

Добавляет массивы `vertices` и `indices` в конец существующих массивов. Добавляет существующий индекс как смещение к добавленным индексам.

<a id="entry-4a6242806daaea"></a>

### `clear() → void`

[navigation_mesh_source_geometry_data_3d.cpp, строка 79](../source/scene/9341a28c89f43b.html#f6)

Очищает внутренние данные.

<a id="entry-7728b04afe41f8"></a>

### `clear_projected_obstructions() → void`

[navigation_mesh_source_geometry_data_3d.cpp, строка 87](../source/scene/9341a28c89f43b.html#f7)

Устраняет все возникающие препятствия.

<a id="entry-c2aa2f9eaf059d"></a>

### `get_bounds() → AABB`

[navigation_mesh_source_geometry_data_3d.cpp, строка 362](../source/scene/9341a28c89f43b.html#f24)

Возвращает ограничивающий прямоугольник, выровненный по осям, который охватывает все сохраненные геометрические данные. Границы вычисляются при вызове этой функции, а результат кэшируется до тех пор, пока не будут сделаны дальнейшие изменения геометрии.

<a id="entry-74400ffa03bbb8"></a>

### `get_indices() → PackedInt32Array`

[navigation_mesh_source_geometry_data_3d.cpp, строка 54](../source/scene/9341a28c89f43b.html#f3)

Модификаторы `const`

Возвращает проанализированный массив индексов исходных геометрических данных.

<a id="entry-efe6962c99e30a"></a>

### `get_projected_obstructions() → Array`

[navigation_mesh_source_geometry_data_3d.cpp, строка 309](../source/scene/9341a28c89f43b.html#f19)

Модификаторы `const`

Возвращает спроецированные препятствия в виде [Array](type-Array.md) словарей. Каждый [Dictionary](type-Dictionary.md) содержит следующие записи:
- `vertices` - [PackedFloat32Array](type-PackedFloat32Array.md), определяющий точки контура спроецированной фигуры.
- `elevation` - [float](type-float.md), определяющий размещение спроецированной фигуры на оси Y.
- `height` - [float](type-float.md), определяющий, насколько спроецированная фигура выдавлена вдоль оси Y.
- `carve` - [bool](type-bool.md), определяющий, как препятствие влияет на запекание навигационной сетки. Если `true`, спроецированная фигура не будет затронута дополнительными смещениями, например, радиусом агента.

<a id="entry-e141741aad66f1"></a>

### `get_vertices() → PackedFloat32Array`

[navigation_mesh_source_geometry_data_3d.cpp, строка 42](../source/scene/9341a28c89f43b.html#f1)

Модификаторы `const`

Возвращает проанализированный массив вершин исходных геометрических данных.

<a id="entry-be5b4280b5d0db"></a>

### `has_data() → bool`

[navigation_mesh_source_geometry_data_3d.cpp, строка 74](../source/scene/9341a28c89f43b.html#f5)

Возвращает `true`, если существуют проанализированные исходные геометрические данные.

<a id="entry-ccae6747f6a4c3"></a>

### `merge(other_geometry: NavigationMeshSourceGeometryData3D) → void`

[navigation_mesh_source_geometry_data_3d.cpp, строка 228](../source/scene/9341a28c89f43b.html#f15)

Добавляет данные геометрии другого [NavigationMeshSourceGeometryData3D](type-NavigationMeshSourceGeometryData3D.md) к данным запекания навигационной сетки.

<a id="entry-4b117a8d9190ab"></a>

### `set_indices(indices: PackedInt32Array) → void`

[navigation_mesh_source_geometry_data_3d.cpp, строка 47](../source/scene/9341a28c89f43b.html#f2)

Устанавливает индексы проанализированных исходных геометрических данных. Индексы должны быть сопоставлены с присвоенными вершинами.
**Предупреждение:** Неподходящие данные могут привести к сбою процесса выпечки задействованных сторонних библиотек.

<a id="entry-c1dc5fef94ce50"></a>

### `set_projected_obstructions(projected_obstructions: Array) → void`

[navigation_mesh_source_geometry_data_3d.cpp, строка 276](../source/scene/9341a28c89f43b.html#f17)

Устанавливает проектируемые препятствия с помощью массива словарей со следующими парами ключ-значение:



```gdscript
"vertices" : PackedFloat32Array
"elevation" : float
"height" : float
"carve" : bool
```

<a id="entry-fac840cdc84404"></a>

### `set_vertices(vertices: PackedFloat32Array) → void`

[navigation_mesh_source_geometry_data_3d.cpp, строка 36](../source/scene/9341a28c89f43b.html#f0)

Устанавливает вершины проанализированных исходных геометрических данных. Вершины должны быть сопоставлены с присвоенными индексами.
**Предупреждение:** Неподходящие данные могут привести к сбою процесса выпечки задействованных сторонних библиотек.

## Реализация в исходниках

- [scene/resources/3d/navigation_mesh_source_geometry_data_3d.cpp](../source/scene/9341a28c89f43b.html)
- [scene/resources/3d/navigation_mesh_source_geometry_data_3d.h](../source/scene/c510a07d03d022.html)
