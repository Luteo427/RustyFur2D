# GridMap

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Node3D](type-Node3D.md) → [Node](type-Node.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/gridmap/doc_classes/GridMap.xml)

Узел для 3D-карт на основе плиток.

GridMap позволяет интерактивно размещать меши на сетке. Он работает как в редакторе, так и через скрипты, что помогает создавать внутриигровые редакторы уровней.
GridMap использует [MeshLibrary](type-MeshLibrary.md), содержащую список тайлов. Каждый тайл — это меш с материалами плюс опциональные формы столкновений и навигации.
GridMap содержит коллекцию ячеек. Каждая ячейка сетки ссылается на тайл в [MeshLibrary](type-MeshLibrary.md). Все ячейки карты имеют одинаковые размеры.
Внутренне GridMap разделён на разреженную коллекцию октантов для эффективного рендеринга и обработки физики. Каждый октант имеет одинаковые размеры и может содержать несколько ячеек.
**Примечание:** GridMap не наследует от [VisualInstance3D](type-VisualInstance3D.md), поэтому не может быть скрыт или маскирован через `VisualInstance3D.layers`. Если свет не влияет на первый слой, весь GridMap не будет освещён этим источником света.

core · Создание экземпляра через ClassDB доступно

## Руководства

- [Using gridmaps](../manual/tutorials/3d/using_gridmaps.html)
- [3D Platformer Demo](https://godotengine.org/asset-library/asset/2748)
- [3D Kinematic Character Demo](https://godotengine.org/asset-library/asset/2739)

## Методы

<a id="entry-4a6242806daaea"></a>

### `clear() → void`

[grid_map.cpp, строка 1183](../source/modules/669c40765d0b8d.html#f57)

Очистить все ячейки.

<a id="entry-dd21bedef2e516"></a>

### `clear_baked_meshes() → void`

[grid_map.cpp, строка 1599](../source/modules/669c40765d0b8d.html#f76)

Очищает все запеченные сетки. См. `make_baked_meshes`.

<a id="entry-aedc59e2f15c14"></a>

### `get_bake_mesh_instance(idx: int) → RID`

[grid_map.cpp, строка 1705](../source/modules/669c40765d0b8d.html#f79)

Возвращает [RID](type-RID.md) запеченной сетки с заданным `idx`.

<a id="entry-63e520a0a05591"></a>

### `get_bake_meshes() → Array`

[grid_map.cpp, строка 1691](../source/modules/669c40765d0b8d.html#f78)

Возвращает массив ссылок [ArrayMesh](type-ArrayMesh.md) и [Transform3D](type-Transform3D.md) всех запекаемых сеток, существующих в текущем GridMap. Чётные индексы содержат [ArrayMesh](type-ArrayMesh.md), а нечётные — [Transform3D](type-Transform3D.md), которые всегда равны `Transform3D.IDENTITY`.
Этот метод использует выходные данные метода `make_baked_meshes`, который будет вызван с `gen_lightmap_uv` равным `true` и `lightmap_uv_texel_size` равным `0.1`, если он ещё не был вызван.

<a id="entry-2e720d084bc57b"></a>

### `get_basis_with_orthogonal_index(index: int) → Basis`

[grid_map.cpp, строка 542](../source/modules/669c40765d0b8d.html#f39)

Модификаторы `const`

Возвращает один из 24 возможных поворотов, которые лежат вдоль векторов (x,y,z), где каждый компонент равен -1, 0 или 1. Для получения дополнительных сведений обратитесь к исходному коду Godot.

<a id="entry-529b8e8a203770"></a>

### `get_cell_item(position: Vector3i) → int`

[grid_map.cpp, строка 473](../source/modules/669c40765d0b8d.html#f36)

Модификаторы `const`

Индекс элемента [MeshLibrary](type-MeshLibrary.md), расположенный в заданных координатах сетки. Если ячейка пуста, будет возвращена `INVALID_CELL_ITEM`.

<a id="entry-af5de4d1f75ea5"></a>

### `get_cell_item_basis(position: Vector3i) → Basis`

[grid_map.cpp, строка 532](../source/modules/669c40765d0b8d.html#f38)

Модификаторы `const`

Возвращает базис, задающий ориентацию указанной ячейке.

<a id="entry-b04f178feed92e"></a>

### `get_cell_item_orientation(position: Vector3i) → int`

[grid_map.cpp, строка 489](../source/modules/669c40765d0b8d.html#f37)

Модификаторы `const`

Ориентация ячейки в заданных координатах сетки. `-1` возвращается, если ячейка пуста.

<a id="entry-ad2771b99ac719"></a>

### `get_collision_layer_value(layer_number: int) → bool`

[grid_map.cpp, строка 195](../source/modules/669c40765d0b8d.html#f8)

Модификаторы `const`

Возвращает, включен ли указанный слой `collision_layer`, учитывая `layer_number` от 1 до 32.

<a id="entry-fdf8af2c3b5c0d"></a>

### `get_collision_mask_value(layer_number: int) → bool`

[grid_map.cpp, строка 243](../source/modules/669c40765d0b8d.html#f16)

Модификаторы `const`

Возвращает, включен ли указанный слой `collision_mask`, учитывая `layer_number` от 1 до 32.

<a id="entry-fe99905a67b82f"></a>

### `get_meshes() → Array`

[grid_map.cpp, строка 1556](../source/modules/669c40765d0b8d.html#f74)

Модификаторы `const`

Возвращает массив ссылок [Transform3D](type-Transform3D.md) и [Mesh](type-Mesh.md), соответствующих непустым ячейкам сетки. Преобразования задаются в локальном пространстве. Чётные индексы содержат [Transform3D](type-Transform3D.md), а нечётные — [Mesh](type-Mesh.md), относящиеся к [Transform3D](type-Transform3D.md) в индексе, предшествующем ему.

<a id="entry-a53dad11e5eb12"></a>

### `get_navigation_map() → RID`

[grid_map.cpp, строка 308](../source/modules/669c40765d0b8d.html#f22)

Модификаторы `const`

Возвращает [RID](type-RID.md) навигационной карты, которую этот узел GridMap использует для своих ячеек запеченных навигационных сеток.
Эта функция всегда возвращает набор карт на узле GridMap, а не карту на NavigationServer. Если карта изменяется напрямую с помощью API NavigationServer, узел GridMap не будет знать об изменении карты.

<a id="entry-6d4123a7c5b727"></a>

### `get_octant_coords_from_cell_coords(cell_coords: Vector3i) → Vector3i`

[grid_map.cpp, строка 1439](../source/modules/669c40765d0b8d.html#f69)

Модификаторы `const`

Возвращает координаты октанта [Vector3i](type-Vector3i.md), к которому принадлежит ячейка по адресу `cell_coords`.

<a id="entry-df263f24249761"></a>

### `get_octants_in_bounds(bounds: AABB) → Vector3i[]`

[grid_map.cpp, строка 1518](../source/modules/669c40765d0b8d.html#f72)

Модификаторы `const`

Возвращает массив координат октантов [Vector3i](type-Vector3i.md), находящихся внутри заданных `bounds`, включая октанты, в которых нет используемых ячеек.

<a id="entry-338df6c0d877e1"></a>

### `get_orthogonal_index_from_basis(basis: Basis) → int`

[grid_map.cpp, строка 548](../source/modules/669c40765d0b8d.html#f40)

Модификаторы `const`

Эта функция рассматривает дискретизацию вращений в 24 точки на единичной сфере, лежащих вдоль векторов (x,y,z), где каждый компонент равен -1, 0 или 1, и возвращает индекс (в диапазоне от 0 до 23) точки, наилучшим образом представляющей ориентацию объекта. Для получения дополнительных сведений обратитесь к исходному коду Godot.

<a id="entry-d1bc2758c74bd2"></a>

### `get_used_cells() → Vector3i[]`

[grid_map.cpp, строка 1345](../source/modules/669c40765d0b8d.html#f63)

Модификаторы `const`

Возвращает массив [Vector3](type-Vector3.md) с непустыми координатами ячеек на карте сетки.

<a id="entry-099454bb5ccb94"></a>

### `get_used_cells_by_item(item: int) → Vector3i[]`

[grid_map.cpp, строка 1357](../source/modules/669c40765d0b8d.html#f64)

Модификаторы `const`

Возвращает массив всех ячеек с заданным индексом элемента, указанным в `item`.

<a id="entry-aceab589e90e77"></a>

### `get_used_cells_in_octant(octant_coords: Vector3i) → Vector3i[]`

[grid_map.cpp, строка 1400](../source/modules/669c40765d0b8d.html#f67)

Модификаторы `const`

Возвращает массив объектов [Vector3i](type-Vector3i.md) с координатами непустых ячеек внутри октанта по адресу `octant_coords`.

<a id="entry-d6e769de631ae6"></a>

### `get_used_cells_in_octant_by_item(octant_coords: Vector3i, item: int) → Vector3i[]`

[grid_map.cpp, строка 1418](../source/modules/669c40765d0b8d.html#f68)

Модификаторы `const`

Возвращает массив объектов [Vector3i](type-Vector3i.md) с координатами ячеек внутри октанта в точке `octant_coords`, которые используют указанную ячейку `item`.

<a id="entry-d5250f88ee02fc"></a>

### `get_used_octants() → Vector3i[]`

[grid_map.cpp, строка 1369](../source/modules/669c40765d0b8d.html#f65)

Модификаторы `const`

Возвращает массив объектов [Vector3i](type-Vector3i.md) с координатами непустых октантов на карте сетки.

<a id="entry-febd7ce461ea48"></a>

### `get_used_octants_by_item(item: int) → Vector3i[]`

[grid_map.cpp, строка 1382](../source/modules/669c40765d0b8d.html#f66)

Модификаторы `const`

Возвращает массив объектов [Vector3i](type-Vector3i.md) с координатами октантов, использующих указанный `item` на карте сетки.

<a id="entry-9aaca2de981c24"></a>

### `get_used_octants_in_bounds(bounds: AABB) → Vector3i[]`

[grid_map.cpp, строка 1537](../source/modules/669c40765d0b8d.html#f73)

Модификаторы `const`

Возвращает массив [Vector3i](type-Vector3i.md) с координатами октантов непустых октантов, находящихся внутри локальных `bounds`.

<a id="entry-a76f8d91139638"></a>

### `local_to_map(local_position: Vector3) → Vector3i`

[grid_map.cpp, строка 600](../source/modules/669c40765d0b8d.html#f43)

Модификаторы `const`

Возвращает координаты карты ячейки, содержащей заданный `local_position`. Если `local_position` находится в глобальных координатах, рассмотрите возможность использования `Node3D.to_local` перед передачей его этому методу. См. также `map_to_local`.

<a id="entry-2e42714756f7fe"></a>

### `make_baked_meshes(gen_lightmap_uv: bool = false, lightmap_uv_texel_size: float = 0.1) → void`

[grid_map.cpp, строка 1609](../source/modules/669c40765d0b8d.html#f77)

Генерирует запечённую сетку, представляющую все сетки в назначенной [MeshLibrary](type-MeshLibrary.md) для использования с [LightmapGI](type-LightmapGI.md). Если `gen_lightmap_uv` имеет значение `true`, данные UV2 будут сгенерированы для каждой сетки, используемой в данный момент в [GridMap](type-GridMap.md). В противном случае запечённые карты освещения будут доступны только для сеток, у которых уже есть данные UV2. При генерации UV2 параметр `lightmap_uv_texel_size` управляет плотностью текселей для карт освещения, чем ниже значение, тем более детальные карты освещения получаются. `lightmap_uv_texel_size` игнорируется, если `gen_lightmap_uv` имеет значение `false`. См. также `get_bake_meshes`, который использует выходные данные этого метода.
**Примечание:** Вызов этого метода не приводит к запеканию карт освещения, поскольку запекание выполняется с помощью узла [LightmapGI](type-LightmapGI.md).

<a id="entry-1d6767789ed1bf"></a>

### `map_to_local(map_position: Vector3i) → Vector3`

[grid_map.cpp, строка 605](../source/modules/669c40765d0b8d.html#f44)

Модификаторы `const`

Возвращает позицию ячейки сетки в локальном координатном пространстве GridMap. Чтобы преобразовать возвращаемое значение в глобальные координаты, используйте `Node3D.to_global`. См. также `local_to_map`.

<a id="entry-cf11d386857320"></a>

### `resource_changed(resource: Resource) → void`

[grid_map.cpp, строка 1189](../source/modules/669c40765d0b8d.html#f58)

Этот метод ничего не даёт.

**deprecated** Вместо этого используйте `Resource.changed`.

<a id="entry-0d42138ee9b6d9"></a>

### `set_cell_item(position: Vector3i, item: int, orientation: int = 0) → void`

[grid_map.cpp, строка 383](../source/modules/669c40765d0b8d.html#f35)

Устанавливает индекс сетки для ячейки, на которую ссылаются ее координаты сетки.
Отрицательный индекс элемента, такой как `INVALID_CELL_ITEM`, очистит ячейку.
При желании можно передать ориентацию элемента. Для допустимых значений ориентации см. `get_orthogonal_index_from_basis`.

<a id="entry-7649d7348af315"></a>

### `set_collision_layer_value(layer_number: int, value: bool) → void`

[grid_map.cpp, строка 183](../source/modules/669c40765d0b8d.html#f7)

На основе `value` включает или отключает указанный слой в `collision_layer`, учитывая `layer_number` от 1 до 32.

<a id="entry-d679c230eb003a"></a>

### `set_collision_mask_value(layer_number: int, value: bool) → void`

[grid_map.cpp, строка 201](../source/modules/669c40765d0b8d.html#f9)

На основе `value` включает или отключает указанный слой в `collision_mask` при заданном `layer_number` от 1 до 32.

<a id="entry-70fdbfc03473fb"></a>

### `set_navigation_map(navigation_map: RID) → void`

[grid_map.cpp, строка 296](../source/modules/669c40765d0b8d.html#f21)

Устанавливает [RID](type-RID.md) навигационной карты, которую этот узел GridMap должен использовать для своих запеченных ячеек навигационных сеток.

## Свойства

<a id="entry-86b84a06fef312"></a>

### `bake_navigation`

Тип `bool` · Запись `set_bake_navigation` · Чтение `is_baking_navigation` · По умолчанию `false`

Если `true`, этот GridMap создает навигационную область для каждой ячейки, которая использует элемент `mesh_library` с навигационной сеткой. Созданная навигационная область будет использовать битовую маску навигационных слоев, назначенную элементу [MeshLibrary](type-MeshLibrary.md).

<a id="entry-0f196be14e4a1b"></a>

### `cell_center_x`

Тип `bool` · Запись `set_center_x` · Чтение `get_center_x` · По умолчанию `true`

Если `true`, элементы сетки центрируются по оси X.

<a id="entry-319832b9fe241a"></a>

### `cell_center_y`

Тип `bool` · Запись `set_center_y` · Чтение `get_center_y` · По умолчанию `true`

Если `true`, элементы сетки центрируются по оси Y.

<a id="entry-b61f17246e22b5"></a>

### `cell_center_z`

Тип `bool` · Запись `set_center_z` · Чтение `get_center_z` · По умолчанию `true`

Если `true`, элементы сетки центрируются по оси Z.

<a id="entry-3b25c7b22a4708"></a>

### `cell_octant_size`

Тип `int` · Запись `set_octant_size` · Чтение `get_octant_size` · По умолчанию `8`

Размер каждого октанта измеряется в количестве ячеек. Это относится ко всем трем осям.

<a id="entry-90efba7752cd73"></a>

### `cell_scale`

Тип `float` · Запись `set_cell_scale` · Чтение `get_cell_scale` · По умолчанию `1.0`

Масштаб элементов ячеек.
Это не влияет на размер самих ячеек сетки, а только на элементы в них. Это можно использовать, чтобы элементы ячеек перекрывали своих соседей.

<a id="entry-612749fadbd38d"></a>

### `cell_size`

Тип `Vector3` · Запись `set_cell_size` · Чтение `get_cell_size` · По умолчанию `Vector3(2, 2, 2)`

Размеры ячеек сетки.
Это не влияет на размер ячеек. См. `cell_scale`.

<a id="entry-21af4aaa5736c1"></a>

### `collision_layer`

Тип `int` · Запись `set_collision_layer` · Чтение `get_collision_layer` · По умолчанию `1`

Физические слои, в которых находится этот GridMap.
GridMaps действуют как статические тела, то есть на них не влияет гравитация или другие силы. Они влияют только на другие физические тела, которые сталкиваются с ними.

<a id="entry-ff21bb380e3399"></a>

### `collision_mask`

Тип `int` · Запись `set_collision_mask` · Чтение `get_collision_mask` · По умолчанию `1`

Физические слои, в которых этот GridMap обнаруживает столкновения. Для получения дополнительной информации см. [Слои и маски столкновений](../manual/tutorials/physics/physics_introduction.html#collision-layers-and-masks) в документации.

<a id="entry-f1b78471c15461"></a>

### `collision_priority`

Тип `float` · Запись `set_collision_priority` · Чтение `get_collision_priority` · По умолчанию `1.0`

Приоритет, используемый для решения столкновений при возникновении проникновения. Чем выше приоритет, тем ниже будет проникновение в объект. Это может быть использовано, например, для предотвращения прорыва игрока через границы уровня.

<a id="entry-a59dc05eb64848"></a>

### `collision_visibility_mode`

Тип `int` · Запись `set_collision_visibility_mode` · Чтение `get_collision_visibility_mode` · Перечисление `GridMap.DebugVisibilityMode` · По умолчанию `0`

Отображать или скрывать формы столкновений [GridMap](type-GridMap.md). Если установлено значение `DEBUG_VISIBILITY_MODE_DEFAULT`, это зависит от настроек отладки отображения столкновений.

<a id="entry-b77dececc8596d"></a>

### `mesh_library`

Тип `MeshLibrary` · Запись `set_mesh_library` · Чтение `get_mesh_library`

Присвоенный [MeshLibrary](type-MeshLibrary.md).

<a id="entry-f3636fc60c29f1"></a>

### `physics_material`

Тип `PhysicsMaterial` · Запись `set_physics_material` · Чтение `get_physics_material`

Переопределяет физические свойства трения и отскока по умолчанию для всего [GridMap](type-GridMap.md).

## Сигналы

<a id="entry-5efb1b6eab196a"></a>

### `cell_size_changed(cell_size: Vector3)`

Вызывается при изменении `cell_size`.

<a id="entry-a888c4baed88ac"></a>

### `changed()`

Вызывается при изменении [MeshLibrary](type-MeshLibrary.md) данной GridMap.

## Константы и перечисления

<a id="entry-a331b64898fd40"></a>

### `INVALID_CELL_ITEM`

Значение `-1`

Недопустимый элемент ячейки, который можно использовать в `set_cell_item` для очистки ячеек (или представлять пустую ячейку в `get_cell_item`).

<a id="entry-7d28b6dbb4091d"></a>

### `DEBUG_VISIBILITY_MODE_DEFAULT`

Значение `0` · Перечисление `DebugVisibilityMode`

Скройте отладочные фигуры столкновений в редакторе и используйте настройки отладки, чтобы определить их видимость в игре (например, `SceneTree.debug_collisions_hint` или `SceneTree.debug_navigation_hint`).

<a id="entry-b193d7f5fea7ad"></a>

### `DEBUG_VISIBILITY_MODE_FORCE_SHOW`

Значение `1` · Перечисление `DebugVisibilityMode`

Всегда отображать отладочные фигуры столкновений.

<a id="entry-0b27e578fa4bfc"></a>

### `DEBUG_VISIBILITY_MODE_FORCE_HIDE`

Значение `2` · Перечисление `DebugVisibilityMode`

Всегда скрывать отладочные фигуры, отображающие столкновения.

## Дополнительные методы в дампе Windows

<a id="entry-78bc4c93ff9a42"></a>

### `set_collision_layer(layer: int) → void`

[grid_map.cpp, строка 165](../source/modules/669c40765d0b8d.html#f3)

Записывает значение свойства `collision_layer`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-62cc84f405b740"></a>

### `get_collision_layer() → int`

[grid_map.cpp, строка 170](../source/modules/669c40765d0b8d.html#f4)

Возвращает значение свойства `collision_layer`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-50deeaf2deeb85"></a>

### `set_collision_mask(mask: int) → void`

[grid_map.cpp, строка 174](../source/modules/669c40765d0b8d.html#f5)

Записывает значение свойства `collision_mask`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-878622bdfe09f1"></a>

### `get_collision_mask() → int`

[grid_map.cpp, строка 179](../source/modules/669c40765d0b8d.html#f6)

Возвращает значение свойства `collision_mask`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-0de284fe209dff"></a>

### `set_collision_priority(priority: float) → void`

[grid_map.cpp, строка 213](../source/modules/669c40765d0b8d.html#f10)

Записывает значение свойства `collision_priority`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-a001a2604c51e4"></a>

### `get_collision_priority() → float`

[grid_map.cpp, строка 218](../source/modules/669c40765d0b8d.html#f11)

Возвращает значение свойства `collision_priority`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-d0997802ede488"></a>

### `set_collision_visibility_mode(visibility_mode: enum::GridMap.DebugVisibilityMode) → void`

[grid_map.cpp, строка 222](../source/modules/669c40765d0b8d.html#f12)

Записывает значение свойства `collision_visibility_mode`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-72217f14e19a7e"></a>

### `get_collision_visibility_mode() → enum::GridMap.DebugVisibilityMode`

[grid_map.cpp, строка 230](../source/modules/669c40765d0b8d.html#f13)

Возвращает значение свойства `collision_visibility_mode`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-8b1f5f8e24a685"></a>

### `set_physics_material(material: PhysicsMaterial) → void`

[grid_map.cpp, строка 234](../source/modules/669c40765d0b8d.html#f14)

Записывает значение свойства `physics_material`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-7db3b5c033566e"></a>

### `get_physics_material() → PhysicsMaterial`

[grid_map.cpp, строка 239](../source/modules/669c40765d0b8d.html#f15)

Возвращает значение свойства `physics_material`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-1ff3b9962389f3"></a>

### `set_bake_navigation(bake_navigation: bool) → void`

[grid_map.cpp, строка 286](../source/modules/669c40765d0b8d.html#f19)

Записывает значение свойства `bake_navigation`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-75f059aae2d0a3"></a>

### `is_baking_navigation() → bool`

[grid_map.cpp, строка 291](../source/modules/669c40765d0b8d.html#f20)

Возвращает значение свойства `bake_navigation`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-12d698c3da96c3"></a>

### `set_mesh_library(mesh_library: MeshLibrary) → void`

[grid_map.cpp, строка 318](../source/modules/669c40765d0b8d.html#f23)

Записывает значение свойства `mesh_library`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-ba00d74edbba90"></a>

### `get_mesh_library() → MeshLibrary`

[grid_map.cpp, строка 331](../source/modules/669c40765d0b8d.html#f24)

Возвращает значение свойства `mesh_library`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-7b7801cd60bedb"></a>

### `set_cell_size(size: Vector3) → void`

[grid_map.cpp, строка 335](../source/modules/669c40765d0b8d.html#f25)

Записывает значение свойства `cell_size`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-4bd3c1f8dddb1f"></a>

### `get_cell_size() → Vector3`

[grid_map.cpp, строка 342](../source/modules/669c40765d0b8d.html#f26)

Возвращает значение свойства `cell_size`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-20f46ebf15785b"></a>

### `set_cell_scale(scale: float) → void`

[grid_map.cpp, строка 1336](../source/modules/669c40765d0b8d.html#f61)

Записывает значение свойства `cell_scale`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-5da7ae26d46d33"></a>

### `get_cell_scale() → float`

[grid_map.cpp, строка 1341](../source/modules/669c40765d0b8d.html#f62)

Возвращает значение свойства `cell_scale`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-1586b8e897c148"></a>

### `set_octant_size(size: int) → void`

[grid_map.cpp, строка 346](../source/modules/669c40765d0b8d.html#f27)

Записывает значение свойства `cell_octant_size`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-3f82477bc60ab8"></a>

### `get_octant_size() → int`

[grid_map.cpp, строка 352](../source/modules/669c40765d0b8d.html#f28)

Возвращает значение свойства `cell_octant_size`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-8782ea1fac10a0"></a>

### `set_center_x(enable: bool) → void`

[grid_map.cpp, строка 356](../source/modules/669c40765d0b8d.html#f29)

Записывает значение свойства `cell_center_x`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-443266599d0025"></a>

### `get_center_x() → bool`

[grid_map.cpp, строка 361](../source/modules/669c40765d0b8d.html#f30)

Возвращает значение свойства `cell_center_x`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-559623d1e02c03"></a>

### `set_center_y(enable: bool) → void`

[grid_map.cpp, строка 365](../source/modules/669c40765d0b8d.html#f31)

Записывает значение свойства `cell_center_y`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-174a05ae35b98b"></a>

### `get_center_y() → bool`

[grid_map.cpp, строка 370](../source/modules/669c40765d0b8d.html#f32)

Возвращает значение свойства `cell_center_y`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-3c94f6b42f060f"></a>

### `set_center_z(enable: bool) → void`

[grid_map.cpp, строка 374](../source/modules/669c40765d0b8d.html#f33)

Записывает значение свойства `cell_center_z`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-8545c2a457a2f8"></a>

### `get_center_z() → bool`

[grid_map.cpp, строка 379](../source/modules/669c40765d0b8d.html#f34)

Возвращает значение свойства `cell_center_z`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [modules/gridmap/grid_map.cpp](../source/modules/669c40765d0b8d.html)
- [modules/gridmap/grid_map.h](../source/modules/f737c8e979e3e6.html)
