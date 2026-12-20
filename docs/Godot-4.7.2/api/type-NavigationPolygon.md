# NavigationPolygon

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/NavigationPolygon.xml)

Двумерная навигационная сетка, описывающая проходимую поверхность для поиска пути.

Навигационную сетку можно создать либо путем запекания с помощью [NavigationServer2D](type-NavigationServer2D.md), либо путем добавления вершин и массивов индексов выпуклых полигонов вручную.
Для запекания навигационной сетки необходимо добавить как минимум один контур, определяющий внешние границы запекаемой области.



```gdscript
var new_navigation_mesh = NavigationPolygon.new()
var bounding_outline = PackedVector2Array([Vector2(0, 0), Vector2(0, 50), Vector2(50, 50), Vector2(50, 0)])
new_navigation_mesh.add_outline(bounding_outline)
NavigationServer2D.bake_from_source_geometry_data(new_navigation_mesh, NavigationMeshSourceGeometryData2D.new());
$NavigationRegion2D.navigation_polygon = new_navigation_mesh
```




```csharp
var newNavigationMesh = new NavigationPolygon();
Vector2[] boundingOutline = [new Vector2(0, 0), new Vector2(0, 50), new Vector2(50, 50), new Vector2(50, 0)];
newNavigationMesh.AddOutline(boundingOutline);
NavigationServer2D.BakeFromSourceGeometryData(newNavigationMesh, new NavigationMeshSourceGeometryData2D());
GetNode<NavigationRegion2D>("NavigationRegion2D").NavigationPolygon = newNavigationMesh;
```



Добавление вершин и индексов полигонов вручную.



```gdscript
var new_navigation_mesh = NavigationPolygon.new()
var new_vertices = PackedVector2Array([Vector2(0, 0), Vector2(0, 50), Vector2(50, 50), Vector2(50, 0)])
new_navigation_mesh.vertices = new_vertices
var new_polygon_indices = PackedInt32Array([0, 1, 2, 3])
new_navigation_mesh.add_polygon(new_polygon_indices)
$NavigationRegion2D.navigation_polygon = new_navigation_mesh
```




```csharp
var newNavigationMesh = new NavigationPolygon();
Vector2[] newVertices = [new Vector2(0, 0), new Vector2(0, 50), new Vector2(50, 50), new Vector2(50, 0)];
newNavigationMesh.Vertices = newVertices;
int[] newPolygonIndices = [0, 1, 2, 3];
newNavigationMesh.AddPolygon(newPolygonIndices);
GetNode<NavigationRegion2D>("NavigationRegion2D").NavigationPolygon = newNavigationMesh;
```

**experimental** 

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Руководства

