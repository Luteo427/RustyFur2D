# TileMapLayer

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Node2D](type-Node2D.md) → [CanvasItem](type-CanvasItem.md) → [Node](type-Node.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/TileMapLayer.xml)

Узел для 2D-карт на основе плиток.

Узел для 2D-карт на основе тайлов. [TileMapLayer](type-TileMapLayer.md) использует [TileSet](type-TileSet.md), содержащий список плиток, которые используются для создания карт на основе сетки. В отличие от узла [TileMap](type-TileMap.md), который устарел, [TileMapLayer](type-TileMapLayer.md) имеет только один слой плиток. Вы можете использовать несколько [TileMapLayer](type-TileMapLayer.md) для достижения того же результата, что и узел [TileMap](type-TileMap.md).
Из соображений производительности все обновления TileMap группируются в конце кадра. Это означает, что тайлы сцены из [TileSetScenesCollectionSource](type-TileSetScenesCollectionSource.md) инициализируются после своего родительского элемента. Они ставятся в очередь только внутри дерева сцены.
Чтобы принудительно выполнить обновление раньше, вызовите `update_internals`.
**Примечание:** Для повышения производительности и совместимости координаты, сериализуемые [TileMapLayer](type-TileMapLayer.md), ограничены 16-битными знаковыми целыми числами, то есть диапазон координат X и Y составляет от `-32768` до `32767`. При сохранении данных, тайлы, выходящие за этот диапазон, переносятся.

core · Создание экземпляра через ClassDB доступно

## Руководства

