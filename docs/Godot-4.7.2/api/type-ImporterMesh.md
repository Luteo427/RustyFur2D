# ImporterMesh

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/ImporterMesh.xml)

[Resource](type-Resource.md) содержащий геометрию на основе массива вершин во время процесса импорта.

ImporterMesh — это тип [Resource](type-Resource.md), аналогичный [ArrayMesh](type-ArrayMesh.md). Он содержит геометрию на основе вершинных массивов, разделённую на *поверхности*. Каждая поверхность содержит полностью отдельный массив и материал, используемый для её отрисовки. С точки зрения проектирования, сетка с несколькими поверхностями предпочтительнее сетки с одной поверхностью, поскольку объекты, созданные в программах 3D-редактирования, обычно содержат несколько материалов.
В отличие от своего аналога во время выполнения, [ImporterMesh](type-ImporterMesh.md) содержит данные сетки до выполнения различных этапов импорта, таких как генерация сетки LOD и теней. Изменить данные поверхности можно, вызвав `clear`, а затем `add_surface` для каждой поверхности.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Методы

<a id="entry-9de75a5a51ed28"></a>

### `add_blend_shape(name: String) → void`

[importer_mesh.cpp, строка 326](../source/scene/9660d2c2761d44.html#f2)

Добавляет имя для формы смешивания, которая будет добавлена с помощью `add_surface`. Необходимо вызвать перед добавлением поверхности.

<a id="entry-ad3f61a18104a5"></a>

### `add_surface(primitive: int, arrays: Array, blend_shapes: Array[] = [], lods: Dictionary = {}, material: Material = null, name: String = "", flags: int = 0) → void`

[importer_mesh.cpp, строка 348](../source/scene/9660d2c2761d44.html#f7)

Аргумент `primitive` · Перечисление `Mesh.PrimitiveType`

Создает новую поверхность. `Mesh.get_surface_count` станет `surf_idx` для этой новой поверхности.
Поверхности создаются для визуализации с использованием `primitive`, который может быть любым из значений, определенных в `Mesh.PrimitiveType`.
Аргумент `arrays` — это массив массивов. Каждый из элементов `Mesh.ARRAY_MAX` содержит массив с некоторыми данными сетки для этой поверхности, как описано соответствующим членом `Mesh.ArrayType` или `null`, если он не используется поверхностью. Например, `arrays[0]` — это массив вершин. Этот первый подмассив вершин всегда обязателен; остальные необязательны. Добавление индексного массива переводит эту поверхность в «индексный режим», где вершины и другие массивы становятся источниками данных, а индексный массив определяет порядок вершин. Все подмассивы должны иметь ту же длину, что и массив вершин (или быть кратными длине массива вершин, когда несколько элементов подмассива соответствуют одной вершине) или быть пустыми, за исключением `Mesh.ARRAY_INDEX`, если он используется.
Аргумент `blend_shapes` — это массив данных вершин для каждой формы смешивания. Каждый элемент — это массив той же структуры, что и `arrays`, но `Mesh.ARRAY_VERTEX`, `Mesh.ARRAY_NORMAL` и `Mesh.ARRAY_TANGENT` устанавливаются тогда и только тогда, когда они установлены в `arrays`, а все остальные записи — `null`.
Аргумент `lods` — это словарь с ключами [float](type-float.md) и значениями [PackedInt32Array](type-PackedInt32Array.md). Каждая запись в словаре представляет уровень детализации поверхности, где значение — это массив `Mesh.ARRAY_INDEX`, используемый для уровня детализации, а ключ примерно пропорционален расстоянию, на котором используются характеристики детализации. То есть, увеличение ключа детализации также увеличивает расстояние, на котором объекты должны находиться от камеры, прежде чем будет использован детализация.
Аргумент `flags` представляет собой побитовое ИЛИ, при необходимости: одного значения `Mesh.ArrayCustomFormat`, сдвинутого влево на `ARRAY_FORMAT_CUSTOMn_SHIFT` для каждого используемого пользовательского канала, `Mesh.ARRAY_FLAG_USE_DYNAMIC_UPDATE`, `Mesh.ARRAY_FLAG_USE_8_BONE_WEIGHTS` или `Mesh.ARRAY_FLAG_USES_EMPTY_VERTEX_ARRAY`.
**Примечание:** При использовании индексов рекомендуется использовать только точки, линии или треугольники.

<a id="entry-4a6242806daaea"></a>

### `clear() → void`

[importer_mesh.cpp, строка 949](../source/scene/9660d2c2761d44.html#f29)

Удаляет все поверхности и формы смешивания из этого [ImporterMesh](type-ImporterMesh.md).

<a id="entry-7070d5537b2d38"></a>

### `from_mesh(mesh: Mesh) → ImporterMesh`

[importer_mesh.cpp, строка 911](../source/scene/9660d2c2761d44.html#f28)

Модификаторы `static`

Преобразует заданный [Mesh](type-Mesh.md) в [ImporterMesh](type-ImporterMesh.md), копируя все её поверхности, формы смешивания, материалы и метаданные в новый объект [ImporterMesh](type-ImporterMesh.md).

<a id="entry-90b2b4590e5310"></a>

### `generate_lods(normal_merge_angle: float, normal_split_angle: float, bone_transform_array: Array) → void`

[importer_mesh.cpp, строка 570](../source/scene/9660d2c2761d44.html#f24)

Генерирует все уровни детализации для этого ImporterMesh.
`normal_merge_angle` указывается в градусах и используется так же, как настройки импортера в `lods`.
`normal_split_angle` не используется и остается только для совместимости со старыми версиями API.
К количеству сгенерированных уровней детализации можно получить доступ с помощью `get_surface_lod_count`, а каждый уровень детализации доступен в `get_surface_lod_size` и `get_surface_lod_indices`.
`bone_transform_array` — это [Array](type-Array.md), который может быть как пустым, так и содержать [Transform3D](type-Transform3D.md), которые для каждого идентификатора костей сетки будут применять скиннинг сетки при генерации вариаций сетки LOD. Обычно это используется для учета расхождений в масштабе между самой сеткой и ее данными скиннинга.

<a id="entry-13ede6acbf93f8"></a>

### `get_blend_shape_count() → int`

[importer_mesh.cpp, строка 331](../source/scene/9660d2c2761d44.html#f3)

Модификаторы `const`

Возвращает количество форм смешивания, которые содержит сетка.

<a id="entry-c839602c0b1ccd"></a>

### `get_blend_shape_mode() → int`

[importer_mesh.cpp, строка 344](../source/scene/9660d2c2761d44.html#f6)

Модификаторы `const`

Перечисление результата `Mesh.BlendShapeMode`

Возвращает режим смешивания форм для данной сетки.

<a id="entry-b5e9ca6e07d421"></a>

### `get_blend_shape_name(blend_shape_idx: int) → String`

[importer_mesh.cpp, строка 335](../source/scene/9660d2c2761d44.html#f4)

Модификаторы `const`

Возвращает имя формы смешивания по данному индексу.

<a id="entry-42892c5a8323a2"></a>

### `get_lightmap_size_hint() → Vector2i`

[importer_mesh.cpp, строка 1547](../source/scene/9660d2c2761d44.html#f41)

Модификаторы `const`

Возвращает подсказку о размере этой сетки для развертки карты освещения в UV-пространстве.

<a id="entry-add0cf12d6a026"></a>

### `get_mesh(base_mesh: ArrayMesh = null) → ArrayMesh`

[importer_mesh.cpp, строка 859](../source/scene/9660d2c2761d44.html#f27)

Возвращает данные сетки, представленные этим [ImporterMesh](type-ImporterMesh.md), как пригодный для использования [ArrayMesh](type-ArrayMesh.md).
Этот метод кэширует возвращенную сетку, и последующие вызовы будут возвращать кэшированные данные до тех пор, пока не будет вызван `clear`.
Если еще не кэшированы и предоставлен `base_mesh`, `base_mesh` будет использоваться и мутироваться.

<a id="entry-c1066a440d09a5"></a>

### `get_surface_arrays(surface_idx: int) → Array`

[importer_mesh.cpp, строка 394](../source/scene/9660d2c2761d44.html#f10)

Модификаторы `const`

Возвращает [Texture2D](type-Texture2D.md) заданного кадра.Возвращает массивы вершин, нормалей, UV и т. д., которые составляют запрошенную поверхность. См. `add_surface`.

<a id="entry-58a5b0d64c45b4"></a>

### `get_surface_blend_shape_arrays(surface_idx: int, blend_shape_idx: int) → Array`

[importer_mesh.cpp, строка 408](../source/scene/9660d2c2761d44.html#f13)

Модификаторы `const`

Возвращает один набор массивов форм смешивания для запрошенного индекса формы смешивания для поверхности.

<a id="entry-6de463dd80c439"></a>

### `get_surface_count() → int`

[importer_mesh.cpp, строка 386](../source/scene/9660d2c2761d44.html#f8)

Модификаторы `const`

Возвращает количество поверхностей, которые содержит сетка.

<a id="entry-2c995f30e8a77f"></a>

### `get_surface_format(surface_idx: int) → int`

[importer_mesh.cpp, строка 430](../source/scene/9660d2c2761d44.html#f17)

Модификаторы `const`

Возвращает формат поверхности, которую содержит сетка.

<a id="entry-3f95a2a7893d1b"></a>

### `get_surface_lod_count(surface_idx: int) → int`

[importer_mesh.cpp, строка 413](../source/scene/9660d2c2761d44.html#f14)

Модификаторы `const`

Возвращает количество уровней детализации (LOD), которые сетка содержит на заданной поверхности.

<a id="entry-35f7e84fe1b4cb"></a>

### `get_surface_lod_indices(surface_idx: int, lod_idx: int) → PackedInt32Array`

[importer_mesh.cpp, строка 417](../source/scene/9660d2c2761d44.html#f15)

Модификаторы `const`

Возвращает индекс буфера уровня детализации (LOD) данных для поверхности.

<a id="entry-ed80cb81c0b063"></a>

### `get_surface_lod_size(surface_idx: int, lod_idx: int) → float`

[importer_mesh.cpp, строка 424](../source/scene/9660d2c2761d44.html#f16)

Модификаторы `const`

Возвращает соотношение сторон экрана, которое активирует уровень детализации для поверхности.

<a id="entry-6e7e94211df9f1"></a>

### `get_surface_material(surface_idx: int) → Material`

[importer_mesh.cpp, строка 435](../source/scene/9660d2c2761d44.html#f18)

Модификаторы `const`

Возвращает [Material](type-Material.md) в заданной поверхности. Поверхность визуализируется с использованием этого материала.

<a id="entry-bc0da6ad106a0f"></a>

### `get_surface_name(surface_idx: int) → String`

[importer_mesh.cpp, строка 398](../source/scene/9660d2c2761d44.html#f11)

Модификаторы `const`

Получает имя, назначенное этой поверхности.

<a id="entry-79068146e1c97f"></a>

### `get_surface_primitive_type(surface_idx: int) → int`

[importer_mesh.cpp, строка 390](../source/scene/9660d2c2761d44.html#f9)

Перечисление результата `Mesh.PrimitiveType`

Возвращает тип примитива запрошенной поверхности (см. `add_surface`).

<a id="entry-e16f03ad031ec6"></a>

### `merge_importer_meshes(importer_meshes: ImporterMesh[], relative_transforms: Transform3D[], deduplicate_surfaces: bool = true) → ImporterMesh`

[importer_mesh.cpp, строка 44](../source/scene/9660d2c2761d44.html#f0)

Модификаторы `static`

Объединяет несколько [ImporterMesh](type-ImporterMesh.md) в один [ImporterMesh](type-ImporterMesh.md). Каждая входная сетка преобразуется соответствующим [Transform3D](type-Transform3D.md) из массива `relative_transforms`, который должен иметь тот же размер, что и `importer_meshes`. Поддерживаются отрицательные масштабы, и порядок обхода в данных сетки будет скорректирован с учетом этого.
Если `deduplicate_surfaces` имеет значение `true` и несколько сеток имеют поверхности с одинаковыми именами и форматами, поверхности будут объединены при слиянии сеток и будут использовать материал первой совпадающей поверхности. Это полезно для уменьшения количества поверхностей в результирующей сетке и позволяет избежать дублирования материалов. Поверхности с весами костей никогда не будут дедуплицированы. Если `deduplicate_surfaces` имеет значение `false`, поверхности всегда будут храниться отдельно и им будут присвоены уникальные имена.
**Предупреждение:** Формы смешивания и уровни детализации (LOD) не поддерживаются и будут отброшены. Не используйте эту функцию для отбрасывания форм смешивания и уровней детализации, так как поддержка этих параметров может быть добавлена в будущем.

<a id="entry-9a50e0990638cb"></a>

### `set_blend_shape_mode(mode: int) → void`

[importer_mesh.cpp, строка 340](../source/scene/9660d2c2761d44.html#f5)

Аргумент `mode` · Перечисление `Mesh.BlendShapeMode`

Устанавливает режим смешивания форм.

<a id="entry-cab89d0299e4ee"></a>

### `set_lightmap_size_hint(size: Vector2i) → void`

[importer_mesh.cpp, строка 1543](../source/scene/9660d2c2761d44.html#f40)

Задает подсказку по размеру этой сетки для развертки карты освещения в UV-пространстве.

<a id="entry-76f7781ed5f3ab"></a>

### `set_surface_material(surface_idx: int, material: Material) → void`

[importer_mesh.cpp, строка 440](../source/scene/9660d2c2761d44.html#f19)

Устанавливает [Material](type-Material.md) для заданной поверхности. Поверхность будет визуализироваться с использованием этого материала.

<a id="entry-4cc1a1a5b577db"></a>

### `set_surface_name(surface_idx: int, name: String) → void`

[importer_mesh.cpp, строка 402](../source/scene/9660d2c2761d44.html#f12)

Задает имя для данной поверхности.

## Реализация в исходниках

- [modules/mono/glue/GodotSharp/GodotSharp/Compat.cs](../source/modules/6813521cedc1d0.html)
- [scene/resources/3d/importer_mesh.cpp](../source/scene/9660d2c2761d44.html)
