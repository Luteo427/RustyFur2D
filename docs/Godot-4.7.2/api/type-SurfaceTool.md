# SurfaceTool

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/SurfaceTool.xml)

Вспомогательный инструмент для создания геометрии.

[SurfaceTool](type-SurfaceTool.md) используется для построения [Mesh](type-Mesh.md) путем указания атрибутов вершин по отдельности. Его можно использовать для построения [Mesh](type-Mesh.md) из скрипта. Все свойства, кроме индексов, необходимо добавить до вызова `add_vertex`. Например, чтобы добавить цвета вершин и UV:



```gdscript
var st = SurfaceTool.new()
st.begin(Mesh.PRIMITIVE_TRIANGLES)
st.set_color(Color(1, 0, 0))
st.set_uv(Vector2(0, 0))
st.add_vertex(Vector3(0, 0, 0))
```




```csharp
var st = new SurfaceTool();
st.Begin(Mesh.PrimitiveType.Triangles);
st.SetColor(new Color(1, 0, 0));
st.SetUV(new Vector2(0, 0));
st.AddVertex(new Vector3(0, 0, 0));
```



Вышеуказанный [SurfaceTool](type-SurfaceTool.md) теперь содержит одну вершину треугольника, которая имеет координату UV и указанный [Color](type-Color.md). Если бы была добавлена другая вершина без вызова `set_uv` или `set_color`, то использовались бы последние значения.
Атрибуты вершины должны быть переданы **перед** вызовом `add_vertex`. Невыполнение этого требования приведет к ошибке при фиксации информации о вершине в сетке.
Кроме того, атрибуты, используемые до добавления первой вершины, определяют формат сетки. Например, если вы добавляете UV только к первой вершине, вы не можете добавить цвет ни к одной из последующих вершин.
См. также [ArrayMesh](type-ArrayMesh.md), [ImmediateMesh](type-ImmediateMesh.md) и [MeshDataTool](type-MeshDataTool.md) для процедурной генерации геометрии.
**Примечание:** Годо использует [порядок намотки](https://learnopengl.com/Advanced-OpenGL/Face-culling) по часовой стрелке для передних граней примитивных режимов треугольника.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Руководства

- [Using the SurfaceTool](../manual/tutorials/3d/procedural_geometry/surfacetool.html)
- [3D Voxel Demo](https://godotengine.org/asset-library/asset/2755)

## Методы

<a id="entry-f63ab61a2bd5dc"></a>

### `add_index(index: int) → void`

[surface_tool.cpp, строка 411](../source/scene/79845deb532a55.html#f23)

Добавляет вершину в индексный массив, если вы используете индексированные вершины. Не нужно вызывать перед добавлением вершин.

<a id="entry-a6f1abe69fc1b1"></a>

### `add_triangle_fan(vertices: PackedVector3Array, uvs: PackedVector2Array = PackedVector2Array(), colors: PackedColorArray = PackedColorArray(), uv2s: PackedVector2Array = PackedVector2Array(), normals: PackedVector3Array = PackedVector3Array(), tangents: Plane[] = []) → void`

[surface_tool.cpp, строка 382](../source/scene/79845deb532a55.html#f21)

Вставляет треугольный веер, созданный из массива данных, в создаваемую [Mesh](type-Mesh.md).
Требует, чтобы тип примитива был установлен на `Mesh.PRIMITIVE_TRIANGLES`.

<a id="entry-9e11f3eee6136e"></a>

### `add_vertex(vertex: Vector3) → void`

[surface_tool.cpp, строка 227](../source/scene/79845deb532a55.html#f10)

Указывает положение текущей вершины. Следует вызывать после указания других свойств вершины (например, цвета, UV).

<a id="entry-c3d1ffd469ca54"></a>

### `append_from(existing: Mesh, surface: int, transform: Transform3D) → void`

[surface_tool.cpp, строка 1021](../source/scene/79845deb532a55.html#f35)

Добавить вершины из заданной поверхности [Mesh](type-Mesh.md) в текущий массив вершин с указанным [Transform3D](type-Transform3D.md).

<a id="entry-f90a31b1fd1c39"></a>

### `begin(primitive: int) → void`

[surface_tool.cpp, строка 219](../source/scene/79845deb532a55.html#f9)

Аргумент `primitive` · Перечисление `Mesh.PrimitiveType`

Вызывается перед добавлением вершин. Принимает примитивный тип в качестве аргумента (например, `Mesh.PRIMITIVE_TRIANGLES`).

<a id="entry-4a6242806daaea"></a>

### `clear() → void`

[surface_tool.cpp, строка 1249](../source/scene/79845deb532a55.html#f46)

Очистите всю информацию, переданную на данный момент в surface tool.

<a id="entry-cd0611af638cf0"></a>

### `commit(existing: ArrayMesh = null, flags: int = 0) → ArrayMesh`

[surface_tool.cpp, строка 713](../source/scene/79845deb532a55.html#f25)

Возвращает сконструированный [ArrayMesh](type-ArrayMesh.md) из текущей переданной информации. Если существующая [ArrayMesh](type-ArrayMesh.md) передана в качестве аргумента, добавит дополнительную поверхность к существующей [ArrayMesh](type-ArrayMesh.md).
Аргумент `flags` может быть побитовым ИЛИ `Mesh.ARRAY_FLAG_USE_DYNAMIC_UPDATE`, `Mesh.ARRAY_FLAG_USE_8_BONE_WEIGHTS` или `Mesh.ARRAY_FLAG_USES_EMPTY_VERTEX_ARRAY`.

<a id="entry-7d18f15a1a4335"></a>

### `commit_to_arrays() → Array`

[surface_tool.cpp, строка 419](../source/scene/79845deb532a55.html#f24)

Фиксирует данные в том же формате, который используется `ArrayMesh.add_surface_from_arrays`, `ImporterMesh.add_surface` и `create_from_arrays`. Таким образом, вы можете дополнительно обрабатывать данные сетки с помощью API [ArrayMesh](type-ArrayMesh.md) или [ImporterMesh](type-ImporterMesh.md).

<a id="entry-8efe5e109e128d"></a>

### `create_from(existing: Mesh, surface: int) → void`

[surface_tool.cpp, строка 966](../source/scene/79845deb532a55.html#f33)

Создает массив вершин из существующего [Mesh](type-Mesh.md)'а.

<a id="entry-acc48de336bb27"></a>

### `create_from_arrays(arrays: Array, primitive_type: int = 3) → void`

[surface_tool.cpp, строка 950](../source/scene/79845deb532a55.html#f31)

Аргумент `primitive_type` · Перечисление `Mesh.PrimitiveType`

Создает этот SurfaceTool из существующих массивов вершин, таких как возвращаемые `commit_to_arrays`, `Mesh.surface_get_arrays`, `Mesh.surface_get_blend_shape_arrays`, `ImporterMesh.get_surface_arrays` и `ImporterMesh.get_surface_blend_shape_arrays`. `primitive_type` управляет типом данных сетки, по умолчанию равным `Mesh.PRIMITIVE_TRIANGLES`.

<a id="entry-6ecae9b8b52e85"></a>

### `create_from_blend_shape(existing: Mesh, surface: int, blend_shape: String) → void`

[surface_tool.cpp, строка 981](../source/scene/79845deb532a55.html#f34)

Создает массив вершин из указанной формы смешивания (blend shape) существующей в [Mesh](type-Mesh.md). Это может быть использовано для извлечения определенной позы из формы смешивания.

<a id="entry-055880135611c8"></a>

### `deindex() → void`

[surface_tool.cpp, строка 775](../source/scene/79845deb532a55.html#f27)

Удаляет массив индексов путем расширения массива вершин.

<a id="entry-3e29890d06f1d9"></a>

### `generate_lod(nd_threshold: float, target_index_count: int = 3) → PackedInt32Array`

[surface_tool.cpp, строка 1312](../source/scene/79845deb532a55.html#f54)

Генерирует LOD для заданного `nd_threshold` в линейных единицах (квадратный корень квадратичной метрики ошибки), используя не более `target_index_count` индексов.

**deprecated** Этот метод не используется внутренне, так как он не сохраняет нормали или UV. Рассмотрите возможность использования `ImporterMesh.generate_lods` вместо этого.

<a id="entry-2af49a5a732ec7"></a>

### `generate_normals(flip: bool = false) → void`

[surface_tool.cpp, строка 1187](../source/scene/79845deb532a55.html#f43)

Генерирует нормали из вершин, поэтому вам не придется делать это вручную. Если `flip` равен `true`, результирующие нормали будут инвертированы. `generate_normals` следует вызывать *после* генерации геометрии и *до* фиксации сетки с помощью `commit` или `commit_to_arrays`. Для корректного отображения поверхностей с отображением нормалей вам также придется генерировать касательные с помощью `generate_tangents`.
**Примечание:** `generate_normals` работает только в том случае, если тип примитива установлен на `Mesh.PRIMITIVE_TRIANGLES`.
**Примечание:** `generate_normals` учитывает группы сглаживания. Для генерации гладких нормалей установите для гладкой группы значение большее или равное `0` с помощью `set_smooth_group` или оставьте для гладкой группы значение по умолчанию `0`. Для генерации плоских нормалей установите для гладкой группы значение `-1` с помощью `set_smooth_group` перед добавлением вершин.

<a id="entry-fc7bc5b5fff528"></a>

### `generate_tangents() → void`

[surface_tool.cpp, строка 1156](../source/scene/79845deb532a55.html#f42)

Генерирует касательный вектор для каждой вершины. Требует, чтобы каждая вершина уже имела UV и нормали (см. `generate_normals`).

<a id="entry-7b2f16832a5684"></a>

### `get_aabb() → AABB`

[surface_tool.cpp, строка 1298](../source/scene/79845deb532a55.html#f53)

Модификаторы `const`

Возвращает выровненный по осям ограничивающий прямоугольник позиций вершин.

<a id="entry-7fc0c094ad76b5"></a>

### `get_custom_format(channel_index: int) → int`

[surface_tool.cpp, строка 1283](../source/scene/79845deb532a55.html#f51)

Модификаторы `const`

Перечисление результата `SurfaceTool.CustomFormat`

Возвращает формат для пользовательского `channel_index` (в настоящее время до 4). Возвращает `CUSTOM_MAX`, если этот пользовательский канал не используется.

<a id="entry-a615cdc12c30b5"></a>

### `get_primitive_type() → int`

[surface_tool.cpp, строка 1280](../source/scene/79845deb532a55.html#f50)

Модификаторы `const`

Перечисление результата `Mesh.PrimitiveType`

Возвращает тип геометрии сетки, например `Mesh.PRIMITIVE_TRIANGLES`.

<a id="entry-9e7137bf1126ab"></a>

### `get_skin_weight_count() → int`

[surface_tool.cpp, строка 1269](../source/scene/79845deb532a55.html#f48)

Модификаторы `const`

Перечисление результата `SurfaceTool.SkinWeightCount`

По умолчанию возвращает `SKIN_4_WEIGHTS`, чтобы указать, что используются только 4 влияния костей на вершину.
Возвращает `SKIN_8_WEIGHTS`, если используется до 8 влияний.
**Примечание:** Эта функция возвращает перечисление, а не точное количество весов.

<a id="entry-4cdb086a5fabd4"></a>

### `index() → void`

[surface_tool.cpp, строка 748](../source/scene/79845deb532a55.html#f26)

Сжимает массив вершин, создавая массив индексов. Это может повысить производительность, избегая повторного использования вершин.

<a id="entry-a5ea630434b010"></a>

### `optimize_indices_for_cache() → void`

[surface_tool.cpp, строка 1287](../source/scene/79845deb532a55.html#f52)

Оптимизирует сортировку треугольников для производительности. Требует, чтобы `get_primitive_type` был `Mesh.PRIMITIVE_TRIANGLES`.

<a id="entry-859c38d487ddea"></a>

### `set_bones(bones: PackedInt32Array) → void`

[surface_tool.cpp, строка 352](../source/scene/79845deb532a55.html#f17)

Указывает массив костей, которые будут использоваться для *следующей* вершины. `bones` должен содержать 4 целых числа.

<a id="entry-aceb3207e715ba"></a>

### `set_color(color: Color) → void`

[surface_tool.cpp, строка 297](../source/scene/79845deb532a55.html#f11)

Указывает [Color](type-Color.md), который будет использоваться для *следующей* вершины. Если для каждой вершины необходимо задать эту информацию, а вы не предоставите ее для первой вершины, эта информация может вообще не использоваться.
**Примечание:** Материал должен иметь включенный `BaseMaterial3D.vertex_color_use_as_albedo`, чтобы цвет вершины был виден.

<a id="entry-afcf85aff49d6c"></a>

### `set_custom(channel_index: int, custom_color: Color) → void`

[surface_tool.cpp, строка 339](../source/scene/79845deb532a55.html#f16)

Устанавливает пользовательское значение для этой вершины для `channel_index`.
`set_custom_format` должен быть вызван первым для этого `channel_index`. Форматы, которые не являются RGBA, будут игнорировать другие цветовые каналы.

<a id="entry-11f31baae863b5"></a>

### `set_custom_format(channel_index: int, format: int) → void`

[surface_tool.cpp, строка 1273](../source/scene/79845deb532a55.html#f49)

Аргумент `format` · Перечисление `SurfaceTool.CustomFormat`

Устанавливает формат цвета для этого пользовательского `channel_index`. Используйте `CUSTOM_MAX` для отключения.
Должен вызываться после `begin` и должен быть установлен до `commit` или `commit_to_arrays`.

<a id="entry-b28d84e7323ae5"></a>

### `set_material(material: Material) → void`

[surface_tool.cpp, строка 1241](../source/scene/79845deb532a55.html#f44)

Устанавливает [Material](type-Material.md), который будет использоваться в создаваемом вами [Mesh](type-Mesh.md)'е.

<a id="entry-66e0f8b210ecf0"></a>

### `set_normal(normal: Vector3) → void`

[surface_tool.cpp, строка 306](../source/scene/79845deb532a55.html#f12)

Указывает нормаль для использования для *следующей* вершины. Если для каждой вершины необходимо установить эту информацию, а вы не предоставили ее для первой вершины, эта информация может вообще не использоваться.

<a id="entry-5e8d7d821f807c"></a>

### `set_skin_weight_count(count: int) → void`

[surface_tool.cpp, строка 1265](../source/scene/79845deb532a55.html#f47)

Аргумент `count` · Перечисление `SurfaceTool.SkinWeightCount`

Установите `SKIN_8_WEIGHTS`, чтобы указать, что можно использовать до 8 влияний костей на вершину.
По умолчанию используются только 4 влияния костей (`SKIN_4_WEIGHTS`).
**Примечание:** Эта функция принимает перечисление, а не точное количество весов.

<a id="entry-6ee6fd0654a9e8"></a>

### `set_smooth_group(index: int) → void`

[surface_tool.cpp, строка 374](../source/scene/79845deb532a55.html#f19)

Указывает группу сглаживания, используемую для *следующей* вершины. Если эта функция никогда не вызывается, все вершины будут иметь группу сглаживания по умолчанию `0` и будут сглажены с соседними вершинами той же группы. Чтобы создать сетку с плоскими нормалями, установите группу сглаживания на `-1`.
**Примечание:** Эта функция на самом деле принимает `uint32_t`, поэтому пользователи C# должны использовать `uint32.MaxValue` вместо `-1` для создания сетки с плоскими нормалями.

<a id="entry-5818c1bb424124"></a>

### `set_tangent(tangent: Plane) → void`

[surface_tool.cpp, строка 315](../source/scene/79845deb532a55.html#f13)

Указывает касательную для *следующей* вершины. Если для каждой вершины требуется эта информация, и вы не предоставили её для первой вершины, эта информация может быть не использована вообще.
**Примечание:** Хотя `tangent` является [Plane](type-Plane.md), он не представляет собой непосредственно касательную плоскость. Его `Plane.x`, `Plane.y` и `Plane.z` представляют собой касательный вектор, а `Plane.d` должен быть либо `-1`, либо `1`. См. также `Mesh.ARRAY_TANGENT`.

<a id="entry-7067b02ca2ca60"></a>

### `set_uv(uv: Vector2) → void`

[surface_tool.cpp, строка 323](../source/scene/79845deb532a55.html#f14)

Указывает набор UV-координат для использования в *следующей* вершине. Если для каждой вершины необходимо установить эту информацию, а вы не предоставили ее для первой вершины, эта информация может вообще не использоваться.

<a id="entry-5f576a7b4645f6"></a>

### `set_uv2(uv2: Vector2) → void`

[surface_tool.cpp, строка 331](../source/scene/79845deb532a55.html#f15)

Указывает необязательный второй набор UV-координат для использования для *следующей* вершины. Если для каждой вершины необходимо установить эту информацию, а вы не предоставили ее для первой вершины, эта информация может вообще не использоваться.

<a id="entry-ea8d181f41102a"></a>

### `set_weights(weights: PackedFloat32Array) → void`

[surface_tool.cpp, строка 363](../source/scene/79845deb532a55.html#f18)

Указывает значения веса для использования для *следующей* вершины. `weights` должен содержать 4 значения. Если для каждой вершины необходимо установить эту информацию, а вы не предоставили ее для первой вершины, эта информация может вообще не использоваться.

## Константы и перечисления

<a id="entry-1a692174bbc92a"></a>

### `CUSTOM_RGBA8_UNORM`

Значение `0` · Перечисление `CustomFormat`

Ограничивает диапазон данных, передаваемых в `set_custom`, беззнаковыми нормализованными значениями от 0 до 1, хранящимися в 8 битах на канал. См. `Mesh.ARRAY_CUSTOM_RGBA8_UNORM`.

<a id="entry-c108954317a19f"></a>

### `CUSTOM_RGBA8_SNORM`

Значение `1` · Перечисление `CustomFormat`

Ограничивает диапазон данных, передаваемых в `set_custom`, до нормализованных со знаком от -1 до 1, хранящихся в 8 битах на канал. См. `Mesh.ARRAY_CUSTOM_RGBA8_SNORM`.

<a id="entry-46fca988566f78"></a>

### `CUSTOM_RG_HALF`

Значение `2` · Перечисление `CustomFormat`

Сохраняет данные, переданные в `set_custom`, как числа с плавающей точкой половинной точности (half precision float) и использует только каналы красного и зеленого цветов. См. `Mesh.ARRAY_CUSTOM_RG_HALF`.

<a id="entry-b1e5ed39b12098"></a>

### `CUSTOM_RGBA_HALF`

Значение `3` · Перечисление `CustomFormat`

Сохраняет данные, переданные в `set_custom`, как числа с плавающей точкой половинной точности (half precision float) и использует все цветовые каналы. См. `Mesh.ARRAY_CUSTOM_RGBA_HALF`.

<a id="entry-206666f391c7d8"></a>

### `CUSTOM_R_FLOAT`

Значение `4` · Перечисление `CustomFormat`

Сохраняет данные, переданные в `set_custom`, как числа с плавающей точкой полной точности (full precision float) и использует только красный цветовой канал. См. `Mesh.ARRAY_CUSTOM_R_FLOAT`.

<a id="entry-24a36738df536b"></a>

### `CUSTOM_RG_FLOAT`

Значение `5` · Перечисление `CustomFormat`

Сохраняет данные, переданные в `set_custom`, как числа с плавающей точкой полной точности (full precision float) и использует только каналы красного и зеленого цветов. См. `Mesh.ARRAY_CUSTOM_RG_FLOAT`.

<a id="entry-7dbd3fbd059ddf"></a>

### `CUSTOM_RGB_FLOAT`

Значение `6` · Перечисление `CustomFormat`

Сохраняет данные, переданные в `set_custom`, как числа с плавающей точкой полной точности (full precision float) и использует только каналы красного, зеленого и синего цвета. См. `Mesh.ARRAY_CUSTOM_RGB_FLOAT`.

<a id="entry-c0ebb2298555d5"></a>

### `CUSTOM_RGBA_FLOAT`

Значение `7` · Перечисление `CustomFormat`

Сохраняет данные, переданные в [methodset_custom], как числа с плавающей точкой полной точности (full precision float) и использует все цветовые каналы. См. `Mesh.ARRAY_CUSTOM_RGBA_FLOAT`.

<a id="entry-f30436122a3925"></a>

### `CUSTOM_MAX`

Значение `8` · Перечисление `CustomFormat`

Используется для обозначения отключенного пользовательского канала.

<a id="entry-383ddb9c02a5a4"></a>

### `SKIN_4_WEIGHTS`

Значение `0` · Перечисление `SkinWeightCount`

На каждую отдельную вершину могут влиять только 4 веса костей.

<a id="entry-1bd590c9f9efd9"></a>

### `SKIN_8_WEIGHTS`

Значение `1` · Перечисление `SkinWeightCount`

На каждую отдельную вершину может влиять до 8 весов костей.

## Реализация в исходниках

- [modules/mono/glue/GodotSharp/GodotSharp/Compat.cs](../source/modules/6813521cedc1d0.html)
- [scene/resources/surface_tool.cpp](../source/scene/79845deb532a55.html)
- [scene/resources/surface_tool.h](../source/scene/8bff03a257c88d.html)