- [Using NavigationMeshes](../manual/tutorials/navigation/navigation_using_navigationmeshes.html)
- [Navigation Polygon 2D Demo](https://godotengine.org/asset-library/asset/2722)

## Методы

<a id="entry-8ec9f138450950"></a>

### `add_outline(outline: PackedVector2Array) → void`

[navigation_polygon.cpp, строка 276](../source/scene/6c76bb84a7d199.html#f23)

Добавляет [PackedVector2Array](type-PackedVector2Array.md), содержащий вершины контура, к внутреннему массиву, содержащему все контуры.

<a id="entry-1343c0fb425c26"></a>

### `add_outline_at_index(outline: PackedVector2Array, index: int) → void`

[navigation_polygon.cpp, строка 151](../source/scene/6c76bb84a7d199.html#f9)

Добавляет [PackedVector2Array](type-PackedVector2Array.md), содержащий вершины контура, во внутренний массив, содержащий все контуры в фиксированной позиции.

<a id="entry-8ddadb8679d9fb"></a>

### `add_polygon(polygon: PackedInt32Array) → void`

[navigation_polygon.cpp, строка 142](../source/scene/6c76bb84a7d199.html#f8)

Добавляет полигон, используя индексы вершин, которые вы получаете при вызове `get_vertices`.

<a id="entry-4a6242806daaea"></a>

### `clear() → void`

[navigation_polygon.cpp, строка 177](../source/scene/6c76bb84a7d199.html#f13)

Очищает внутренние массивы вершин и индексов полигонов.

<a id="entry-a92b84d8d926cd"></a>

### `clear_outlines() → void`

[navigation_polygon.cpp, строка 307](../source/scene/6c76bb84a7d199.html#f28)

Очищает массив контуров, но не очищает вершины и полигоны, созданные ими.

<a id="entry-d9cecd39d3a2c3"></a>

### `clear_polygons() → void`

[navigation_polygon.cpp, строка 168](../source/scene/6c76bb84a7d199.html#f12)

Очищает массив полигонов, но не очищает массив контуров и вершин.

<a id="entry-a3d41bce13e561"></a>

### `get_navigation_mesh() → NavigationMesh`

[navigation_polygon.cpp, строка 222](../source/scene/6c76bb84a7d199.html#f18)

Возвращает [NavigationMesh](type-NavigationMesh.md), полученную из этого навигационного полигона. Эту навигационную сетку можно использовать для обновления навигационной сетки региона напрямую с помощью API `NavigationServer3D.region_set_navigation_mesh`.

<a id="entry-c49bbc0b7ddf4d"></a>

### `get_outline(idx: int) → PackedVector2Array`

[navigation_polygon.cpp, строка 301](../source/scene/6c76bb84a7d199.html#f27)

Модификаторы `const`

Возвращает [PackedVector2Array](type-PackedVector2Array.md), содержащий вершины контура, созданного в редакторе или с помощью скрипта.

<a id="entry-386b5c6458ef65"></a>

### `get_outline_count() → int`

[navigation_polygon.cpp, строка 282](../source/scene/6c76bb84a7d199.html#f24)

Модификаторы `const`

Возвращает количество контуров, созданных в редакторе или скриптом.

<a id="entry-8dfd5ac098f144"></a>

### `get_parsed_collision_mask_value(layer_number: int) → bool`

[navigation_polygon.cpp, строка 476](../source/scene/6c76bb84a7d199.html#f41)

Модификаторы `const`

Возвращает, включен ли указанный слой `parsed_collision_mask`, учитывая `layer_number` от 1 до 32.

<a id="entry-cbb9abb29478ec"></a>

### `get_polygon(idx: int) → PackedInt32Array`

[navigation_polygon.cpp, строка 162](../source/scene/6c76bb84a7d199.html#f11)

Возвращает [PackedInt32Array](type-PackedInt32Array.md), содержащий индексы вершин созданного полигона.

<a id="entry-c7e3840d1fb83b"></a>

### `get_polygon_count() → int`

[navigation_polygon.cpp, строка 157](../source/scene/6c76bb84a7d199.html#f10)

Модификаторы `const`

Возвращает количество всех полигонов.

<a id="entry-529ab3f554750e"></a>

### `get_vertices() → PackedVector2Array`

[navigation_polygon.cpp, строка 94](../source/scene/6c76bb84a7d199.html#f3)

Модификаторы `const`

Возвращает [PackedVector2Array](type-PackedVector2Array.md), содержащий все вершины, используемые для создания полигонов.

<a id="entry-9e82f86259d470"></a>

### `make_polygons_from_outlines() → void`

[navigation_polygon.cpp, строка 314](../source/scene/6c76bb84a7d199.html#f29)

Создает полигоны из контуров, добавленных в редакторе или с помощью скрипта.

**deprecated** Вместо этого используйте `NavigationServer2D.parse_source_geometry_data` и `NavigationServer2D.bake_from_source_geometry_data`.

<a id="entry-cf52869dadd1b8"></a>

### `remove_outline(idx: int) → void`

[navigation_polygon.cpp, строка 294](../source/scene/6c76bb84a7d199.html#f26)

Удаляет контур, созданный в редакторе или скриптом. Для обновления полигонов необходимо вызвать `make_polygons_from_outlines`.

<a id="entry-4200cb637f87b2"></a>

### `set_outline(idx: int, outline: PackedVector2Array) → void`

[navigation_polygon.cpp, строка 287](../source/scene/6c76bb84a7d199.html#f25)

Изменяет контур, созданный в редакторе или скриптом. Для обновления полигонов необходимо вызвать `make_polygons_from_outlines`.

<a id="entry-590330501d78c9"></a>

### `set_parsed_collision_mask_value(layer_number: int, value: bool) → void`

[navigation_polygon.cpp, строка 464](../source/scene/6c76bb84a7d199.html#f40)

На основе `value` включает или отключает указанный слой в `parsed_collision_mask` при заданном `layer_number` от 1 до 32.

<a id="entry-712689d4163433"></a>

### `set_vertices(vertices: PackedVector2Array) → void`

[navigation_polygon.cpp, строка 84](../source/scene/6c76bb84a7d199.html#f2)

Задает вершины, которые затем можно индексировать для создания полигонов с помощью метода `add_polygon`.

## Свойства

<a id="entry-a7ef5f60dd5430"></a>

### `agent_radius`

Тип `float` · Запись `set_agent_radius` · Чтение `get_agent_radius` · По умолчанию `10.0`

Расстояние, на которое будет размываться/сжиматься поверхность, доступная для проходимости, при запекании навигационной сетки.
**Примечание:** Радиус должен быть равен или больше `0.0`. Если радиус равен `0.0`, исправить недопустимые наложения контуров и другие ошибки точности в процессе запекания будет невозможно. В результате некоторые препятствия могут быть некорректно исключены из финальной навигационной сетки или могут привести к удалению полигонов навигационной сетки.

<a id="entry-81a6a350d65c8a"></a>

### `baking_rect`

Тип `Rect2` · Запись `set_baking_rect` · Чтение `get_baking_rect` · По умолчанию `Rect2(0, 0, 0, 0)`

Если запекание [Rect2](type-Rect2.md) имеет область, запекание навигационной сетки будет ограничено ее охватывающей областью.

<a id="entry-a275cd5e934bda"></a>

### `baking_rect_offset`

Тип `Vector2` · Запись `set_baking_rect_offset` · Чтение `get_baking_rect_offset` · По умолчанию `Vector2(0, 0)`

Смещение позиции, примененное к `baking_rect` [Rect2](type-Rect2.md).

<a id="entry-603ef4ad378c62"></a>

### `border_size`

Тип `float` · Запись `set_border_size` · Чтение `get_border_size` · По умолчанию `0.0`

Размер ненавигируемой границы вокруг ограничивающей области запекания, определяемой `baking_rect` [Rect2](type-Rect2.md).
В сочетании с `baking_rect` размер границы может использоваться для запекания навигационных сеток, выровненных по тайлам, без уменьшения краев тайлов на `agent_radius`.

<a id="entry-612749fadbd38d"></a>

### `cell_size`

Тип `float` · Запись `set_cell_size` · Чтение `get_cell_size` · По умолчанию `1.0`

Размер ячейки, используемый для растеризации вершин навигационной сетки. Должен совпадать с размером ячейки на навигационной карте.

<a id="entry-38daabd4924d04"></a>

### `parsed_collision_mask`

Тип `int` · Запись `set_parsed_collision_mask` · Чтение `get_parsed_collision_mask` · По умолчанию `4294967295`

Физические слои для сканирования на предмет статических коллайдеров.
Используется только когда `parsed_geometry_type` равен `PARSED_GEOMETRY_STATIC_COLLIDERS` или `PARSED_GEOMETRY_BOTH`.

<a id="entry-d4a9c0846863b4"></a>

### `parsed_geometry_type`

Тип `int` · Запись `set_parsed_geometry_type` · Чтение `get_parsed_geometry_type` · Перечисление `NavigationPolygon.ParsedGeometryType` · По умолчанию `2`

Определяет, какой тип узлов будет анализироваться как геометрия.

<a id="entry-79b31d5a558e8e"></a>

### `sample_partition_type`

Тип `int` · Запись `set_sample_partition_type` · Чтение `get_sample_partition_type` · Перечисление `NavigationPolygon.SamplePartitionType` · По умолчанию `0`

Алгоритм разбиения для создания полигонов навигационной сетки.

<a id="entry-70e2a738696727"></a>

### `source_geometry_group_name`

Тип `StringName` · Запись `set_source_geometry_group_name` · Чтение `get_source_geometry_group_name` · По умолчанию `&"navigation_polygon_source_geometry_group"`

Имя группы узлов, которые следует проанализировать для запекания исходной геометрии.
Используется только когда `source_geometry_mode` — `SOURCE_GEOMETRY_GROUPS_WITH_CHILDREN` или `SOURCE_GEOMETRY_GROUPS_EXPLICIT`.

<a id="entry-4928103e0234db"></a>

### `source_geometry_mode`

Тип `int` · Запись `set_source_geometry_mode` · Чтение `get_source_geometry_mode` · Перечисление `NavigationPolygon.SourceGeometryMode` · По умолчанию `0`

Источник геометрии, используемой при выпечке.

## Константы и перечисления

<a id="entry-1fdf8cc4405145"></a>

### `SAMPLE_PARTITION_CONVEX_PARTITION`

Значение `0` · Перечисление `SamplePartitionType`

Выпуклое разбиение, в результате которого получается навигационная сетка с выпуклыми многоугольниками.

<a id="entry-e98b4c967d1a97"></a>

### `SAMPLE_PARTITION_TRIANGULATE`

Значение `1` · Перечисление `SamplePartitionType`

Триангуляционное разбиение, в результате которого получается навигационная сетка с треугольными многоугольниками.

<a id="entry-6552ba35ced8bf"></a>

### `SAMPLE_PARTITION_MAX`

Значение `2` · Перечисление `SamplePartitionType`

Представляет размер перечисления `SamplePartitionType`.

<a id="entry-ad523fad44c0ba"></a>

### `PARSED_GEOMETRY_MESH_INSTANCES`

Значение `0` · Перечисление `ParsedGeometryType`

Анализирует экземпляры сетки как геометрию препятствия. Сюда входят узлы [Polygon2D](type-Polygon2D.md), [MeshInstance2D](type-MeshInstance2D.md), [MultiMeshInstance2D](type-MultiMeshInstance2D.md) и [TileMap](type-TileMap.md).
Сетки анализируются только тогда, когда они используют формат поверхности 2D вершин.

<a id="entry-b07c6ac5ad401b"></a>

### `PARSED_GEOMETRY_STATIC_COLLIDERS`

Значение `1` · Перечисление `ParsedGeometryType`

Анализирует коллайдеры [StaticBody2D](type-StaticBody2D.md) и [TileMap](type-TileMap.md) как геометрию препятствия. Коллайдер должен находиться в любом из слоев, указанных `parsed_collision_mask`.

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

Сканирует узлы в группе и их дочерние узлы рекурсивно на предмет геометрии. Группа указывается `source_geometry_group_name`.

<a id="entry-1adcca783e1e4a"></a>

### `SOURCE_GEOMETRY_GROUPS_EXPLICIT`

Значение `2` · Перечисление `SourceGeometryMode`

Использует узлы в группе для геометрии. Группа указывается `source_geometry_group_name`.

<a id="entry-379ae8586eac8a"></a>

### `SOURCE_GEOMETRY_MAX`

Значение `3` · Перечисление `SourceGeometryMode`

Представляет размер перечисления `SourceGeometryMode`.

## Дополнительные методы в дампе Windows

<a id="entry-6d0c9c417ec6ce"></a>

### `set_cell_size(cell_size: float) → void`

[navigation_polygon.cpp, строка 419](../source/scene/6c76bb84a7d199.html#f30)

Записывает значение свойства `cell_size`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-296ac5ca418e87"></a>

### `get_cell_size() → float`

[navigation_polygon.cpp, строка 424](../source/scene/6c76bb84a7d199.html#f31)

Возвращает значение свойства `cell_size`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-9b72cbd7e396cc"></a>

### `set_border_size(border_size: float) → void`

[navigation_polygon.cpp, строка 428](../source/scene/6c76bb84a7d199.html#f32)

Записывает значение свойства `border_size`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-6d55aee1dd5717"></a>

### `get_border_size() → float`

[navigation_polygon.cpp, строка 433](../source/scene/6c76bb84a7d199.html#f33)

Возвращает значение свойства `border_size`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-b1c3a142bcb285"></a>

### `set_sample_partition_type(sample_partition_type: enum::NavigationPolygon.SamplePartitionType) → void`

[navigation_polygon.cpp, строка 437](../source/scene/6c76bb84a7d199.html#f34)

Записывает значение свойства `sample_partition_type`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-5dd10d525275c3"></a>

### `get_sample_partition_type() → enum::NavigationPolygon.SamplePartitionType`

[navigation_polygon.cpp, строка 442](../source/scene/6c76bb84a7d199.html#f35)

Возвращает значение свойства `sample_partition_type`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-99f32a2783e045"></a>

### `set_parsed_geometry_type(geometry_type: enum::NavigationPolygon.ParsedGeometryType) → void`

[navigation_polygon.cpp, строка 446](../source/scene/6c76bb84a7d199.html#f36)

Записывает значение свойства `parsed_geometry_type`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-816bfbd03c7f72"></a>

### `get_parsed_geometry_type() → enum::NavigationPolygon.ParsedGeometryType`

[navigation_polygon.cpp, строка 452](../source/scene/6c76bb84a7d199.html#f37)

Возвращает значение свойства `parsed_geometry_type`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-850f628d325708"></a>

### `set_parsed_collision_mask(mask: int) → void`

[navigation_polygon.cpp, строка 456](../source/scene/6c76bb84a7d199.html#f38)

Записывает значение свойства `parsed_collision_mask`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-f9ac135b494d91"></a>

### `get_parsed_collision_mask() → int`

[navigation_polygon.cpp, строка 460](../source/scene/6c76bb84a7d199.html#f39)

Возвращает значение свойства `parsed_collision_mask`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-d54cf74515047e"></a>

### `set_source_geometry_mode(geometry_mode: enum::NavigationPolygon.SourceGeometryMode) → void`

[navigation_polygon.cpp, строка 482](../source/scene/6c76bb84a7d199.html#f42)

Записывает значение свойства `source_geometry_mode`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-93e52f5e5a4e85"></a>

### `get_source_geometry_mode() → enum::NavigationPolygon.SourceGeometryMode`

[navigation_polygon.cpp, строка 488](../source/scene/6c76bb84a7d199.html#f43)

Возвращает значение свойства `source_geometry_mode`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-a71cf554016b28"></a>

### `set_source_geometry_group_name(group_name: StringName) → void`

[navigation_polygon.cpp, строка 492](../source/scene/6c76bb84a7d199.html#f44)

Записывает значение свойства `source_geometry_group_name`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-b8c113b77658dc"></a>

### `get_source_geometry_group_name() → StringName`

[navigation_polygon.cpp, строка 496](../source/scene/6c76bb84a7d199.html#f45)

Возвращает значение свойства `source_geometry_group_name`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-f0c82ba9602e12"></a>

### `set_agent_radius(agent_radius: float) → void`

[navigation_polygon.cpp, строка 500](../source/scene/6c76bb84a7d199.html#f46)

Записывает значение свойства `agent_radius`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-d22dd04e430e13"></a>

### `get_agent_radius() → float`

[navigation_polygon.cpp, строка 505](../source/scene/6c76bb84a7d199.html#f47)

Возвращает значение свойства `agent_radius`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-06d622a41fd8a3"></a>

### `set_baking_rect(rect: Rect2) → void`

[navigation_polygon.cpp, строка 509](../source/scene/6c76bb84a7d199.html#f48)

Записывает значение свойства `baking_rect`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-85ed0df25f30dc"></a>

### `get_baking_rect() → Rect2`

[navigation_polygon.cpp, строка 514](../source/scene/6c76bb84a7d199.html#f49)

Возвращает значение свойства `baking_rect`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-4228a832c3e149"></a>

### `set_baking_rect_offset(rect_offset: Vector2) → void`

[navigation_polygon.cpp, строка 518](../source/scene/6c76bb84a7d199.html#f50)

Записывает значение свойства `baking_rect_offset`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-f3a8baec7e93c1"></a>

### `get_baking_rect_offset() → Vector2`

[navigation_polygon.cpp, строка 523](../source/scene/6c76bb84a7d199.html#f51)

Возвращает значение свойства `baking_rect_offset`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/resources/2d/navigation_polygon.cpp](../source/scene/6c76bb84a7d199.html)
