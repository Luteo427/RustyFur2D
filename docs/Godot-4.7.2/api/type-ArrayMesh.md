# ArrayMesh

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Mesh](type-Mesh.md) → [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/ArrayMesh.xml)

Тип [Mesh](type-Mesh.md), предоставляющий утилиту для построения поверхности из массивов.

[ArrayMesh](type-ArrayMesh.md) используется для построения [Mesh](type-Mesh.md) путем указания атрибутов как массивов.
Самый простой пример — создание одного треугольника:



```gdscript
var vertices = PackedVector3Array()
vertices.push_back(Vector3(0, 1, 0))
vertices.push_back(Vector3(1, 0, 0))
vertices.push_back(Vector3(0, 0, 1))

#Инициализируйте ArrayMesh.
var arr_mesh = ArrayMesh.new()
var arrays = []
arrays.resize(Mesh.ARRAY_MAX)
arrays[Mesh.ARRAY_VERTEX] = vertices

# Создать сетку.
arr_mesh.add_surface_from_arrays(Mesh.PRIMITIVE_TRIANGLES, arrays)
var m = MeshInstance3D.new()
m.mesh = arr_mesh
```




```csharp
Vector3[] vertices =
[
	new Vector3(0, 1, 0),
	new Vector3(1, 0, 0),
	new Vector3(0, 0, 1),
];

// Инициализируйте ArrayMesh.
var arrMesh = new ArrayMesh();
Godot.Collections.Array arrays = [];
arrays.Resize((int)Mesh.ArrayType.Max);
arrays[(int)Mesh.ArrayType.Vertex] = vertices;

// Создать сетку.
arrMesh.AddSurfaceFromArrays(Mesh.PrimitiveType.Triangles, arrays);
var m = new MeshInstance3D();
m.Mesh = arrMesh;
```



