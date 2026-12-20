# NavigationMesh

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/NavigationMesh.xml)

Навигационная сетка, определяющая проходимую территорию и препятствия.

Навигационная сетка представляет собой набор полигонов, которые определяют, по каким областям среды можно перемещатся, чтобы помочь агентам находить путь в сложных пространствах.

**experimental** 

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Руководства

- [Using NavigationMeshes](../manual/tutorials/navigation/navigation_using_navigationmeshes.html)
- [3D Navigation Demo](https://godotengine.org/asset-library/asset/2743)

## Методы

<a id="entry-8ddadb8679d9fb"></a>

### `add_polygon(polygon: PackedInt32Array) → void`

[navigation_mesh.cpp, строка 350](../source/scene/353e2531c9c587.html#f57)

Добавляет полигон, используя индексы вершин, которые вы получаете при вызове `get_vertices`.

<a id="entry-4a6242806daaea"></a>

### `clear() → void`

[navigation_mesh.cpp, строка 372](../source/scene/353e2531c9c587.html#f61)

Очищает внутренние массивы вершин и индексов полигонов.

<a id="entry-d9cecd39d3a2c3"></a>

### `clear_polygons() → void`

[navigation_mesh.cpp, строка 367](../source/scene/353e2531c9c587.html#f60)

Очищает массив полигонов, но не очищает массив вершин.

<a id="entry-056eb1bb47696a"></a>

### `create_from_mesh(mesh: Mesh) → void`

[navigation_mesh.cpp, строка 39](../source/scene/353e2531c9c587.html#f0)

Инициализирует навигационную сетку, устанавливая вершины и индексы в соответствии с [Mesh](type-Mesh.md).
**Примечание:** Заданная `mesh` должна иметь тип `Mesh.PRIMITIVE_TRIANGLES` и иметь массив индексов.

<a id="entry-fdf8af2c3b5c0d"></a>

### `get_collision_mask_value(layer_number: int) → bool`

[navigation_mesh.cpp, строка 116](../source/scene/353e2531c9c587.html#f8)

Модификаторы `const`

Возвращает, включен ли указанный слой `geometry_collision_mask`, учитывая `layer_number` от 1 до 32.

<a id="entry-cbb9abb29478ec"></a>

### `get_polygon(idx: int) → PackedInt32Array`

[navigation_mesh.cpp, строка 361](../source/scene/353e2531c9c587.html#f59)

Возвращает [PackedInt32Array](type-PackedInt32Array.md), содержащий индексы вершин созданного полигона.

<a id="entry-c7e3840d1fb83b"></a>

### `get_polygon_count() → int`

[navigation_mesh.cpp, строка 356](../source/scene/353e2531c9c587.html#f58)

Модификаторы `const`

Возвращает количество полигонов в навигационной сетке.

<a id="entry-6ccb22390afb73"></a>

### `get_vertices() → PackedVector3Array`

[navigation_mesh.cpp, строка 314](../source/scene/353e2531c9c587.html#f52)

Модификаторы `const`

Возвращает [PackedVector3Array](type-PackedVector3Array.md), содержащий все вершины, используемые для создания полигонов.

<a id="entry-d679c230eb003a"></a>

### `set_collision_mask_value(layer_number: int, value: bool) → void`

[navigation_mesh.cpp, строка 104](../source/scene/353e2531c9c587.html#f7)

На основе `value` включает или отключает указанный слой в `geometry_collision_mask` при заданном `layer_number` от 1 до 32.

<a id="entry-4c3ab3173f3991"></a>

### `set_vertices(vertices: PackedVector3Array) → void`

[navigation_mesh.cpp, строка 308](../source/scene/353e2531c9c587.html#f51)

Задает вершины, которые затем можно индексировать для создания полигонов с помощью метода `add_polygon`.

## Свойства

<a id="entry-a686666abb2ddc"></a>

### `agent_height`

Тип `float` · Запись `set_agent_height` · Чтение `get_agent_height` · По умолчанию `1.5`

Минимальная высота от пола до потолка, при которой площадь пола все еще будет считаться пригодной для ходьбы.
**Примечание:** При выпечке это значение будет округлено до ближайшего кратного `cell_height`.

<a id="entry-d1d27fa2a91bba"></a>

### `agent_max_climb`

Тип `float` · Запись `set_agent_max_climb` · Чтение `get_agent_max_climb` · По умолчанию `0.25`

Минимальная высота уступа, которая считается все еще проходимой.
**Примечание:** При выпечке это значение будет округлено до ближайшего кратного `cell_height`.

<a id="entry-cf2e1079576773"></a>

### `agent_max_slope`

Тип `float` · Запись `set_agent_max_slope` · Чтение `get_agent_max_slope` · По умолчанию `45.0`

Максимальный уклон, который считается пригодным для ходьбы, в градусах.

<a id="entry-a7ef5f60dd5430"></a>

### `agent_radius`

Тип `float` · Запись `set_agent_radius` · Чтение `get_agent_radius` · По умолчанию `0.5`

Расстояние, на которое будет размыта/сокращена проходимая область поля высот от препятствий.
**Примечание:** При запекании это значение будет округлено до ближайшего значения, кратного `cell_size`.
**Примечание:** Радиус должен быть равен или больше `0.0`. Если радиус равен `0.0`, исправить недопустимые наложения контуров и другие ошибки точности во время запекания будет невозможно. В результате некоторые препятствия могут быть некорректно исключены из финальной навигационной сетки или могут привести к удалению полигонов навигационной сетки.

<a id="entry-603ef4ad378c62"></a>

### `border_size`

Тип `float` · Запись `set_border_size` · Чтение `get_border_size` · По умолчанию `0.0`

Размер ненавигируемой границы вокруг области запекания.
В сочетании со значением `filter_baking_aabb` и значением `edge_max_error`, равным `1.0` или меньше размера границы, может использоваться для запекания навигационных сеток, выровненных по тайлам, без уменьшения краёв тайлов на `agent_radius`.
**Примечание:** Если это значение не равно `0.0`, оно будет округлено до ближайшего значения, кратного `cell_size` во время запекания.

<a id="entry-2778769484b410"></a>

### `cell_height`

Тип `float` · Запись `set_cell_height` · Чтение `get_cell_height` · По умолчанию `0.25`

Ячейка высоты, используемая для растеризации вершин навигационной сетки по оси Y. Должна совпадать с высотой ячейки на навигационной карте.

<a id="entry-612749fadbd38d"></a>

### `cell_size`

Тип `float` · Запись `set_cell_size` · Чтение `get_cell_size` · По умолчанию `0.25`

Ячейка высоты, используемая для растеризации вершин навигационной сетки на плоскости XZ. Должна совпадать с размером ячейки на навигационной карте.

<a id="entry-4623d293e129bc"></a>

### `detail_sample_distance`

Тип `float` · Запись `set_detail_sample_distance` · Чтение `get_detail_sample_distance` · По умолчанию `6.0`

Расстояние выборки, используемое при создании сетки детализации, в единицах ячеек.

<a id="entry-8b9f223a835891"></a>

### `detail_sample_max_error`

Тип `float` · Запись `set_detail_sample_max_error` · Чтение `get_detail_sample_max_error` · По умолчанию `1.0`

Максимальное расстояние, на которое должна отклоняться поверхность сетки детали от поля высоты, в единицах ячеек.

<a id="entry-ee9dca62ad2879"></a>

### `edge_max_error`

Тип `float` · Запись `set_edge_max_error` · Чтение `get_edge_max_error` · По умолчанию `1.3`

Максимальное расстояние, на которое края упрощенного контура должны отклоняться от исходного необработанного контура.

<a id="entry-63af36df4e069a"></a>

### `edge_max_length`

Тип `float` · Запись `set_edge_max_length` · Чтение `get_edge_max_length` · По умолчанию `0.0`

Максимально допустимая длина контурных кромок вдоль границы сетки. Значение `0.0` отключает эту функцию.
**Примечание:** При запекании это значение будет округлено до ближайшего кратного `cell_size`.

<a id="entry-df2f9c165f92a7"></a>

### `filter_baking_aabb`

Тип `AABB` · Запись `set_filter_baking_aabb` · Чтение `get_filter_baking_aabb` · По умолчанию `AABB(0, 0, 0, 0, 0, 0)`

Если запекание [AABB](type-AABB.md) имеет объем, запекание навигационной сетки будет ограничено его охватывающей областью.

<a id="entry-097aa519fe4404"></a>

### `filter_baking_aabb_offset`

Тип `Vector3` · Запись `set_filter_baking_aabb_offset` · Чтение `get_filter_baking_aabb_offset` · По умолчанию `Vector3(0, 0, 0)`

Смещение позиции, примененное к `filter_baking_aabb` [AABB](type-AABB.md).

<a id="entry-e4f85f591b2726"></a>

### `filter_ledge_spans`

Тип `bool` · Запись `set_filter_ledge_spans` · Чтение `get_filter_ledge_spans` · По умолчанию `false`

Если `true`, то пролеты, являющиеся уступами, помечаются как непроходимые.

<a id="entry-e1d5a4e918e85d"></a>

### `filter_low_hanging_obstacles`

Тип `bool` · Запись `set_filter_low_hanging_obstacles` · Чтение `get_filter_low_hanging_obstacles` · По умолчанию `false`

Если `true`, то непроходимые участки помечаются как проходимые, если их максимум находится в пределах `agent_max_climb` от проходимого соседа.

<a id="entry-d2a5e929f489e6"></a>

### `filter_walkable_low_height_spans`

Тип `bool` · Запись `set_filter_walkable_low_height_spans` · Чтение `get_filter_walkable_low_height_spans` · По умолчанию `false`

Если `true`, то проходящие пролеты помечаются как непроходимые, если просвет над пролетом меньше, чем `agent_height`.

<a id="entry-496c20dab9e24b"></a>

### `geometry_collision_mask`

Тип `int` · Запись `set_collision_mask` · Чтение `get_collision_mask` · По умолчанию `4294967295`

Физические слои для сканирования на предмет статических коллайдеров.
Используется только когда `geometry_parsed_geometry_type` равен `PARSED_GEOMETRY_STATIC_COLLIDERS` или `PARSED_GEOMETRY_BOTH`.

<a id="entry-0736c44ce09e16"></a>

### `geometry_parsed_geometry_type`

Тип `int` · Запись `set_parsed_geometry_type` · Чтение `get_parsed_geometry_type` · Перечисление `NavigationMesh.ParsedGeometryType` · По умолчанию `2`

Определяет, какой тип узлов будет анализироваться как геометрия.

<a id="entry-a9a254b81ae0cc"></a>

### `geometry_source_geometry_mode`

Тип `int` · Запись `set_source_geometry_mode` · Чтение `get_source_geometry_mode` · Перечисление `NavigationMesh.SourceGeometryMode` · По умолчанию `0`

Источник геометрии, используемой при выпечке.

<a id="entry-08e5efbf99a6a6"></a>

### `geometry_source_group_name`

Тип `StringName` · Запись `set_source_group_name` · Чтение `get_source_group_name` · По умолчанию `&"navigation_mesh_source_group"`

Имя группы для сканирования геометрии.
Используется только когда `geometry_source_geometry_mode` равно `SOURCE_GEOMETRY_GROUPS_WITH_CHILDREN` или `SOURCE_GEOMETRY_GROUPS_EXPLICIT`.

<a id="entry-ba67bfff4aeff9"></a>

### `region_merge_size`

Тип `float` · Запись `set_region_merge_size` · Чтение `get_region_merge_size` · По умолчанию `20.0`

Любые регионы с размером меньше этого будут объединены с регионами большего размера, если это возможно.
**Примечание:** Это значение будет возведено в квадрат для расчета количества ячеек. Например, значение 20 установит количество ячеек равным 400.

<a id="entry-2455774b400e59"></a>

### `region_min_size`

Тип `float` · Запись `set_region_min_size` · Чтение `get_region_min_size` · По умолчанию `2.0`

Минимальный размер региона для его создания.
**Примечание:** Это значение будет возведено в квадрат для расчета минимального количества ячеек, разрешенных для формирования изолированных островных областей. Например, значение 8 установит количество ячеек равным 64.

<a id="entry-79b31d5a558e8e"></a>

### `sample_partition_type`

Тип `int` · Запись `set_sample_partition_type` · Чтение `get_sample_partition_type` · Перечисление `NavigationMesh.SamplePartitionType` · По умолчанию `0`

Алгоритм разбиения для создания полигонов навигационной сетки.

<a id="entry-6bbbbc9eae101e"></a>

### `vertices_per_polygon`

Тип `float` · Запись `set_vertices_per_polygon` · Чтение `get_vertices_per_polygon` · По умолчанию `6.0`

Максимально допустимое количество вершин для полигонов, создаваемых в процессе преобразования контура в полигон.

## Константы и перечисления

<a id="entry-66c8bc860f5b0e"></a>

### `SAMPLE_PARTITION_WATERSHED`

Значение `0` · Перечисление `SamplePartitionType`

Разделение водораздела. Обычно это лучший выбор, если вы предварительно вычисляете навигационную сетку, используйте его, если у вас большие открытые пространства.

<a id="entry-ba511c382f8c38"></a>

### `SAMPLE_PARTITION_MONOTONE`

Значение `1` · Перечисление `SamplePartitionType`

Монотонное разбиение. Используйте это, если вам нужна быстрая генерация навигационной сетки.

<a id="entry-6bef10f0893e46"></a>

### `SAMPLE_PARTITION_LAYERS`

Значение `2` · Перечисление `SamplePartitionType`

Разделение слоев. Хороший выбор для использования в мозаичной навигационной сетке с тайлами среднего и малого размера.

<a id="entry-6552ba35ced8bf"></a>

### `SAMPLE_PARTITION_MAX`

Значение `3` · Перечисление `SamplePartitionType`

Представляет размер перечисления `SamplePartitionType`.

<a id="entry-ad523fad44c0ba"></a>

### `PARSED_GEOMETRY_MESH_INSTANCES`

Значение `0` · Перечисление `ParsedGeometryType`

Анализирует экземпляры сетки как геометрию. Сюда входят узлы [MeshInstance3D](type-MeshInstance3D.md), [CSGShape3D](type-CSGShape3D.md) и [GridMap](type-GridMap.md).

<a id="entry-b07c6ac5ad401b"></a>

### `PARSED_GEOMETRY_STATIC_COLLIDERS`

Значение `1` · Перечисление `ParsedGeometryType`

Анализирует коллайдеры [StaticBody3D](type-StaticBody3D.md) как геометрию. Коллайдер должен находиться в любом из слоев, указанных `geometry_collision_mask`.

<a id="entry-461f8287031fd8"></a>

### `PARSED_GEOMETRY_BOTH`

Значение `2` · Перечисление `ParsedGeometryType`

Оба `PARSED_GEOMETRY_MESH_INSTANCES` и `PARSED_GEOMETRY_STATIC_COLLIDERS`.

<a id="entry-ca2c5e940e8e46"></a>

### `PARSED_GEOMETRY_MAX`

Значение `3` · Перечисление `ParsedGeometryType`

Представляет размер перечисления `ParsedGeometryType`.

<a id="entry-0c33af9ce04584"></a>

### `SOURCE_GEOMETRY_ROOT_NODE_CHILDREN`

Значение `0` · Перечисление `SourceGeometryMode`

Рекурсивно сканирует дочерние узлы корневого узла на предмет геометрии.

<a id="entry-4b5509e5d75bd0"></a>

### `SOURCE_GEOMETRY_GROUPS_WITH_CHILDREN`

Значение `1` · Перечисление `SourceGeometryMode`

Сканирует узлы в группе и их дочерние узлы рекурсивно на предмет геометрии. Группа указывается `geometry_source_group_name`.

<a id="entry-1adcca783e1e4a"></a>

### `SOURCE_GEOMETRY_GROUPS_EXPLICIT`

Значение `2` · Перечисление `SourceGeometryMode`

Использует узлы в группе для геометрии. Группа указывается `geometry_source_group_name`.

<a id="entry-379ae8586eac8a"></a>

### `SOURCE_GEOMETRY_MAX`

Значение `3` · Перечисление `SourceGeometryMode`

Представляет размер перечисления `SourceGeometryMode`.

## Дополнительные методы в дампе Windows

<a id="entry-eadcbef7538c3a"></a>

### `set_sample_partition_type(sample_partition_type: enum::NavigationMesh.SamplePartitionType) → void`

[navigation_mesh.cpp, строка 77](../source/scene/353e2531c9c587.html#f1)

Записывает значение свойства `sample_partition_type`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-df7ef8f6a9521e"></a>

### `get_sample_partition_type() → enum::NavigationMesh.SamplePartitionType`

[navigation_mesh.cpp, строка 82](../source/scene/353e2531c9c587.html#f2)

Возвращает значение свойства `sample_partition_type`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-457861fc1f3510"></a>

### `set_parsed_geometry_type(geometry_type: enum::NavigationMesh.ParsedGeometryType) → void`

[navigation_mesh.cpp, строка 86](../source/scene/353e2531c9c587.html#f3)

Записывает значение свойства `geometry_parsed_geometry_type`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-26a7ed8059bd29"></a>

### `get_parsed_geometry_type() → enum::NavigationMesh.ParsedGeometryType`

[navigation_mesh.cpp, строка 92](../source/scene/353e2531c9c587.html#f4)

Возвращает значение свойства `geometry_parsed_geometry_type`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-50deeaf2deeb85"></a>

### `set_collision_mask(mask: int) → void`

[navigation_mesh.cpp, строка 96](../source/scene/353e2531c9c587.html#f5)

Записывает значение свойства `geometry_collision_mask`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-878622bdfe09f1"></a>

### `get_collision_mask() → int`

[navigation_mesh.cpp, строка 100](../source/scene/353e2531c9c587.html#f6)

Возвращает значение свойства `geometry_collision_mask`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-ee3a1515f2adff"></a>

### `set_source_geometry_mode(mask: enum::NavigationMesh.SourceGeometryMode) → void`

[navigation_mesh.cpp, строка 122](../source/scene/353e2531c9c587.html#f9)

Записывает значение свойства `geometry_source_geometry_mode`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-dc1e1e0526d192"></a>

### `get_source_geometry_mode() → enum::NavigationMesh.SourceGeometryMode`

[navigation_mesh.cpp, строка 128](../source/scene/353e2531c9c587.html#f10)

Возвращает значение свойства `geometry_source_geometry_mode`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-09f4bf05c11e59"></a>

### `set_source_group_name(mask: StringName) → void`

[navigation_mesh.cpp, строка 132](../source/scene/353e2531c9c587.html#f11)

Записывает значение свойства `geometry_source_group_name`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-5a2f429ed219a0"></a>

### `get_source_group_name() → StringName`

[navigation_mesh.cpp, строка 136](../source/scene/353e2531c9c587.html#f12)

Возвращает значение свойства `geometry_source_group_name`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-6d0c9c417ec6ce"></a>

### `set_cell_size(cell_size: float) → void`

[navigation_mesh.cpp, строка 140](../source/scene/353e2531c9c587.html#f13)

Записывает значение свойства `cell_size`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-296ac5ca418e87"></a>

### `get_cell_size() → float`

[navigation_mesh.cpp, строка 145](../source/scene/353e2531c9c587.html#f14)

Возвращает значение свойства `cell_size`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-6074ec108d4638"></a>

### `set_cell_height(cell_height: float) → void`

[navigation_mesh.cpp, строка 149](../source/scene/353e2531c9c587.html#f15)

Записывает значение свойства `cell_height`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-5267498845381b"></a>

### `get_cell_height() → float`

[navigation_mesh.cpp, строка 154](../source/scene/353e2531c9c587.html#f16)

Возвращает значение свойства `cell_height`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-9b72cbd7e396cc"></a>

### `set_border_size(border_size: float) → void`

[navigation_mesh.cpp, строка 158](../source/scene/353e2531c9c587.html#f17)

Записывает значение свойства `border_size`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-6d55aee1dd5717"></a>

### `get_border_size() → float`

[navigation_mesh.cpp, строка 163](../source/scene/353e2531c9c587.html#f18)

Возвращает значение свойства `border_size`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-9164a2eb2d3377"></a>

### `set_agent_height(agent_height: float) → void`

[navigation_mesh.cpp, строка 167](../source/scene/353e2531c9c587.html#f19)

Записывает значение свойства `agent_height`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-e68f21eb98b35d"></a>

### `get_agent_height() → float`

[navigation_mesh.cpp, строка 172](../source/scene/353e2531c9c587.html#f20)

Возвращает значение свойства `agent_height`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-f0c82ba9602e12"></a>

### `set_agent_radius(agent_radius: float) → void`

[navigation_mesh.cpp, строка 176](../source/scene/353e2531c9c587.html#f21)

Записывает значение свойства `agent_radius`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-d22dd04e430e13"></a>

### `get_agent_radius() → float`

[navigation_mesh.cpp, строка 181](../source/scene/353e2531c9c587.html#f22)

Возвращает значение свойства `agent_radius`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-96839656c5dbf2"></a>

### `set_agent_max_climb(agent_max_climb: float) → void`

[navigation_mesh.cpp, строка 185](../source/scene/353e2531c9c587.html#f23)

Записывает значение свойства `agent_max_climb`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-415cb4ba1c65f2"></a>

### `get_agent_max_climb() → float`

[navigation_mesh.cpp, строка 190](../source/scene/353e2531c9c587.html#f24)

Возвращает значение свойства `agent_max_climb`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-50f43afe716482"></a>

### `set_agent_max_slope(agent_max_slope: float) → void`

[navigation_mesh.cpp, строка 194](../source/scene/353e2531c9c587.html#f25)

Записывает значение свойства `agent_max_slope`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-33ae183c9773b0"></a>

### `get_agent_max_slope() → float`

[navigation_mesh.cpp, строка 199](../source/scene/353e2531c9c587.html#f26)

Возвращает значение свойства `agent_max_slope`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-b8579d074d78d5"></a>

### `set_region_min_size(region_min_size: float) → void`

[navigation_mesh.cpp, строка 203](../source/scene/353e2531c9c587.html#f27)

Записывает значение свойства `region_min_size`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-a97d459241fc81"></a>

### `get_region_min_size() → float`

[navigation_mesh.cpp, строка 208](../source/scene/353e2531c9c587.html#f28)

Возвращает значение свойства `region_min_size`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-a44fb0014b12aa"></a>

### `set_region_merge_size(region_merge_size: float) → void`

[navigation_mesh.cpp, строка 212](../source/scene/353e2531c9c587.html#f29)

Записывает значение свойства `region_merge_size`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-b2f7940c027ae8"></a>

### `get_region_merge_size() → float`

[navigation_mesh.cpp, строка 217](../source/scene/353e2531c9c587.html#f30)

Возвращает значение свойства `region_merge_size`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-dece53f8208cf7"></a>

### `set_edge_max_length(edge_max_length: float) → void`

[navigation_mesh.cpp, строка 221](../source/scene/353e2531c9c587.html#f31)

Записывает значение свойства `edge_max_length`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-626316babd9336"></a>

### `get_edge_max_length() → float`

[navigation_mesh.cpp, строка 226](../source/scene/353e2531c9c587.html#f32)

Возвращает значение свойства `edge_max_length`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-1a689cf7edbc6c"></a>

### `set_edge_max_error(edge_max_error: float) → void`

[navigation_mesh.cpp, строка 230](../source/scene/353e2531c9c587.html#f33)

Записывает значение свойства `edge_max_error`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-c9238fed7ab384"></a>

### `get_edge_max_error() → float`

[navigation_mesh.cpp, строка 235](../source/scene/353e2531c9c587.html#f34)

Возвращает значение свойства `edge_max_error`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-034460f77d8608"></a>

### `set_vertices_per_polygon(vertices_per_polygon: float) → void`

[navigation_mesh.cpp, строка 239](../source/scene/353e2531c9c587.html#f35)

Записывает значение свойства `vertices_per_polygon`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-7197ef96ba1f24"></a>

### `get_vertices_per_polygon() → float`

[navigation_mesh.cpp, строка 244](../source/scene/353e2531c9c587.html#f36)

Возвращает значение свойства `vertices_per_polygon`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-d177b1531ccc68"></a>

### `set_detail_sample_distance(detail_sample_dist: float) → void`

[navigation_mesh.cpp, строка 248](../source/scene/353e2531c9c587.html#f37)

Записывает значение свойства `detail_sample_distance`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-a66086a4c0a0cc"></a>

### `get_detail_sample_distance() → float`

[navigation_mesh.cpp, строка 253](../source/scene/353e2531c9c587.html#f38)

Возвращает значение свойства `detail_sample_distance`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-73142e3cc1debb"></a>

### `set_detail_sample_max_error(detail_sample_max_error: float) → void`

[navigation_mesh.cpp, строка 257](../source/scene/353e2531c9c587.html#f39)

Записывает значение свойства `detail_sample_max_error`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-fc15c784f7497a"></a>

### `get_detail_sample_max_error() → float`

[navigation_mesh.cpp, строка 262](../source/scene/353e2531c9c587.html#f40)

Возвращает значение свойства `detail_sample_max_error`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-1c1bd58634c603"></a>

### `set_filter_low_hanging_obstacles(filter_low_hanging_obstacles: bool) → void`

[navigation_mesh.cpp, строка 266](../source/scene/353e2531c9c587.html#f41)

Записывает значение свойства `filter_low_hanging_obstacles`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-b75f63957bf28f"></a>

### `get_filter_low_hanging_obstacles() → bool`

[navigation_mesh.cpp, строка 270](../source/scene/353e2531c9c587.html#f42)

Возвращает значение свойства `filter_low_hanging_obstacles`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-e74c5a3ed3cb6b"></a>

### `set_filter_ledge_spans(filter_ledge_spans: bool) → void`

[navigation_mesh.cpp, строка 274](../source/scene/353e2531c9c587.html#f43)

Записывает значение свойства `filter_ledge_spans`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-3b8f0534842a10"></a>

### `get_filter_ledge_spans() → bool`

[navigation_mesh.cpp, строка 278](../source/scene/353e2531c9c587.html#f44)

Возвращает значение свойства `filter_ledge_spans`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-39eef7c62d55a8"></a>

### `set_filter_walkable_low_height_spans(filter_walkable_low_height_spans: bool) → void`

[navigation_mesh.cpp, строка 282](../source/scene/353e2531c9c587.html#f45)

Записывает значение свойства `filter_walkable_low_height_spans`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-e53b13514c600e"></a>

### `get_filter_walkable_low_height_spans() → bool`

[navigation_mesh.cpp, строка 286](../source/scene/353e2531c9c587.html#f46)

Возвращает значение свойства `filter_walkable_low_height_spans`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-149fea1cfa6002"></a>

### `set_filter_baking_aabb(baking_aabb: AABB) → void`

[navigation_mesh.cpp, строка 290](../source/scene/353e2531c9c587.html#f47)

Записывает значение свойства `filter_baking_aabb`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-3e8d6cf506287c"></a>

### `get_filter_baking_aabb() → AABB`

[navigation_mesh.cpp, строка 295](../source/scene/353e2531c9c587.html#f48)

Возвращает значение свойства `filter_baking_aabb`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-02fb959bce40d3"></a>

### `set_filter_baking_aabb_offset(baking_aabb_offset: Vector3) → void`

[navigation_mesh.cpp, строка 299](../source/scene/353e2531c9c587.html#f49)

Записывает значение свойства `filter_baking_aabb_offset`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-e89c80aece000d"></a>

### `get_filter_baking_aabb_offset() → Vector3`

[navigation_mesh.cpp, строка 304](../source/scene/353e2531c9c587.html#f50)

Возвращает значение свойства `filter_baking_aabb_offset`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/resources/navigation_mesh.cpp](../source/scene/353e2531c9c587.html)
