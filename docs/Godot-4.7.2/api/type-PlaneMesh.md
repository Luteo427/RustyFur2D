# PlaneMesh

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [PrimitiveMesh](type-PrimitiveMesh.md) → [Mesh](type-Mesh.md) → [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/PlaneMesh.xml)

Класс, представляющий плоскую [PrimitiveMesh](type-PrimitiveMesh.md).

Класс, представляющий плоскую [PrimitiveMesh](type-PrimitiveMesh.md). Эта плоская сетка не имеет толщины. По умолчанию эта сетка выровнена по осям X и Z; это вращение по умолчанию не подходит для использования с материалами для рекламных щитов. Для материалов для рекламных щитов измените `orientation` на `FACE_Z`.
**Примечание:** При использовании большой текстурированной [PlaneMesh](type-PlaneMesh.md) (например, в качестве пола) вы можете столкнуться с проблемами дрожания UV в зависимости от угла камеры. Чтобы решить эту проблему, увеличивайте `subdivide_depth` и `subdivide_width` до тех пор, пока вы не перестанете замечать дрожание UV.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Свойства

<a id="entry-eccc799947614a"></a>

### `center_offset`

Тип `Vector3` · Запись `set_center_offset` · Чтение `get_center_offset` · По умолчанию `Vector3(0, 0, 0)`

Смещение сгенерированной плоскости. Полезно для частиц.

<a id="entry-210348836050cb"></a>

### `orientation`

Тип `int` · Запись `set_orientation` · Чтение `get_orientation` · Перечисление `PlaneMesh.Orientation` · По умолчанию `1`

Направление, в котором смотрит [PlaneMesh](type-PlaneMesh.md).

<a id="entry-63160582f63405"></a>

### `size`

Тип `Vector2` · Запись `set_size` · Чтение `get_size` · По умолчанию `Vector2(2, 2)`

Размер создаваемой плоскости.

<a id="entry-b1079638bd64d3"></a>

### `subdivide_depth`

Тип `int` · Запись `set_subdivide_depth` · Чтение `get_subdivide_depth` · По умолчанию `0`

Количество делений по оси Z.

<a id="entry-10704ff0068504"></a>

### `subdivide_width`

Тип `int` · Запись `set_subdivide_width` · Чтение `get_subdivide_width` · По умолчанию `0`

Количество делений по оси X.

## Константы и перечисления

<a id="entry-8b7f6005109e81"></a>

### `FACE_X`

Значение `0` · Перечисление `Orientation`

[PlaneMesh](type-PlaneMesh.md) будет направлен в сторону положительной оси X.

<a id="entry-ca51d5cf097305"></a>

### `FACE_Y`

Значение `1` · Перечисление `Orientation`

[PlaneMesh](type-PlaneMesh.md) будет направлен в положительную сторону оси Y. Это соответствует поведению [PlaneMesh](type-PlaneMesh.md) в Godot 3.x.

<a id="entry-33d7cf9061fe10"></a>

### `FACE_Z`

Значение `2` · Перечисление `Orientation`

[PlaneMesh](type-PlaneMesh.md) будет направлен в сторону положительной оси Z. Это соответствует поведению QuadMesh в Godot 3.x.

## Дополнительные методы в дампе Windows

<a id="entry-cd9b5d090621dc"></a>

### `set_size(size: Vector2) → void`

[primitive_meshes.cpp, строка 1531](../source/scene/aec27ee2e9fa85.html#f81)

Записывает значение свойства `size`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-a6aa39f0f65aba"></a>

### `get_size() → Vector2`

[primitive_meshes.cpp, строка 1540](../source/scene/aec27ee2e9fa85.html#f82)

Возвращает значение свойства `size`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-e64b97e563bd57"></a>

### `set_subdivide_width(subdivide: int) → void`

[primitive_meshes.cpp, строка 1544](../source/scene/aec27ee2e9fa85.html#f83)

Записывает значение свойства `subdivide_width`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-22f3c97a5a7dd2"></a>

### `get_subdivide_width() → int`

[primitive_meshes.cpp, строка 1552](../source/scene/aec27ee2e9fa85.html#f84)

Возвращает значение свойства `subdivide_width`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-ce39e4d5def9a6"></a>

### `set_subdivide_depth(subdivide: int) → void`

[primitive_meshes.cpp, строка 1556](../source/scene/aec27ee2e9fa85.html#f85)

Записывает значение свойства `subdivide_depth`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-b5a0cfaea00c00"></a>

### `get_subdivide_depth() → int`

[primitive_meshes.cpp, строка 1564](../source/scene/aec27ee2e9fa85.html#f86)

Возвращает значение свойства `subdivide_depth`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-3b8533162bb319"></a>

### `set_center_offset(offset: Vector3) → void`

[primitive_meshes.cpp, строка 1568](../source/scene/aec27ee2e9fa85.html#f87)

Записывает значение свойства `center_offset`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-8bdda1d3ee4feb"></a>

### `get_center_offset() → Vector3`

[primitive_meshes.cpp, строка 1576](../source/scene/aec27ee2e9fa85.html#f88)

Возвращает значение свойства `center_offset`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-79f0a273f0e3c8"></a>

### `set_orientation(orientation: enum::PlaneMesh.Orientation) → void`

[primitive_meshes.cpp, строка 1580](../source/scene/aec27ee2e9fa85.html#f89)

Записывает значение свойства `orientation`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-187df38de5cfad"></a>

### `get_orientation() → enum::PlaneMesh.Orientation`

[primitive_meshes.cpp, строка 1588](../source/scene/aec27ee2e9fa85.html#f90)

Возвращает значение свойства `orientation`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/resources/3d/primitive_meshes.cpp](../source/scene/aec27ee2e9fa85.html)