[MeshInstance3D](type-MeshInstance3D.md) готов к добавлению в [SceneTree](type-SceneTree.md) для отображения.
См. также [ImmediateMesh](type-ImmediateMesh.md), [MeshDataTool](type-MeshDataTool.md) и [SurfaceTool](type-SurfaceTool.md) для создания процедурной геометрии.
**Примечание:** Годо использует [порядок намотки](https://learnopengl.com/Advanced-OpenGL/Face-culling) по часовой стрелке для передних граней примитивных режимов треугольника.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Руководства

- [Procedural geometry using the ArrayMesh](../manual/tutorials/3d/procedural_geometry/arraymesh.html)

## Методы

<a id="entry-449b406ae0dc45"></a>

### `add_blend_shape(name: StringName) → void`

[mesh.cpp, строка 1861](../source/scene/e84616c8a1b4f2.html#f78)

Добавляет имя для формы смешивания, которая будет добавлена с помощью `add_surface_from_arrays`. Необходимо вызвать перед добавлением поверхности.

<a id="entry-76c49326e91bac"></a>

### `add_surface_from_arrays(primitive: int, arrays: Array, blend_shapes: Array[] = [], lods: Dictionary = {}, flags: int = 0) → void`

[mesh.cpp, строка 1820](../source/scene/e84616c8a1b4f2.html#f73)

Аргумент `primitive` · Перечисление `Mesh.PrimitiveType`

Аргумент `flags` · Перечисление `Mesh.ArrayFormat` · Битовая маска `true`

Создает новую поверхность. `Mesh.get_surface_count` станет `surf_idx` для этой новой поверхности.
Поверхности создаются для визуализации с использованием `primitive`, который может быть любым из значений, определенных в `Mesh.PrimitiveType`.
Аргумент `arrays` — это массив массивов. Каждый из элементов `Mesh.ARRAY_MAX` содержит массив с некоторыми данными сетки для этой поверхности, как описано соответствующим членом `Mesh.ArrayType` или `null`, если он не используется поверхностью. Например, `arrays[0]` — это массив вершин. Этот первый подмассив вершин всегда обязателен; остальные необязательны. Добавление индексного массива переводит эту поверхность в «индексный режим», где вершины и другие массивы становятся источниками данных, а индексный массив определяет порядок вершин. Все подмассивы должны иметь ту же длину, что и массив вершин (или быть кратными длине массива вершин, когда несколько элементов подмассива соответствуют одной вершине) или быть пустыми, за исключением `Mesh.ARRAY_INDEX`, если он используется.
Аргумент `blend_shapes` — это массив данных вершин для каждой формы смешивания. Каждый элемент — это массив той же структуры, что и `arrays`, но `Mesh.ARRAY_VERTEX`, `Mesh.ARRAY_NORMAL` и `Mesh.ARRAY_TANGENT` устанавливаются тогда и только тогда, когда они установлены в `arrays`, а все остальные записи — `null`.
Аргумент `lods` — это словарь с ключами [float](type-float.md) и значениями [PackedInt32Array](type-PackedInt32Array.md). Каждая запись в словаре представляет уровень детализации поверхности, где значение — это массив `Mesh.ARRAY_INDEX`, используемый для уровня детализации, а ключ примерно пропорционален расстоянию, на котором используются характеристики детализации. То есть, увеличение ключа детализации также увеличивает расстояние, на котором объекты должны находиться от камеры, прежде чем будет использован детализация.
Аргумент `flags` представляет собой побитовое ИЛИ, при необходимости: одного значения `Mesh.ArrayCustomFormat`, сдвинутого влево на `ARRAY_FORMAT_CUSTOMn_SHIFT` для каждого используемого пользовательского канала, `Mesh.ARRAY_FLAG_USE_DYNAMIC_UPDATE`, `Mesh.ARRAY_FLAG_USE_8_BONE_WEIGHTS` или `Mesh.ARRAY_FLAG_USES_EMPTY_VERTEX_ARRAY`.
**Примечание:** При использовании индексов рекомендуется использовать только точки, линии или треугольники.

<a id="entry-ff01a92ec12d95"></a>

### `clear_blend_shapes() → void`

[mesh.cpp, строка 1906](../source/scene/e84616c8a1b4f2.html#f82)

Удаляет все смешанные фигуры из этого [ArrayMesh](type-ArrayMesh.md).

<a id="entry-7703b949fed892"></a>

### `clear_surfaces() → void`

[mesh.cpp, строка 2018](../source/scene/e84616c8a1b4f2.html#f100)

Удаляет все поверхности из этого [ArrayMesh](type-ArrayMesh.md).

<a id="entry-13ede6acbf93f8"></a>

### `get_blend_shape_count() → int`

[mesh.cpp, строка 1881](../source/scene/e84616c8a1b4f2.html#f79)

Модификаторы `const`

Возвращает количество смешанных фигур, хранящихся в [ArrayMesh](type-ArrayMesh.md).

<a id="entry-3cf034301989ef"></a>

### `get_blend_shape_name(index: int) → StringName`

[mesh.cpp, строка 1885](../source/scene/e84616c8a1b4f2.html#f80)

Модификаторы `const`

Возвращает имя формы смешивания по данному индексу.

<a id="entry-bb1fb1a386a025"></a>

### `lightmap_unwrap(transform: Transform3D, texel_size: float) → int`

[mesh.cpp, строка 2080](../source/scene/e84616c8a1b4f2.html#f105)

Перечисление результата `Error`

Выполняет UV-развертку на [ArrayMesh](type-ArrayMesh.md), чтобы подготовить сетку для светового отображения.

<a id="entry-1ee1c1d358cfc2"></a>

### `regen_normal_maps() → void`

[mesh.cpp, строка 2049](../source/scene/e84616c8a1b4f2.html#f104)

Регенерирует касательные для каждой из поверхностей [ArrayMesh](type-ArrayMesh.md).

<a id="entry-92f30813cd3d49"></a>

### `set_blend_shape_name(index: int, name: StringName) → void`

[mesh.cpp, строка 1890](../source/scene/e84616c8a1b4f2.html#f81)

Задает имя формы смешивания по данному индексу.

<a id="entry-24d8bf55b33cc3"></a>

### `surface_find_by_name(name: String) → int`

[mesh.cpp, строка 1958](../source/scene/e84616c8a1b4f2.html#f90)

Модификаторы `const`

Возвращает индекс первой поверхности с этим именем, хранящейся в этом [ArrayMesh](type-ArrayMesh.md). Если ничего не найдено, возвращается -1.

<a id="entry-8b134bf1456440"></a>

### `surface_get_array_index_len(surf_idx: int) → int`

[mesh.cpp, строка 1932](../source/scene/e84616c8a1b4f2.html#f86)

Модификаторы `const`

Возвращает длину в индексах массива индексов в запрошенной поверхности (см. `add_surface_from_arrays`).

<a id="entry-0fae919660c108"></a>

### `surface_get_array_len(surf_idx: int) → int`

[mesh.cpp, строка 1927](../source/scene/e84616c8a1b4f2.html#f85)

Модификаторы `const`

Возвращает длину в вершинах массива вершин в запрошенной поверхности (см. `add_surface_from_arrays`).

<a id="entry-5f100d420cdfd7"></a>

### `surface_get_format(surf_idx: int) → int`

[mesh.cpp, строка 1937](../source/scene/e84616c8a1b4f2.html#f87)

Модификаторы `const`

Перечисление результата `Mesh.ArrayFormat`

Возвращает маску формата запрошенной поверхности (см. `add_surface_from_arrays`).

<a id="entry-750b6b3f801236"></a>

### `surface_get_name(surf_idx: int) → String`

[mesh.cpp, строка 1974](../source/scene/e84616c8a1b4f2.html#f92)

Модификаторы `const`

Получает имя, назначенное этой поверхности.

<a id="entry-45727ab289aa34"></a>

### `surface_get_primitive_type(surf_idx: int) → int`

[mesh.cpp, строка 1942](../source/scene/e84616c8a1b4f2.html#f88)

Модификаторы `const`

Перечисление результата `Mesh.PrimitiveType`

Возвращает примитивный тип запрошенной поверхности (см. `add_surface_from_arrays`).

<a id="entry-f23405ab05e6e2"></a>

### `surface_remove(surf_idx: int) → void`

[mesh.cpp, строка 2027](../source/scene/e84616c8a1b4f2.html#f101)

Удаляет поверхность с указанным индексом из сетки, сдвигая поверхности с более высоким индексом на одну единицу вниз.

<a id="entry-2334ecb99e8f41"></a>

### `surface_set_name(surf_idx: int, name: String) → void`

[mesh.cpp, строка 1967](../source/scene/e84616c8a1b4f2.html#f91)

Задает имя для данной поверхности.

<a id="entry-d5aae9325066e3"></a>

### `surface_update_attribute_region(surf_idx: int, offset: int, data: PackedByteArray) → void`

[mesh.cpp, строка 1985](../source/scene/e84616c8a1b4f2.html#f94)

Обновляет буфер атрибутов поверхности этой сетки с заданными `data`. Ожидаемый объем данных для каждого атрибута составляет 12 или 8 байт (4 байта на число с плавающей запятой, 2 числа с плавающей запятой на [Vector2](type-Vector2.md) и 3 числа с плавающей запятой на [Vector3](type-Vector3.md)) в зависимости от того, использует ли сетка вершины [Vector3](type-Vector3.md) или [Vector2](type-Vector2.md). Это значение можно определить с помощью `RenderingServer.mesh_surface_get_format_attribute_stride`.
Начальную точку обновления можно изменить с помощью `offset`. Значение `offset` в большинстве случаев должно быть кратным 12 байтам для выравнивания по каждому атрибуту.
[PackedVector3Array](type-PackedVector3Array.md) с координатами атрибутов можно преобразовать в [PackedByteArray](type-PackedByteArray.md) с помощью `PackedVector3Array.to_byte_array` для использования в `data`.

<a id="entry-870d3780b58857"></a>

### `surface_update_skin_region(surf_idx: int, offset: int, data: PackedByteArray) → void`

[mesh.cpp, строка 1991](../source/scene/e84616c8a1b4f2.html#f95)

Обновляет буфер скининга поверхности этой сетки с заданными `data`. Ожидаемый объем данных для каждого скининга составляет 12 или 8 байт (4 байта на число с плавающей запятой, 2 числа с плавающей запятой на [Vector2](type-Vector2.md) и 3 числа с плавающей запятой на [Vector3](type-Vector3.md)) в зависимости от того, использует ли сетка вершины [Vector3](type-Vector3.md) или [Vector2](type-Vector2.md). Это значение можно определить с помощью `RenderingServer.mesh_surface_get_format_skin_stride`.
Начальную точку обновления можно изменить с помощью `offset`. Значение `offset` в большинстве случаев должно быть кратным 12 байтам для выравнивания по каждому скину.
[PackedVector3Array](type-PackedVector3Array.md) с координатами скининга можно преобразовать в [PackedByteArray](type-PackedByteArray.md) с помощью `PackedVector3Array.to_byte_array` для использования в `data`.

<a id="entry-831e0285b0adaf"></a>

### `surface_update_vertex_region(surf_idx: int, offset: int, data: PackedByteArray) → void`

[mesh.cpp, строка 1979](../source/scene/e84616c8a1b4f2.html#f93)

Обновляет буфер вершин поверхности этой сетки с заданными `data`. Ожидаемый объем данных на вершину составляет 12 или 8 байт (4 байта на число с плавающей запятой, 2 числа с плавающей запятой на [Vector2](type-Vector2.md) и 3 числа с плавающей запятой на [Vector3](type-Vector3.md)) в зависимости от того, использует ли сетка вершины [Vector3](type-Vector3.md) или [Vector2](type-Vector2.md). Это значение можно определить с помощью `RenderingServer.mesh_surface_get_format_vertex_stride`.
Начальную точку обновления можно изменить с помощью `offset`. В большинстве случаев значение `offset` должно быть кратным 12 байтам для выравнивания по каждой вершине.
[PackedVector3Array](type-PackedVector3Array.md) с координатами вершин можно преобразовать в [PackedByteArray](type-PackedByteArray.md) с помощью `PackedVector3Array.to_byte_array` для использования в `data`.

## Свойства

<a id="entry-680b45c0fc4e02"></a>

### `blend_shape_mode`

Тип `int` · Запись `set_blend_shape_mode` · Чтение `get_blend_shape_mode` · Перечисление `Mesh.BlendShapeMode` · По умолчанию `1`

Режим смешивания форм.

<a id="entry-56ac30eb97fecc"></a>

### `custom_aabb`

Тип `AABB` · Запись `set_custom_aabb` · Чтение `get_custom_aabb` · По умолчанию `AABB(0, 0, 0, 0, 0, 0)`

Переопределяет [AABB](type-AABB.md) на определенный пользователем для использования с отсечением по усеченной пирамиде. Особенно полезно для избежания неожиданного отсечения при использовании шейдера для смещения вершин.

<a id="entry-3ccabcbc664c37"></a>

### `shadow_mesh`

Тип `ArrayMesh` · Запись `set_shadow_mesh` · Чтение `get_shadow_mesh`

Необязательная сетка, которая может использоваться для рендеринга теней и предварительного прохода глубины. Может использоваться для повышения производительности путем предоставления сетки с объединенными вершинами и только данными о положении вершин (без нормалей, UV, цветов и т. д.).
**Примечание:** Эта сетка должна иметь точно такие же положения вершин, как и исходная сетка (включая LOD исходной сетки, если они есть). Если положения вершин отличаются, то сетка не будет отрисовываться правильно.

## Дополнительные методы в дампе Windows

<a id="entry-7d6f1af8c2ed49"></a>

### `set_blend_shape_mode(mode: enum::Mesh.BlendShapeMode) → void`

[mesh.cpp, строка 1916](../source/scene/e84616c8a1b4f2.html#f83)

Записывает значение свойства `blend_shape_mode`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-45e93ce93f6bfd"></a>

### `get_blend_shape_mode() → enum::Mesh.BlendShapeMode`

[mesh.cpp, строка 1923](../source/scene/e84616c8a1b4f2.html#f84)

Возвращает значение свойства `blend_shape_mode`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-ef423189f62256"></a>

### `set_custom_aabb(aabb: AABB) → void`

[mesh.cpp, строка 2038](../source/scene/e84616c8a1b4f2.html#f102)

Записывает значение свойства `custom_aabb`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-2e88bed7026882"></a>

### `get_custom_aabb() → AABB`

[mesh.cpp, строка 2045](../source/scene/e84616c8a1b4f2.html#f103)

Возвращает значение свойства `custom_aabb`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-64dd085dd398c5"></a>

### `set_shadow_mesh(mesh: ArrayMesh) → void`

[mesh.cpp, строка 2281](../source/scene/e84616c8a1b4f2.html#f107)

Записывает значение свойства `shadow_mesh`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-5daf011b436ca7"></a>

### `get_shadow_mesh() → ArrayMesh`

[mesh.cpp, строка 2291](../source/scene/e84616c8a1b4f2.html#f108)

Возвращает значение свойства `shadow_mesh`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/resources/mesh.cpp](../source/scene/e84616c8a1b4f2.html)
- [scene/resources/mesh.h](../source/scene/5212694b9d392b.html)