- [Using Tilemaps](../manual/tutorials/2d/using_tilemaps.html)
- [2D Platformer Demo](https://godotengine.org/asset-library/asset/2727)
- [2D Isometric Demo](https://godotengine.org/asset-library/asset/2718)
- [2D Hexagonal Demo](https://godotengine.org/asset-library/asset/2717)
- [2D Grid-based Navigation with AStarGrid2D Demo](https://godotengine.org/asset-library/asset/2723)
- [2D Role Playing Game (RPG) Demo](https://godotengine.org/asset-library/asset/2729)
- [2D Kinematic Character Demo](https://godotengine.org/asset-library/asset/2719)
- [2D Dynamic TileMap Layers Demo](https://godotengine.org/asset-library/asset/2713)

## Методы

<a id="entry-c3bd2c6eeb2432"></a>

### `_tile_data_runtime_update(coords: Vector2i, tile_data: TileData) → void`

Модификаторы `virtual`

Вызывается с объектом [TileData](type-TileData.md), который будет использоваться внутри [TileMapLayer](type-TileMapLayer.md), что позволяет изменять его во время выполнения.
Этот метод вызывается только в том случае, если реализован `_use_tile_data_runtime_update` и возвращает `true` для заданного тайла `coords`.
**Предупреждение:** Подресурсы объекта `tile_data` такие же, как в TileSet. Их изменение может повлиять на весь TileSet. Вместо этого обязательно дублируйте эти ресурсы.
**Примечание:** Если свойства объекта `tile_data` должны со временем измениться, используйте `notify_runtime_tile_data_update`, чтобы уведомить [TileMapLayer](type-TileMapLayer.md), что ему нужно обновление.

<a id="entry-134c0ea4f14c81"></a>

### `_update_cells(coords: Vector2i[], forced_cleanup: bool) → void`

Модификаторы `virtual`

Вызывается, когда ячейки этого [TileMapLayer](type-TileMapLayer.md) нуждаются во внутреннем обновлении. Это обновление может быть вызвано изменением отдельных ячеек или изменением в `tile_set` (что приводит к тому, что все ячейки ставятся в очередь на обновление). Первый вызов этой функции всегда предназначен для инициализации всех ячеек [TileMapLayer](type-TileMapLayer.md). `coords` содержит координаты всех измененных ячеек, примерно в том порядке, в котором они были изменены. `forced_cleanup` имеет значение `true`, когда внутренние данные [TileMapLayer](type-TileMapLayer.md) должны быть полностью очищены. Это происходит, когда:
- Слой отключен;
- Слой не виден;
- `tile_set` имеет значение `null`;
- Узел удален из дерева;
- Узел освобожден.
Обратите внимание, что любое внутреннее обновление, происходящее при проверке одного из этих условий, считается «очисткой». См. также `update_internals`.
**Предупреждение:** Реализация этого метода может ухудшить производительность [TileMapLayer](type-TileMapLayer.md).

<a id="entry-36c1abce9cb1eb"></a>

### `_use_tile_data_runtime_update(coords: Vector2i) → bool`

Модификаторы `virtual`

Должен возвращать `true`, если тайл по координатам `coords` требует обновления во время выполнения.
**Предупреждение:** Убедитесь, что эта функция возвращает `true` только при необходимости. Обработка любого тайла во время выполнения без необходимости приведёт к значительному снижению производительности.
**Примечание:** Если результат этой функции должен измениться, используйте `notify_runtime_tile_data_update`, чтобы уведомить [TileMapLayer](type-TileMapLayer.md) о необходимости обновления.

<a id="entry-4a6242806daaea"></a>

### `clear() → void`

[tile_map_layer.cpp, строка 2846](../source/scene/2c324b91cc840e.html#f58)

Очистка всех ячеек.

<a id="entry-693751c9cd4fc5"></a>

### `erase_cell(coords: Vector2i) → void`

[tile_map_layer.cpp, строка 2827](../source/scene/2c324b91cc840e.html#f56)

Стирает ячейку с координатами `coords`.

<a id="entry-8d0016f73e1851"></a>

### `fix_invalid_tiles() → void`

[tile_map_layer.cpp, строка 2831](../source/scene/2c324b91cc840e.html#f57)

Очищает ячейки, содержащие тайлы, которые не существуют в `tile_set`.

<a id="entry-79709acb88c6fe"></a>

### `get_cell_alternative_tile(coords: Vector2i) → int`

[tile_map_layer.cpp, строка 2876](../source/scene/2c324b91cc840e.html#f61)

Модификаторы `const`

Возвращает идентификатор альтернативного тайла ячейки по координатам `coords`.

<a id="entry-126beace93528d"></a>

### `get_cell_atlas_coords(coords: Vector2i) → Vector2i`

[tile_map_layer.cpp, строка 2865](../source/scene/2c324b91cc840e.html#f60)

Модификаторы `const`

Возвращает идентификатор координат атласа тайла ячейки с координатами `coords`. Возвращает `Vector2i(-1, -1)`, если ячейка не существует.

<a id="entry-9c9895377a5abe"></a>

### `get_cell_source_id(coords: Vector2i) → int`

[tile_map_layer.cpp, строка 2854](../source/scene/2c324b91cc840e.html#f59)

Модификаторы `const`

Возвращает идентификатор источника тайла ячейки с координатами `coords`. Возвращает `-1`, если ячейка не существует.

<a id="entry-30a36e92dcd20d"></a>

### `get_cell_tile_data(coords: Vector2i) → TileData`

[tile_map_layer.cpp, строка 2887](../source/scene/2c324b91cc840e.html#f62)

Модификаторы `const`

Возвращает объект [TileData](type-TileData.md), связанный с заданной ячейкой, или `null`, если ячейка не существует или не является [TileSetAtlasSource](type-TileSetAtlasSource.md).


```
func get_clicked_tile_power():
	var clicked_cell = tile_map_layer.local_to_map(tile_map_layer.get_local_mouse_position())
	var data = tile_map_layer.get_cell_tile_data(clicked_cell)
	if data:
		return data.get_custom_data("power")
	else:
		return 0
```

<a id="entry-d020886c6dd6d4"></a>

### `get_coords_for_body_rid(body: RID) → Vector2i`

[tile_map_layer.cpp, строка 3122](../source/scene/2c324b91cc840e.html#f74)

Модификаторы `const`

Возвращает координаты физического квадранта (см. `physics_quadrant_size`) для заданного физического тела [RID](type-RID.md). Такой [RID](type-RID.md) можно получить из `KinematicCollision2D.get_collider_rid` при столкновении с тайлом.
**Примечание:** Более высокие значения `physics_quadrant_size` сделают эту функцию менее точной. Чтобы получить точные координаты ячейки, необходимо установить `physics_quadrant_size` равным `1`, что отключает разбиение физического тела на блоки.

<a id="entry-a53dad11e5eb12"></a>

### `get_navigation_map() → RID`

[tile_map_layer.cpp, строка 3486](../source/scene/2c324b91cc840e.html#f113)

Модификаторы `const`

Возвращает [RID](type-RID.md) навигации [NavigationServer2D](type-NavigationServer2D.md), используемой этим [TileMapLayer](type-TileMapLayer.md).
По умолчанию возвращается карта навигации [World2D](type-World2D.md) по умолчанию, если только пользовательская карта не была предоставлена с помощью `set_navigation_map`.

<a id="entry-ccde642f3dd3d3"></a>

### `get_neighbor_cell(coords: Vector2i, neighbor: int) → Vector2i`

[tile_map_layer.cpp, строка 3149](../source/scene/2c324b91cc840e.html#f79)

Модификаторы `const`

Аргумент `neighbor` · Перечисление `TileSet.CellNeighbor`

Возвращает соседнюю ячейку к ячейке с координатами `coords`, идентифицированной направлением `neighbor`. Этот метод учитывает различные макеты, которые может принимать TileMap.

<a id="entry-4595262e7d820e"></a>

### `get_pattern(coords_array: Vector2i[]) → TileMapPattern`

[tile_map_layer.cpp, строка 2974](../source/scene/2c324b91cc840e.html#f69)

Создает и возвращает новый [TileMapPattern](type-TileMapPattern.md) из указанного массива ячеек. См. также `set_pattern`.

<a id="entry-e5c4df208ea943"></a>

### `get_surrounding_cells(coords: Vector2i) → Vector2i[]`

[tile_map_layer.cpp, строка 3144](../source/scene/2c324b91cc840e.html#f78)

Возвращает список всех соседних ячеек для ячейки с `coords`. Любая соседняя ячейка — это та, которая касается краев, поэтому для квадратной ячейки будет возвращено 4 ячейки, для шестиугольника — 6 ячеек.

<a id="entry-673fc4165736c1"></a>

### `get_used_cells() → Vector2i[]`

[tile_map_layer.cpp, строка 2901](../source/scene/2c324b91cc840e.html#f63)

Модификаторы `const`

Возвращает массив [Vector2i](type-Vector2i.md) с позициями всех ячеек, содержащих тайл. Ячейка считается пустой, если ее исходный идентификатор равен `-1`, ее идентификатор координат атласа равен `Vector2(-1, -1)`, а ее альтернативный идентификатор равен `-1`.

<a id="entry-e661a6ff6c22a7"></a>

### `get_used_cells_by_id(source_id: int = -1, atlas_coords: Vector2i = Vector2i(-1, -1), alternative_tile: int = -1) → Vector2i[]`

[tile_map_layer.cpp, строка 2915](../source/scene/2c324b91cc840e.html#f64)

Модификаторы `const`

Возвращает массив [Vector2i](type-Vector2i.md) с позициями всех ячеек, содержащих тайл. Тайлы могут быть отфильтрованы по их источнику (`source_id`), координатам атласа (`atlas_coords`) или альтернативному идентификатору (`alternative_tile`).
Если параметр имеет значение по умолчанию, он не используется для фильтрации ячеек. Таким образом, если все параметры имеют свои значения по умолчанию, этот метод возвращает тот же результат, что и `get_used_cells`.
Ячейка считается пустой, если её идентификатор источника равен `-1`, координаты атласа — `Vector2(-1, -1)`, а альтернативный идентификатор — `-1`.

<a id="entry-57c43bf9b26df7"></a>

### `get_used_rect() → Rect2i`

[tile_map_layer.cpp, строка 2933](../source/scene/2c324b91cc840e.html#f65)

Модификаторы `const`

Возвращает прямоугольник, охватывающий использованные (непустые) тайлы карты.

<a id="entry-03eebddbd0b1ab"></a>

### `has_body_rid(body: RID) → bool`

[tile_map_layer.cpp, строка 3118](../source/scene/2c324b91cc840e.html#f73)

Модификаторы `const`

Возвращает, принадлежит ли предоставленный `body` [RID](type-RID.md) одной из ячеек [TileMapLayer](type-TileMapLayer.md).

<a id="entry-f7c8a7d09a1511"></a>

### `is_cell_flipped_h(coords: Vector2i) → bool`

[tile_map_layer.cpp, строка 2962](../source/scene/2c324b91cc840e.html#f66)

Модификаторы `const`

Возвращает `true`, если ячейка с координатами `coords` перевернута по горизонтали. Результат действителен только для источников атласа.

<a id="entry-b9be7a4df2d47a"></a>

### `is_cell_flipped_v(coords: Vector2i) → bool`

[tile_map_layer.cpp, строка 2966](../source/scene/2c324b91cc840e.html#f67)

Модификаторы `const`

Возвращает `true`, если ячейка с координатами `coords` перевернута вертикально. Результат действителен только для источников атласа.

<a id="entry-4f87a1e5cf0848"></a>

### `is_cell_transposed(coords: Vector2i) → bool`

[tile_map_layer.cpp, строка 2970](../source/scene/2c324b91cc840e.html#f68)

Модификаторы `const`

Возвращает `true`, если ячейка с координатами `coords` транспонирована. Результат действителен только для источников атласа.

<a id="entry-9cca516d26e99f"></a>

### `local_to_map(local_position: Vector2) → Vector2i`

[tile_map_layer.cpp, строка 3159](../source/scene/2c324b91cc840e.html#f81)

Модификаторы `const`

Возвращает координаты карты ячейки, содержащей заданный `local_position`. Если `local_position` находится в глобальных координатах, рассмотрите возможность использования `Node2D.to_local` перед передачей его этому методу. См. также `map_to_local`.

<a id="entry-e014e20a4a9f6b"></a>

### `map_pattern(position_in_tilemap: Vector2i, coords_in_pattern: Vector2i, pattern: TileMapPattern) → Vector2i`

[tile_map_layer.cpp, строка 3139](../source/scene/2c324b91cc840e.html#f77)

Возвращает соответствующие координаты ячейки для заданных координат `coords_in_pattern` в [TileMapPattern](type-TileMapPattern.md), если шаблон был вставлен по координатам `position_in_tilemap` (см. `set_pattern`). Это сопоставление необходимо, потому что для фигур тайлов со смещением на половину простое вычисление `position_in_tile_map + coords_in_pattern` может не сработать.

<a id="entry-6c666088b241ad"></a>

### `map_to_local(map_position: Vector2i) → Vector2`

[tile_map_layer.cpp, строка 3154](../source/scene/2c324b91cc840e.html#f80)

Модификаторы `const`

Возвращает центрированную позицию ячейки в локальном координатном пространстве [TileMapLayer](type-TileMapLayer.md). Чтобы преобразовать возвращаемое значение в глобальные координаты, используйте `Node2D.to_global`. См. также `local_to_map`.
**Примечание:** Это может не соответствовать визуальной позиции тайла, т. е. игнорирует свойство `TileData.texture_origin` отдельных тайлов.

<a id="entry-a1a7598f9ba9a8"></a>

### `notify_runtime_tile_data_update() → void`

[tile_map_layer.cpp, строка 3133](../source/scene/2c324b91cc840e.html#f76)

Уведомляет узел [TileMapLayer](type-TileMapLayer.md), что вызовы `_use_tile_data_runtime_update` или `_tile_data_runtime_update` приведут к разным результатам. Таким образом, это вызовет обновление [TileMapLayer](type-TileMapLayer.md).
**Предупреждение:** Обновление [TileMapLayer](type-TileMapLayer.md) требует больших вычислительных затрат и может повлиять на производительность. Постарайтесь ограничить количество вызовов этой функции, чтобы избежать ненужного обновления.
**Примечание:** Это не запускает прямое обновление [TileMapLayer](type-TileMapLayer.md), обновление будет выполнено в конце кадра, как обычно (если только вы не вызовете `update_internals`).

<a id="entry-b365774433e1cb"></a>

### `set_cell(coords: Vector2i, source_id: int = -1, atlas_coords: Vector2i = Vector2i(-1, -1), alternative_tile: int = 0) → void`

[tile_map_layer.cpp, строка 2782](../source/scene/2c324b91cc840e.html#f55)

Устанавливает идентификаторы тайла для ячейки с координатами `coords`. Каждый тайл [TileSet](type-TileSet.md) идентифицируется с помощью трех частей:
- Идентификатор источника `source_id` идентифицирует идентификатор [TileSetSource](type-TileSetSource.md). См. `TileSet.set_source_id`,
- Идентификатор координат атласа `atlas_coords` идентифицирует координаты тайла в атласе (если источником является [TileSetAtlasSource](type-TileSetAtlasSource.md)). Для [TileSetScenesCollectionSource](type-TileSetScenesCollectionSource.md) это всегда должно быть `Vector2i(0, 0)`,
- Идентификатор альтернативного тайла `alternative_tile` идентифицирует альтернативный тайл в атласе (если источником является [TileSetAtlasSource](type-TileSetAtlasSource.md)), а для [TileSetScenesCollectionSource](type-TileSetScenesCollectionSource.md) — сцену.
Если `source_id` установлен на `-1`, `atlas_coords` на `Vector2i(-1, -1)` или `alternative_tile` на `-1`, ячейка будет стерта. Стертая ячейка получает **все** ее идентификаторы, автоматически установленные на соответствующие недействительные значения, а именно `-1`, `Vector2i(-1, -1)` и `-1`.

<a id="entry-6fa3be3d53ccbe"></a>

### `set_cells_terrain_connect(cells: Vector2i[], terrain_set: int, terrain: int, ignore_empty_terrains: bool = true) → void`

[tile_map_layer.cpp, строка 3038](../source/scene/2c324b91cc840e.html#f71)

Обновить все ячейки в массиве координат `cells` так, чтобы они использовали заданный `terrain` для заданного `terrain_set`. Если обновленная ячейка имеет тот же рельеф, что и одна из соседних ячеек, эта функция пытается объединить две. Эта функция может обновить соседние тайлы, если это необходимо для создания правильных переходов рельефа.
Если `ignore_empty_terrains` имеет значение `true`, пустые ландшафты будут игнорироваться при попытке найти наиболее подходящий тайл для заданных ограничений рельефа.
**Примечание:** Для корректной работы этот метод требует, чтобы TileSet [TileMapLayer](type-TileMapLayer.md) имел ландшафты (terrain), настроенные со всеми требуемыми комбинациями рельефа. В противном случае это может привести к неожиданным результатам.

<a id="entry-6001092b62c029"></a>

### `set_cells_terrain_path(path: Vector2i[], terrain_set: int, terrain: int, ignore_empty_terrains: bool = true) → void`

[tile_map_layer.cpp, строка 3077](../source/scene/2c324b91cc840e.html#f72)

Обновите все ячейки в массиве координат `path`, чтобы они использовали заданный `terrain` для заданного `terrain_set`. Функция также соединит две последовательные ячейки на пути с тем же рельефом. Эта функция может обновить соседние тайлы, если необходимо создать правильные переходы рельефа.
Если `ignore_empty_terrains` имеет значение `true`, пустые ландшафты будут игнорироваться при попытке найти наиболее подходящий тайл для заданных ограничений рельефа.
**Примечание:** Для корректной работы этот метод требует, чтобы TileSet [TileMapLayer](type-TileMapLayer.md) имел ландшафты, настроенные со всеми требуемыми комбинациями рельефа. В противном случае это может привести к неожиданным результатам.

<a id="entry-cc39f344f88b16"></a>

### `set_navigation_map(map: RID) → void`

[tile_map_layer.cpp, строка 3476](../source/scene/2c324b91cc840e.html#f112)

Устанавливает пользовательскую `map` как навигационную карту [NavigationServer2D](type-NavigationServer2D.md). Если не установлено, вместо этого используется навигационная карта по умолчанию [World2D](type-World2D.md).

<a id="entry-19b55749d43bdf"></a>

### `set_pattern(position: Vector2i, pattern: TileMapPattern) → void`

[tile_map_layer.cpp, строка 3027](../source/scene/2c324b91cc840e.html#f70)

Вставляет [TileMapPattern](type-TileMapPattern.md) в указанную `position` на карте тайлов. См. также `get_pattern`.

<a id="entry-0ceab5ef254a3f"></a>

### `update_internals() → void`

[tile_map_layer.cpp, строка 3129](../source/scene/2c324b91cc840e.html#f75)

Запускает прямое обновление [TileMapLayer](type-TileMapLayer.md). Обычно вызов этой функции не требуется, так как узел [TileMapLayer](type-TileMapLayer.md) обновляется автоматически при изменении одного из его свойств или ячеек.
Однако по соображениям производительности эти обновления пакетируются и задерживаются до конца кадра. Вызов этой функции заставит [TileMapLayer](type-TileMapLayer.md) обновиться немедленно.
**Предупреждение:** Обновление [TileMapLayer](type-TileMapLayer.md) требует больших вычислительных затрат и может повлиять на производительность. Попробуйте ограничить количество обновлений и количество плиток, на которые они влияют.

## Свойства

<a id="entry-a7fa38662e2ced"></a>

### `collision_enabled`

Тип `bool` · Запись `set_collision_enabled` · Чтение `is_collision_enabled` · По умолчанию `true`

Включить или отключить столкновения.

<a id="entry-a59dc05eb64848"></a>

### `collision_visibility_mode`

Тип `int` · Запись `set_collision_visibility_mode` · Чтение `get_collision_visibility_mode` · Перечисление `TileMapLayer.DebugVisibilityMode` · По умолчанию `0`

Показать или скрыть формы столкновений [TileMapLayer](type-TileMapLayer.md). Если установлено значение `DEBUG_VISIBILITY_MODE_DEFAULT`, это зависит от настроек отладки столкновений.

<a id="entry-deabdbe1f96d83"></a>

### `enabled`

Тип `bool` · Запись `set_enabled` · Чтение `is_enabled` · По умолчанию `true`

Если `false`, полностью отключает этот [TileMapLayer](type-TileMapLayer.md) (рендеринг, столкновения, навигацию, тайлы сцены и т. д.)

<a id="entry-d619e2c510102c"></a>

### `navigation_enabled`

Тип `bool` · Запись `set_navigation_enabled` · Чтение `is_navigation_enabled` · По умолчанию `true`

Если `true`, области навигации включены.

<a id="entry-f99461a865d160"></a>

### `navigation_visibility_mode`

Тип `int` · Запись `set_navigation_visibility_mode` · Чтение `get_navigation_visibility_mode` · Перечисление `TileMapLayer.DebugVisibilityMode` · По умолчанию `0`

Показать или скрыть навигационные сетки [TileMapLayer](type-TileMapLayer.md). Если установлено значение `DEBUG_VISIBILITY_MODE_DEFAULT`, это зависит от настроек отладки навигации показа.

<a id="entry-43cd833479c700"></a>

### `occlusion_enabled`

Тип `bool` · Запись `set_occlusion_enabled` · Чтение `is_occlusion_enabled` · По умолчанию `true`

Включить или отключить окклюзию света.

<a id="entry-e2ec91fa43e583"></a>

### `physics_quadrant_size`

Тип `int` · Запись `set_physics_quadrant_size` · Чтение `get_physics_quadrant_size` · По умолчанию `16`

Размер физического квадранта [TileMapLayer](type-TileMapLayer.md). Внутри физического квадранта ячейки со схожими физическими свойствами группируются вместе, и их формы столкновений объединяются. `physics_quadrant_size` определяет длину стороны квадрата в системе координат карты, которая образует квадрант. Таким образом, размер квадранта по умолчанию группирует `16 * 16 = 256` тайлов.
**Примечание:** Поскольку квадранты создаются в соответствии с системой координат карты, «квадратная форма» квадранта может не выглядеть как квадрат в локальной системе координат [TileMapLayer](type-TileMapLayer.md).
**Примечание:** Это влияет на значение, возвращаемое `get_coords_for_body_rid`. Более высокие значения сделают эту функцию менее точной. Чтобы получить точные координаты ячейки, необходимо установить параметр `physics_quadrant_size` равным `1`, что отключает разбиение физических ячеек на блоки.

<a id="entry-fd180800a71e28"></a>

### `rendering_quadrant_size`

Тип `int` · Запись `set_rendering_quadrant_size` · Чтение `get_rendering_quadrant_size` · По умолчанию `16`

Размер квадранта рендеринга [TileMapLayer](type-TileMapLayer.md). Квадрант — это группа тайлов, которые нужно нарисовать вместе на одном элементе холста в целях оптимизации. `rendering_quadrant_size` определяет длину стороны квадрата в системе координат карты, которая образует квадрант. Таким образом, размер квадранта по умолчанию группирует вместе `16 * 16 = 256` тайлов.
Размер квадранта не применяется к отсортированному по Y [TileMapLayer](type-TileMapLayer.md), так как в этом случае тайлы группируются по положению Y.
**Примечание:** Поскольку квадранты создаются в соответствии с системой координат карты, «квадратная форма» квадранта может не выглядеть как квадрат в локальной системе координат [TileMapLayer](type-TileMapLayer.md).

<a id="entry-64204de4b3aa9b"></a>

### `tile_map_data`

Тип `PackedByteArray` · Запись `set_tile_map_data_from_array` · Чтение `get_tile_map_data_as_array` · По умолчанию `PackedByteArray()`

Необработанные данные карты плиток в виде массива байтов.

<a id="entry-ccdd1390c24840"></a>

### `tile_set`

Тип `TileSet` · Запись `set_tile_set` · Чтение `get_tile_set`

[TileSet](type-TileSet.md), используемый этим слоем. Текстуры, столкновения и дополнительное поведение всех доступных плиток хранятся здесь.

<a id="entry-27fad77887b33c"></a>

### `use_kinematic_bodies`

Тип `bool` · Запись `set_use_kinematic_bodies` · Чтение `is_using_kinematic_bodies` · По умолчанию `false`

Если `true`, то формы столкновений [TileMapLayer](type-TileMapLayer.md) будут инстанцированы как кинематические тела. Это может понадобиться для перемещения узлов [TileMapLayer](type-TileMapLayer.md) (т. е. перемещения платформ).

<a id="entry-4b9c98788e12e3"></a>

### `x_draw_order_reversed`

Тип `bool` · Запись `set_x_draw_order_reversed` · Чтение `is_x_draw_order_reversed` · По умолчанию `false`

Если `CanvasItem.y_sort_enabled` включен, установка этого параметра в `true` изменит порядок отрисовки плиток на оси X на обратный.

<a id="entry-2f54b3ce04f9f8"></a>

### `y_sort_origin`

Тип `int` · Запись `set_y_sort_origin` · Чтение `get_y_sort_origin` · По умолчанию `0`

Это значение Y-sort origin добавляется к значению Y-sort origin каждого тайла. Это позволяет, например, подделать другой уровень высоты. Это может быть полезно для игр с видом сверху вниз.

## Сигналы

<a id="entry-a888c4baed88ac"></a>

### `changed()`

Выдается при изменении свойств этого [TileMapLayer](type-TileMapLayer.md). Сюда входят измененные ячейки, свойства или изменения, внесенные в назначенный ему [TileSet](type-TileSet.md).
**Примечание:** Этот сигнал может выдаваться очень часто при пакетном изменении [TileMapLayer](type-TileMapLayer.md). Избегайте выполнения сложной обработки в подключенной функции и рассмотрите возможность отсрочки ее до конца кадра (т. е. вызова `Object.call_deferred`).

## Константы и перечисления

<a id="entry-7d28b6dbb4091d"></a>

### `DEBUG_VISIBILITY_MODE_DEFAULT`

Значение `0` · Перечисление `DebugVisibilityMode`

Скройте формы отладки столкновений или навигации в редакторе и используйте настройки отладки, чтобы определить их видимость в игре (например, `SceneTree.debug_collisions_hint` или `SceneTree.debug_navigation_hint`).

<a id="entry-0b27e578fa4bfc"></a>

### `DEBUG_VISIBILITY_MODE_FORCE_HIDE`

Значение `2` · Перечисление `DebugVisibilityMode`

Всегда скрывайте формы отладки столкновений или навигации.

<a id="entry-b193d7f5fea7ad"></a>

### `DEBUG_VISIBILITY_MODE_FORCE_SHOW`

Значение `1` · Перечисление `DebugVisibilityMode`

Всегда показывать формы отладки столкновений или навигации.

## Дополнительные методы в дампе Windows

<a id="entry-fa88e172e2631f"></a>

### `set_tile_map_data_from_array(tile_map_layer_data: PackedByteArray) → void`

[tile_map_layer.cpp, строка 3220](../source/scene/2c324b91cc840e.html#f88)

Записывает значение свойства `tile_map_data`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-3564d2052f84de"></a>

### `get_tile_map_data_as_array() → PackedByteArray`

[tile_map_layer.cpp, строка 3264](../source/scene/2c324b91cc840e.html#f89)

Возвращает значение свойства `tile_map_data`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-79adac1f00b6c8"></a>

### `set_enabled(enabled: bool) → void`

[tile_map_layer.cpp, строка 3164](../source/scene/2c324b91cc840e.html#f82)

Записывает значение свойства `enabled`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-30a51c8608daad"></a>

### `is_enabled() → bool`

[tile_map_layer.cpp, строка 3174](../source/scene/2c324b91cc840e.html#f83)

Возвращает значение свойства `enabled`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-7ec7393186a2c8"></a>

### `set_tile_set(tile_set: TileSet) → void`

[tile_map_layer.cpp, строка 3178](../source/scene/2c324b91cc840e.html#f84)

Записывает значение свойства `tile_set`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-cbf9c4fcdc046a"></a>

### `get_tile_set() → TileSet`

[tile_map_layer.cpp, строка 3203](../source/scene/2c324b91cc840e.html#f85)

Возвращает значение свойства `tile_set`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-c82b9c2be8eb5a"></a>

### `set_y_sort_origin(y_sort_origin: int) → void`

[tile_map_layer.cpp, строка 3326](../source/scene/2c324b91cc840e.html#f92)

Записывает значение свойства `y_sort_origin`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-522671438f01ce"></a>

### `get_y_sort_origin() → int`

[tile_map_layer.cpp, строка 3336](../source/scene/2c324b91cc840e.html#f93)

Возвращает значение свойства `y_sort_origin`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-84972debd967a3"></a>

### `set_x_draw_order_reversed(x_draw_order_reversed: bool) → void`

[tile_map_layer.cpp, строка 3340](../source/scene/2c324b91cc840e.html#f94)

Записывает значение свойства `x_draw_order_reversed`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-22db5d950363cb"></a>

### `is_x_draw_order_reversed() → bool`

[tile_map_layer.cpp, строка 3350](../source/scene/2c324b91cc840e.html#f95)

Возвращает значение свойства `x_draw_order_reversed`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-bb5bd700624b67"></a>

### `set_rendering_quadrant_size(size: int) → void`

[tile_map_layer.cpp, строка 3374](../source/scene/2c324b91cc840e.html#f98)

Записывает значение свойства `rendering_quadrant_size`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-5503de357bc7dc"></a>

### `get_rendering_quadrant_size() → int`

[tile_map_layer.cpp, строка 3385](../source/scene/2c324b91cc840e.html#f99)

Возвращает значение свойства `rendering_quadrant_size`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-3ab0cd1852913b"></a>

### `set_collision_enabled(enabled: bool) → void`

[tile_map_layer.cpp, строка 3389](../source/scene/2c324b91cc840e.html#f100)

Записывает значение свойства `collision_enabled`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-b1c7a40c3e9b6a"></a>

### `is_collision_enabled() → bool`

[tile_map_layer.cpp, строка 3399](../source/scene/2c324b91cc840e.html#f101)

Возвращает значение свойства `collision_enabled`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-fa6e0ff008b223"></a>

### `set_use_kinematic_bodies(use_kinematic_bodies: bool) → void`

[tile_map_layer.cpp, строка 3403](../source/scene/2c324b91cc840e.html#f102)

Записывает значение свойства `use_kinematic_bodies`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-9b776489bf410e"></a>

### `is_using_kinematic_bodies() → bool`

[tile_map_layer.cpp, строка 3413](../source/scene/2c324b91cc840e.html#f103)

Возвращает значение свойства `use_kinematic_bodies`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-b0c4965cf751de"></a>

### `set_collision_visibility_mode(visibility_mode: enum::TileMapLayer.DebugVisibilityMode) → void`

[tile_map_layer.cpp, строка 3417](../source/scene/2c324b91cc840e.html#f104)

Записывает значение свойства `collision_visibility_mode`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-40fe460407efe5"></a>

### `get_collision_visibility_mode() → enum::TileMapLayer.DebugVisibilityMode`

[tile_map_layer.cpp, строка 3427](../source/scene/2c324b91cc840e.html#f105)

Возвращает значение свойства `collision_visibility_mode`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-ff1e5fbaa3a91c"></a>

### `set_physics_quadrant_size(size: int) → void`

[tile_map_layer.cpp, строка 3431](../source/scene/2c324b91cc840e.html#f106)

Записывает значение свойства `physics_quadrant_size`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-d2cb87836b9935"></a>

### `get_physics_quadrant_size() → int`

[tile_map_layer.cpp, строка 3443](../source/scene/2c324b91cc840e.html#f107)

Возвращает значение свойства `physics_quadrant_size`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-fa92b7c929ed82"></a>

### `set_occlusion_enabled(enabled: bool) → void`

[tile_map_layer.cpp, строка 3447](../source/scene/2c324b91cc840e.html#f108)

Записывает значение свойства `occlusion_enabled`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-89ac505222b732"></a>

### `is_occlusion_enabled() → bool`

[tile_map_layer.cpp, строка 3457](../source/scene/2c324b91cc840e.html#f109)

Возвращает значение свойства `occlusion_enabled`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-1cf9a5e922eda3"></a>

### `set_navigation_enabled(enabled: bool) → void`

[tile_map_layer.cpp, строка 3462](../source/scene/2c324b91cc840e.html#f110)

Записывает значение свойства `navigation_enabled`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-4515ceeabbcba7"></a>

### `is_navigation_enabled() → bool`

[tile_map_layer.cpp, строка 3472](../source/scene/2c324b91cc840e.html#f111)

Возвращает значение свойства `navigation_enabled`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-ad6bcc68416e10"></a>

### `set_navigation_visibility_mode(show_navigation: enum::TileMapLayer.DebugVisibilityMode) → void`

[tile_map_layer.cpp, строка 3495](../source/scene/2c324b91cc840e.html#f114)

Записывает значение свойства `navigation_visibility_mode`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-1f3ceadad02caa"></a>

### `get_navigation_visibility_mode() → enum::TileMapLayer.DebugVisibilityMode`

[tile_map_layer.cpp, строка 3505](../source/scene/2c324b91cc840e.html#f115)

Возвращает значение свойства `navigation_visibility_mode`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/2d/tile_map_layer.cpp](../source/scene/2c324b91cc840e.html)
- [scene/2d/tile_map_layer.h](../source/scene/b677c0f60ff327.html)
