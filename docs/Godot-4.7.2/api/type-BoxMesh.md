# BoxMesh

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [PrimitiveMesh](type-PrimitiveMesh.md) → [Mesh](type-Mesh.md) → [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/BoxMesh.xml)

Создаёт выровненный по осям куб [PrimitiveMesh](type-PrimitiveMesh.md).

Создайте выровненный по осям ящик [PrimitiveMesh](type-PrimitiveMesh.md).
UV-макет ящика организован в макете 3×2, что позволяет текстурировать каждую грань по отдельности. Чтобы применить одну и ту же текстуру ко всем граням, измените свойство UV материала на `Vector3(3, 2, 1)`. Это эквивалентно добавлению `UV *= vec2(3.0, 2.0)` в вершинный шейдер.
**Примечание:** При использовании большого текстурированного [BoxMesh](type-BoxMesh.md) (например, в качестве пола) вы можете столкнуться с проблемами дрожания UV в зависимости от угла камеры. Чтобы решить эту проблему, увеличивайте `subdivide_depth`, `subdivide_height` и `subdivide_width` до тех пор, пока вы не перестанете замечать дрожание UV.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Свойства

<a id="entry-63160582f63405"></a>

### `size`

Тип `Vector3` · Запись `set_size` · Чтение `get_size` · По умолчанию `Vector3(1, 1, 1)`

Ширина, высота и глубина коробки.

<a id="entry-b1079638bd64d3"></a>

### `subdivide_depth`

Тип `int` · Запись `set_subdivide_depth` · Чтение `get_subdivide_depth` · По умолчанию `0`

Количество дополнительных краевых петель, вставленных вдоль оси Z.

<a id="entry-36722f0cf3d48f"></a>

### `subdivide_height`

Тип `int` · Запись `set_subdivide_height` · Чтение `get_subdivide_height` · По умолчанию `0`

Количество дополнительных краевых петель, вставленных вдоль оси Y.

<a id="entry-10704ff0068504"></a>

### `subdivide_width`

Тип `int` · Запись `set_subdivide_width` · Чтение `get_subdivide_width` · По умолчанию `0`

Количество дополнительных краевых петель, вставленных вдоль оси X.

## Дополнительные методы в дампе Windows

<a id="entry-eca9fb94fea0f3"></a>

### `set_size(size: Vector3) → void`

[primitive_meshes.cpp, строка 990](../source/scene/aec27ee2e9fa85.html#f50)

Записывает значение свойства `size`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-2ec199b3361a6a"></a>

### `get_size() → Vector3`

[primitive_meshes.cpp, строка 1000](../source/scene/aec27ee2e9fa85.html#f51)

Возвращает значение свойства `size`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-e64b97e563bd57"></a>

### `set_subdivide_width(subdivide: int) → void`

[primitive_meshes.cpp, строка 1004](../source/scene/aec27ee2e9fa85.html#f52)

Записывает значение свойства `subdivide_width`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-22f3c97a5a7dd2"></a>

### `get_subdivide_width() → int`

[primitive_meshes.cpp, строка 1013](../source/scene/aec27ee2e9fa85.html#f53)

Возвращает значение свойства `subdivide_width`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-9b70946c4bf8a6"></a>

### `set_subdivide_height(divisions: int) → void`

[primitive_meshes.cpp, строка 1017](../source/scene/aec27ee2e9fa85.html#f54)

Записывает значение свойства `subdivide_height`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-fa5ed1975f332e"></a>

### `get_subdivide_height() → int`

[primitive_meshes.cpp, строка 1026](../source/scene/aec27ee2e9fa85.html#f55)

Возвращает значение свойства `subdivide_height`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-1897ffbcdae762"></a>

### `set_subdivide_depth(divisions: int) → void`

[primitive_meshes.cpp, строка 1030](../source/scene/aec27ee2e9fa85.html#f56)

Записывает значение свойства `subdivide_depth`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-b5a0cfaea00c00"></a>

### `get_subdivide_depth() → int`

[primitive_meshes.cpp, строка 1039](../source/scene/aec27ee2e9fa85.html#f57)

Возвращает значение свойства `subdivide_depth`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/resources/3d/primitive_meshes.cpp](../source/scene/aec27ee2e9fa85.html)
