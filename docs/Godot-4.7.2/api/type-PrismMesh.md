# PrismMesh

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [PrimitiveMesh](type-PrimitiveMesh.md) → [Mesh](type-Mesh.md) → [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/PrismMesh.xml)

Класс, представляющий призматическую форму [PrimitiveMesh](type-PrimitiveMesh.md).

Класс, представляющий призматическую форму [PrimitiveMesh](type-PrimitiveMesh.md).

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Свойства

<a id="entry-42caba9909793d"></a>

### `left_to_right`

Тип `float` · Запись `set_left_to_right` · Чтение `get_left_to_right` · По умолчанию `0.5`

Смещение верхнего края вдоль оси X. 0,0 располагает край прямо над нижним левым краем.

<a id="entry-63160582f63405"></a>

### `size`

Тип `Vector3` · Запись `set_size` · Чтение `get_size` · По умолчанию `Vector3(1, 1, 1)`

Размер призмы.

<a id="entry-b1079638bd64d3"></a>

### `subdivide_depth`

Тип `int` · Запись `set_subdivide_depth` · Чтение `get_subdivide_depth` · По умолчанию `0`

Количество добавленных краевых петель по оси Z.

<a id="entry-36722f0cf3d48f"></a>

### `subdivide_height`

Тип `int` · Запись `set_subdivide_height` · Чтение `get_subdivide_height` · По умолчанию `0`

Количество добавленных краевых петель по оси Y.

<a id="entry-10704ff0068504"></a>

### `subdivide_width`

Тип `int` · Запись `set_subdivide_width` · Чтение `get_subdivide_width` · По умолчанию `0`

Количество добавленных краевых петель по оси X.

## Дополнительные методы в дампе Windows

<a id="entry-53245a1e38cba9"></a>

### `set_left_to_right(left_to_right: float) → void`

[primitive_meshes.cpp, строка 1901](../source/scene/aec27ee2e9fa85.html#f95)

Записывает значение свойства `left_to_right`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-a283824cb7a2e8"></a>

### `get_left_to_right() → float`

[primitive_meshes.cpp, строка 1909](../source/scene/aec27ee2e9fa85.html#f96)

Возвращает значение свойства `left_to_right`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-eca9fb94fea0f3"></a>

### `set_size(size: Vector3) → void`

[primitive_meshes.cpp, строка 1913](../source/scene/aec27ee2e9fa85.html#f97)

Записывает значение свойства `size`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-2ec199b3361a6a"></a>

### `get_size() → Vector3`

[primitive_meshes.cpp, строка 1922](../source/scene/aec27ee2e9fa85.html#f98)

Возвращает значение свойства `size`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-e262ff0574d461"></a>

### `set_subdivide_width(segments: int) → void`

[primitive_meshes.cpp, строка 1926](../source/scene/aec27ee2e9fa85.html#f99)

Записывает значение свойства `subdivide_width`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-22f3c97a5a7dd2"></a>

### `get_subdivide_width() → int`

[primitive_meshes.cpp, строка 1934](../source/scene/aec27ee2e9fa85.html#f100)

Возвращает значение свойства `subdivide_width`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-605e089d7efd2d"></a>

### `set_subdivide_height(segments: int) → void`

[primitive_meshes.cpp, строка 1938](../source/scene/aec27ee2e9fa85.html#f101)

Записывает значение свойства `subdivide_height`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-fa5ed1975f332e"></a>

### `get_subdivide_height() → int`

[primitive_meshes.cpp, строка 1946](../source/scene/aec27ee2e9fa85.html#f102)

Возвращает значение свойства `subdivide_height`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-45ec580c2eec34"></a>

### `set_subdivide_depth(segments: int) → void`

[primitive_meshes.cpp, строка 1950](../source/scene/aec27ee2e9fa85.html#f103)

Записывает значение свойства `subdivide_depth`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-b5a0cfaea00c00"></a>

### `get_subdivide_depth() → int`

[primitive_meshes.cpp, строка 1958](../source/scene/aec27ee2e9fa85.html#f104)

Возвращает значение свойства `subdivide_depth`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/resources/3d/primitive_meshes.cpp](../source/scene/aec27ee2e9fa85.html)
