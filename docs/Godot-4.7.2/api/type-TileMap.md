# TileMap

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Node2D](type-Node2D.md) → [CanvasItem](type-CanvasItem.md) → [Node](type-Node.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/TileMap.xml)

Узел для 2D-карт на основе плиток.

Узел для создания 2D-карт на основе тайлов. TileMap использует [TileSet](type-TileSet.md), содержащий список тайлов для построения сеточных карт. TileMap может иметь несколько слоёв, размещая тайлы друг над другом.
Из соображений производительности все обновления TileMap выполняются пакетно в конце кадра. В частности, это означает, что сценовые тайлы из [TileSetScenesCollectionSource](type-TileSetScenesCollectionSource.md) могут инициализироваться после своего родителя. Это происходит только при нахождении в дереве сцены.
Для принудительного обновления раньше вызовите `update_internals`.
**Примечание:** Для производительности и совместимости координаты, сериализуемые [TileMap](type-TileMap.md), ограничены 16-битными знаковыми целыми числами, т.е. диапазон координат X и Y — от `-32768` до `32767`. При сохранении данных тайлы вне этого диапазона переносятся.

**deprecated** Вместо этого используйте несколько узлов [TileMapLayer](type-TileMapLayer.md). Чтобы преобразовать TileMap в набор узлов TileMapLayer, откройте нижнюю панель TileMap с выбранным узлом, щелкните значок панели инструментов в правом верхнем углу и выберите «Извлечь слои TileMap как отдельные узлы TileMapLayer».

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

<a id="entry-351ec09871b86a"></a>

### `_tile_data_runtime_update(layer: int, coords: Vector2i, tile_data: TileData) → void`

Модификаторы `virtual`

Вызывается с объектом TileData, который будет использоваться внутри TileMap, что позволяет изменять его во время выполнения.
Этот метод вызывается только в том случае, если реализован `_use_tile_data_runtime_update` и возвращает `true` для заданных плиток `coords` и `layer`.
**Предупреждение:** Подресурсы объекта `tile_data` такие же, как в TileSet. Их изменение может повлиять на весь TileSet. Вместо этого обязательно дублируйте эти ресурсы.
**Примечание:** Если свойства объекта `tile_data` должны со временем измениться, используйте `notify_runtime_tile_data_update`, чтобы уведомить TileMap о необходимости обновления.

<a id="entry-133f874bcb3774"></a>

### `_use_tile_data_runtime_update(layer: int, coords: Vector2i) → bool`

Модификаторы `virtual`

Должен возвращать `true`, если тайл с координатами `coords` на слое `layer` требует обновления во время выполнения.
**Предупреждение:** Убедитесь, что эта функция возвращает `true` только при необходимости. Любой тайл, обработанный во время выполнения без необходимости, будет означать значительное падение производительности.
**Примечание:** Если результат этой функции должен измениться, используйте `notify_runtime_tile_data_update`, чтобы уведомить TileMap о необходимости обновления.

<a id="entry-785530dadf2793"></a>

### `add_layer(to_position: int) → void`

[tile_map.cpp, строка 262](../source/scene/5efa2696445f48.html#f14)

Добавляет слой в указанную позицию `to_position` в массиве. Если `to_position` отрицательный, позиция отсчитывается с конца, при этом `-1` добавляет слой в конец массива.

<a id="entry-4a6242806daaea"></a>

### `clear() → void`

[tile_map.cpp, строка 634](../source/scene/5efa2696445f48.html#f64)

Очистка всех ячеек.

<a id="entry-8e0daff0632420"></a>

### `clear_layer(layer: int) → void`

[tile_map.cpp, строка 630](../source/scene/5efa2696445f48.html#f63)

Очищает все ячейки на указанном слое.
Если `layer` отрицательный, доступ к слоям осуществляется с последнего.

<a id="entry-734931fc415674"></a>

### `erase_cell(layer: int, coords: Vector2i) → void`

[tile_map.cpp, строка 455](../source/scene/5efa2696445f48.html#f41)

Стирает ячейку на слое `layer` с координатами `coords`.
Если `layer` отрицательный, доступ к слоям осуществляется с последнего.

<a id="entry-8d0016f73e1851"></a>

### `fix_invalid_tiles() → void`

[tile_map.cpp, строка 617](../source/scene/5efa2696445f48.html#f61)

Очищает ячейки, которых нет в наборе плиток.

<a id="entry-32ce55901572ad"></a>

### `force_update(layer: int = -1) → void`

[tile_map.cpp, строка 210](../source/scene/5efa2696445f48.html#f8)

Принудительно обновляет TileMap и слой `layer`.

**deprecated** Вместо этого используйте `notify_runtime_tile_data_update` и/или `update_internals`.

<a id="entry-89b1d47ec838f6"></a>

### `get_cell_alternative_tile(layer: int, coords: Vector2i, use_proxies: bool = false) → int`

[tile_map.cpp, строка 497](../source/scene/5efa2696445f48.html#f44)

Модификаторы `const`

Возвращает ID альтернативы тайла для ячейки на слое `layer` по координатам `coords`.
Если `use_proxies` равно `false`, игнорирует прокси тайлов в [TileSet](type-TileSet.md), возвращая исходный идентификатор альтернативы. См. `TileSet.map_tile_proxy`.
Если `layer` отрицательный, слои перебираются с последнего.

<a id="entry-11a70fbb6a8eee"></a>

### `get_cell_atlas_coords(layer: int, coords: Vector2i, use_proxies: bool = false) → Vector2i`

[tile_map.cpp, строка 478](../source/scene/5efa2696445f48.html#f43)

Модификаторы `const`

Возвращает координаты тайла в атласе для ячейки на слое `layer` с координатами `coords`. Возвращает `Vector2i(-1, -1)` если ячейка не существует.
Если `use_proxies` равно `false`, игнорирует тайловые прокси [TileSet](type-TileSet.md), возвращая исходный идентификатор координат атласа. См. `TileSet.map_tile_proxy`.
Если `layer` отрицательный, слои перебираются с последнего.

<a id="entry-bdd1365feff139"></a>

### `get_cell_source_id(layer: int, coords: Vector2i, use_proxies: bool = false) → int`

[tile_map.cpp, строка 459](../source/scene/5efa2696445f48.html#f42)

Модификаторы `const`

Возвращает ID источника тайла для ячейки на слое `layer` с координатами `coords`. Возвращает `-1`, если ячейка не существует.
Если `use_proxies` равно `false`, игнорирует прокси тайлов в [TileSet](type-TileSet.md), возвращая исходный идентификатор источника. См. `TileSet.map_tile_proxy`.
Если `layer` отрицательный, слои перебираются с последнего.

<a id="entry-ce18c8aeedf4ee"></a>

### `get_cell_tile_data(layer: int, coords: Vector2i, use_proxies: bool = false) → TileData`

[tile_map.cpp, строка 516](../source/scene/5efa2696445f48.html#f45)

Модификаторы `const`

Возвращает объект [TileData](type-TileData.md), связанный с заданной ячейкой, или `null`, если ячейка не существует или не является [TileSetAtlasSource](type-TileSetAtlasSource.md).
Если `layer` отрицательный, доступ к слоям осуществляется с последнего.


```
func get_clicked_tile_power():
	var clicked_cell = tile_map.local_to_map(tile_map.get_local_mouse_position())
	var data = tile_map.get_cell_tile_data(0, clicked_cell)
	if data:
		return data.get_custom_data("power")
	else:
		return 0
```


Если `use_proxies` равен `false`, игнорирует прокси-серверы плиток [TileSet](type-TileSet.md). См. `TileSet.map_tile_proxy`.

<a id="entry-d020886c6dd6d4"></a>

### `get_coords_for_body_rid(body: RID) → Vector2i`

[tile_map.cpp, строка 598](../source/scene/5efa2696445f48.html#f59)

Возвращает координаты тайла для заданного RID физического тела. Такой RID можно получить из `KinematicCollision2D.get_collider_rid` при столкновении с тайлом.

<a id="entry-ba0c824b7cf8cc"></a>

### `get_layer_for_body_rid(body: RID) → int`

[tile_map.cpp, строка 607](../source/scene/5efa2696445f48.html#f60)

Возвращает слой тайловой карты тайла для заданного физического тела RID. Такой RID может быть получен из `KinematicCollision2D.get_collider_rid` при столкновении с тайлом.

<a id="entry-654e944b5af38e"></a>

### `get_layer_modulate(layer: int) → Color`

[tile_map.cpp, строка 346](../source/scene/5efa2696445f48.html#f22)

Модификаторы `const`

Возвращает модуляцию слоя TileMap.
Если `layer` отрицательный, доступ к слоям осуществляется с последнего.

<a id="entry-d1cdd363ae073b"></a>

### `get_layer_name(layer: int) → String`

[tile_map.cpp, строка 330](../source/scene/5efa2696445f48.html#f18)

Модификаторы `const`

Возвращает имя слоя TileMap.
Если `layer` отрицательный, доступ к слоям осуществляется с последнего.

<a id="entry-6b163c7dd11c1a"></a>

### `get_layer_navigation_map(layer: int) → RID`

[tile_map.cpp, строка 389](../source/scene/5efa2696445f48.html#f32)

Модификаторы `const`

Возвращает [RID](type-RID.md) навигационной карты [NavigationServer2D](type-NavigationServer2D.md), назначенной указанному слою TileMap `layer`.
По умолчанию TileMap использует навигационную карту [World2D](type-World2D.md) по умолчанию для первого слоя TileMap. Для каждого дополнительного слоя TileMap создается новая навигационная карта для дополнительного слоя.
Чтобы заставить [NavigationAgent2D](type-NavigationAgent2D.md) переключаться между навигационными картами слоя TileMap, используйте `NavigationAgent2D.set_navigation_map` с навигационной картой, полученной из `get_layer_navigation_map`.
Если `layer` отрицательный, доступ к слоям осуществляется с последнего.

<a id="entry-3111874a12093b"></a>

### `get_layer_y_sort_origin(layer: int) → int`

[tile_map.cpp, строка 364](../source/scene/5efa2696445f48.html#f26)

Модификаторы `const`

Возвращает начало сортировки Y слоя TileMap.
Если `layer` отрицательный, доступ к слоям осуществляется с последнего.

<a id="entry-db71470e9ef116"></a>

### `get_layer_z_index(layer: int) → int`

[tile_map.cpp, строка 372](../source/scene/5efa2696445f48.html#f28)

Модификаторы `const`

Возвращает значение Z-индекса слоя TileMap.
Если `layer` отрицательный, доступ к слоям осуществляется с последнего.

<a id="entry-1d26a4d14905d8"></a>

### `get_layers_count() → int`

[tile_map.cpp, строка 258](../source/scene/5efa2696445f48.html#f13)

Модификаторы `const`

Возвращает количество слоев в TileMap.

<a id="entry-1052085d882d67"></a>

### `get_navigation_map(layer: int) → RID`

Модификаторы `const`

Возвращает [RID](type-RID.md) навигационной карты [NavigationServer2D](type-NavigationServer2D.md), назначенной указанному слою TileMap `layer`.

**deprecated** Вместо этого используйте `get_layer_navigation_map`.

<a id="entry-ccde642f3dd3d3"></a>

### `get_neighbor_cell(coords: Vector2i, neighbor: int) → Vector2i`

[tile_map.cpp, строка 759](../source/scene/5efa2696445f48.html#f74)

Модификаторы `const`

Аргумент `neighbor` · Перечисление `TileSet.CellNeighbor`

Возвращает соседнюю ячейку к ячейке с координатами `coords`, идентифицированной направлением `neighbor`. Этот метод учитывает различные макеты, которые может принимать TileMap.

<a id="entry-6110a0b38c99e6"></a>

### `get_pattern(layer: int, coords_array: Vector2i[]) → TileMapPattern`

[tile_map.cpp, строка 553](../source/scene/5efa2696445f48.html#f49)

Создает новый [TileMapPattern](type-TileMapPattern.md) из указанного слоя и набора ячеек.
Если `layer` отрицательный, доступ к слоям осуществляется с последнего.

<a id="entry-e5c4df208ea943"></a>

### `get_surrounding_cells(coords: Vector2i) → Vector2i[]`

[tile_map.cpp, строка 825](../source/scene/5efa2696445f48.html#f82)

Возвращает список всех соседних ячеек для ячейки с `coords`.

<a id="entry-db0cb1e8c2765e"></a>

### `get_used_cells(layer: int) → Vector2i[]`

[tile_map.cpp, строка 764](../source/scene/5efa2696445f48.html#f75)

Модификаторы `const`

Возвращает массив [Vector2i](type-Vector2i.md) с позициями всех ячеек, содержащих тайл в указанном слое. Ячейка считается пустой, если её идентификатор источника равен -1, координаты атласа — `Vector2(-1, -1)`, а альтернативный идентификатор — -1.
Если `layer` отрицательный, слои перебираются с последнего.

<a id="entry-bde05f6052bac0"></a>

### `get_used_cells_by_id(layer: int, source_id: int = -1, atlas_coords: Vector2i = Vector2i(-1, -1), alternative_tile: int = -1) → Vector2i[]`

[tile_map.cpp, строка 768](../source/scene/5efa2696445f48.html#f76)

Модификаторы `const`

Возвращает массив [Vector2i](type-Vector2i.md) с позициями всех ячеек, содержащих тайл в указанном слое. Тайлы могут быть отфильтрованы по их источнику (`source_id`), координатам атласа (`atlas_coords`) или альтернативному идентификатору (`alternative_tile`).
Если параметр имеет значение по умолчанию, он не используется для фильтрации ячеек. Таким образом, если все параметры имеют свои значения по умолчанию, этот метод возвращает тот же результат, что и `get_used_cells`.
Ячейка считается пустой, если её идентификатор источника равен -1, координаты атласа — `Vector2(-1, -1)`, а альтернативный идентификатор — -1.
Если `layer` отрицательный, слои перебираются с последнего.

<a id="entry-57c43bf9b26df7"></a>

### `get_used_rect() → Rect2i`

[tile_map.cpp, строка 772](../source/scene/5efa2696445f48.html#f77)

Модификаторы `const`

Возвращает прямоугольник, охватывающий используемые (непустые) фрагменты карты, включая все слои.

<a id="entry-b2d0497d371afd"></a>

### `is_cell_flipped_h(layer: int, coords: Vector2i, use_proxies: bool = false) → bool`

[tile_map.cpp, строка 541](../source/scene/5efa2696445f48.html#f46)

Модификаторы `const`

Возвращает `true`, если ячейка на слое `layer` с координатами `coords` перевернута по горизонтали. Результат действителен только для источников атласа.

<a id="entry-0224e7d9a861b5"></a>

### `is_cell_flipped_v(layer: int, coords: Vector2i, use_proxies: bool = false) → bool`

[tile_map.cpp, строка 545](../source/scene/5efa2696445f48.html#f47)

Модификаторы `const`

Возвращает `true`, если ячейка на слое `layer` с координатами `coords` перевернута вертикально. Результат действителен только для источников атласа.

<a id="entry-d99666de0c12ba"></a>

### `is_cell_transposed(layer: int, coords: Vector2i, use_proxies: bool = false) → bool`

[tile_map.cpp, строка 549](../source/scene/5efa2696445f48.html#f48)

Модификаторы `const`

Возвращает `true`, если ячейка на слое `layer` с координатами `coords` транспонирована. Результат действителен только для источников атласа.

<a id="entry-aa57bac8c931a8"></a>

### `is_layer_enabled(layer: int) → bool`

[tile_map.cpp, строка 338](../source/scene/5efa2696445f48.html#f20)

Модификаторы `const`

Возвращает, включен ли слой.
Если `layer` отрицательный, доступ к слоям осуществляется с последнего.

<a id="entry-9b8863f5429066"></a>

### `is_layer_navigation_enabled(layer: int) → bool`

[tile_map.cpp, строка 381](../source/scene/5efa2696445f48.html#f30)

Модификаторы `const`

Возвращает значение, если включена генерация встроенных областей навигации слоя.

<a id="entry-1df97fea26d76a"></a>

### `is_layer_y_sort_enabled(layer: int) → bool`

[tile_map.cpp, строка 355](../source/scene/5efa2696445f48.html#f24)

Модификаторы `const`

Возвращает, сортирует ли слой свои тайлы по оси Y.
Если `layer` отрицательный, слои перебираются с последнего.

<a id="entry-9cca516d26e99f"></a>

### `local_to_map(local_position: Vector2) → Vector2i`

[tile_map.cpp, строка 749](../source/scene/5efa2696445f48.html#f72)

Модификаторы `const`

Возвращает координаты карты ячейки, содержащей заданный `local_position`. Если `local_position` находится в глобальных координатах, рассмотрите возможность использования `Node2D.to_local` перед передачей его этому методу. См. также `map_to_local`.

<a id="entry-e014e20a4a9f6b"></a>

### `map_pattern(position_in_tilemap: Vector2i, coords_in_pattern: Vector2i, pattern: TileMapPattern) → Vector2i`

[tile_map.cpp, строка 557](../source/scene/5efa2696445f48.html#f50)

Возвращает соответствующие координаты ячейки для заданной координаты `coords_in_pattern` в [TileMapPattern](type-TileMapPattern.md), если шаблон был вставлен по координатам `position_in_tilemap` (см. `set_pattern`). Это сопоставление необходимо, потому что для фигур тайлов со смещением на половину простое вычисление `position_in_tile_map + coords_in_pattern` может не сработать.

<a id="entry-6c666088b241ad"></a>

### `map_to_local(map_position: Vector2i) → Vector2`

[tile_map.cpp, строка 744](../source/scene/5efa2696445f48.html#f71)

Модификаторы `const`

Возвращает центрированную позицию ячейки в локальном пространстве координат TileMap. Для преобразования возвращаемого значения в глобальные координаты используйте `Node2D.to_global`. См. также `local_to_map`.
**Примечание:** Это может не соответствовать визуальной позиции тайла, т.е. игнорируется свойство `TileData.texture_origin` отдельных тайлов.

<a id="entry-2d789569fef561"></a>

### `move_layer(layer: int, to_position: int) → void`

[tile_map.cpp, строка 288](../source/scene/5efa2696445f48.html#f15)

Перемещает слой с индексом `layer` в заданную позицию `to_position` в массиве.

<a id="entry-479980030b36dd"></a>

### `notify_runtime_tile_data_update(layer: int = -1) → void`

[tile_map.cpp, строка 646](../source/scene/5efa2696445f48.html#f66)

Уведомляет узел TileMap, который вызывает `_use_tile_data_runtime_update` или `_tile_data_runtime_update`, что приведет к разным результатам. Таким образом, это вызовет обновление TileMap.
Если указан `layer`, уведомляет только об изменениях для указанного слоя. Предоставление аргумента `layer` (когда применимо) обычно предпочтительнее по соображениям производительности.
**Предупреждение:** Обновление TileMap требует больших вычислительных затрат и может повлиять на производительность. Постарайтесь ограничить количество вызовов этой функции, чтобы избежать ненужного обновления.
**Примечание:** Это не запускает прямое обновление TileMap, обновление будет выполнено в конце кадра, как обычно (если вы не вызовете `update_internals`).

<a id="entry-1ded396c3027fd"></a>

### `remove_layer(layer: int) → void`

[tile_map.cpp, строка 307](../source/scene/5efa2696445f48.html#f16)

Удаляет слой с индексом `layer`.

<a id="entry-15aa1bc6bbfedc"></a>

### `set_cell(layer: int, coords: Vector2i, source_id: int = -1, atlas_coords: Vector2i = Vector2i(-1, -1), alternative_tile: int = 0) → void`

[tile_map.cpp, строка 451](../source/scene/5efa2696445f48.html#f40)

Устанавливает идентификаторы тайла для ячейки в слое `layer` по координатам `coords`. Каждый тайл [TileSet](type-TileSet.md) идентифицируется тремя частями:
- Идентификатор источника `source_id` определяет источник [TileSetSource](type-TileSetSource.md). См. `TileSet.set_source_id`,
- Идентификатор координат атласа `atlas_coords` определяет координаты тайла в атласе (если источник — [TileSetAtlasSource](type-TileSetAtlasSource.md)). Для [TileSetScenesCollectionSource](type-TileSetScenesCollectionSource.md) всегда должно быть `Vector2i(0, 0)`),
- Идентификатор альтернативного тайла `alternative_tile` определяет альтернативу тайла в атласе (если источник — [TileSetAtlasSource](type-TileSetAtlasSource.md)) или сцену для [TileSetScenesCollectionSource](type-TileSetScenesCollectionSource.md).
Если `source_id` установлен в `-1`, `atlas_coords` — в `Vector2i(-1, -1)` или `alternative_tile` — в `-1`, ячейка стирается. Удалённая ячейка получает **все** свои идентификаторы автоматически установленными в недействительные значения: `-1`, `Vector2i(-1, -1)` и `-1`.
Если `layer` отрицательный, слои перебираются с последнего.

<a id="entry-59b5ed64175d10"></a>

### `set_cells_terrain_connect(layer: int, cells: Vector2i[], terrain_set: int, terrain: int, ignore_empty_terrains: bool = true) → void`

[tile_map.cpp, строка 582](../source/scene/5efa2696445f48.html#f56)

Обновляет все ячейки в массиве координат `cells`, чтобы они использовали заданный `terrain` для указанного `terrain_set`. Если обновлённая ячейка имеет тот же террейн, что и соседняя, функция попытается объединить их. При необходимости функция может обновить соседние тайлы для создания корректных переходов между террейнами.
Если `ignore_empty_terrains` равно `true`, пустые террейны будут игнорироваться при поиске наиболее подходящего тайла под заданные ограничения террейнов.
Если `layer` отрицательный, слои перебираются с последнего.
**Примечание:** Для корректной работы требуется, чтобы TileSet в TileMap имел настроенные террейны со всеми необходимыми комбинациями террейнов. В противном случае могут возникать непредвиденные результаты.

<a id="entry-8a5d76805deb71"></a>

### `set_cells_terrain_path(layer: int, path: Vector2i[], terrain_set: int, terrain: int, ignore_empty_terrains: bool = true) → void`

[tile_map.cpp, строка 586](../source/scene/5efa2696445f48.html#f57)

Обновляет все ячейки в массиве координат `path`, чтобы они использовали заданный `terrain` для указанного `terrain_set`. Функция также соединит две последовательные ячейки в пути с одинаковым террейном. При необходимости функция может обновить соседние тайлы для создания корректных переходов между террейнами.
Если `ignore_empty_terrains` равно `true`, пустые террейны будут игнорироваться при поиске наиболее подходящего тайла под заданные ограничения террейнов.
Если `layer` отрицательный, слои перебираются с последнего.
**Примечание:** Для корректной работы требуется, чтобы TileSet в TileMap имел настроенные террейны со всеми необходимыми комбинациями террейнов. В противном случае могут возникать непредвиденные результаты.

<a id="entry-57d538ae2547a6"></a>

### `set_layer_enabled(layer: int, enabled: bool) → void`

[tile_map.cpp, строка 334](../source/scene/5efa2696445f48.html#f19)

Включает или отключает слой `layer`. Отключенный слой вообще не обрабатывается (нет рендеринга, нет физики и т. д.).
Если `layer` отрицательный, доступ к слоям осуществляется с последнего.

<a id="entry-3474840f1f825f"></a>

### `set_layer_modulate(layer: int, modulate: Color) → void`

[tile_map.cpp, строка 342](../source/scene/5efa2696445f48.html#f21)

Устанавливает цвет слоя. Он будет умножен на цвет тайла и модуляцию TileMap.
Если `layer` отрицательный, слои перебираются с последнего.

<a id="entry-2ce8f4ef39040c"></a>

### `set_layer_name(layer: int, name: String) → void`

[tile_map.cpp, строка 326](../source/scene/5efa2696445f48.html#f17)

Задает имя слоя. Это в основном полезно в редакторе.
Если `layer` отрицательный, доступ к слоям осуществляется с последнего.

<a id="entry-1e72f5e676a2f8"></a>

### `set_layer_navigation_enabled(layer: int, enabled: bool) → void`

[tile_map.cpp, строка 377](../source/scene/5efa2696445f48.html#f29)

Включает или отключает встроенную генерацию областей навигации слоя. Отключите это, если вам нужно запекать области навигации из TileMap с использованием узла [NavigationRegion2D](type-NavigationRegion2D.md).

<a id="entry-9064634323fd55"></a>

### `set_layer_navigation_map(layer: int, map: RID) → void`

[tile_map.cpp, строка 385](../source/scene/5efa2696445f48.html#f31)

Назначает `map` как навигационную карту [NavigationServer2D](type-NavigationServer2D.md) для указанного слоя TileMap `layer`.
По умолчанию TileMap использует навигационную карту по умолчанию [World2D](type-World2D.md) для первого слоя TileMap. Для каждого дополнительного слоя TileMap создается новая навигационная карта для дополнительного слоя.
Чтобы [NavigationAgent2D](type-NavigationAgent2D.md) переключался между навигационными картами слоя TileMap, используйте `NavigationAgent2D.set_navigation_map` с навигационной картой, полученной из `get_layer_navigation_map`.
Если `layer` отрицательный, доступ к слоям осуществляется с последнего.

<a id="entry-cd6c3f88e400fc"></a>

### `set_layer_y_sort_enabled(layer: int, y_sort_enabled: bool) → void`

[tile_map.cpp, строка 350](../source/scene/5efa2696445f48.html#f23)

Включает или выключает сортировку слоя по оси Y. Если слой сортируется по оси Y, он будет вести себя как узел CanvasItem, в котором каждый тайл сортируется по оси Y.
Слои с сортировкой по оси Y обычно должны находиться на разных значениях Z-индекса по сравнению со слоями без сортировки по оси Y, иначе каждый из таких слоев будет сортироваться по оси Y целиком вместе с сортируемым слоем. Обычно это нежелательное поведение.
Если `layer` отрицательный, слои перебираются с последнего.

<a id="entry-99063ca30be7a1"></a>

### `set_layer_y_sort_origin(layer: int, y_sort_origin: int) → void`

[tile_map.cpp, строка 359](../source/scene/5efa2696445f48.html#f25)

Устанавливает значение точки отсчёта сортировки по Y для слоя. Это значение добавляется к точке отсчёта сортировки каждого тайла в слое.
Это позволяет, например, имитировать разную высоту для каждого слоя. Может быть полезно для игр с видом сверху.
Если `layer` отрицательный, слои перебираются с последнего.

<a id="entry-21cd5142399964"></a>

### `set_layer_z_index(layer: int, z_index: int) → void`

[tile_map.cpp, строка 368](../source/scene/5efa2696445f48.html#f27)

Устанавливает значение Z-индекса слоя. Это значение Z-индекса добавляется к значению Z-индекса каждого тайла.
Если `layer` отрицательный, слои перебираются с последнего.

<a id="entry-f5eb10a0b01850"></a>

### `set_navigation_map(layer: int, map: RID) → void`

Назначает `map` в качестве навигационной карты [NavigationServer2D](type-NavigationServer2D.md) для указанного слоя TileMap `layer`.

**deprecated** Вместо этого используйте `set_layer_navigation_map`.

<a id="entry-4fda84b0570e30"></a>

### `set_pattern(layer: int, position: Vector2i, pattern: TileMapPattern) → void`

[tile_map.cpp, строка 562](../source/scene/5efa2696445f48.html#f51)

Вставляет заданный [TileMapPattern](type-TileMapPattern.md) в указанную позицию `position` и слой `layer` в tilemap.
Если `layer` отрицательный, слои перебираются с последнего.

<a id="entry-0ceab5ef254a3f"></a>

### `update_internals() → void`

[tile_map.cpp, строка 640](../source/scene/5efa2696445f48.html#f65)

Запускает прямое обновление TileMap. Обычно вызов этой функции не требуется, так как узел TileMap обновляется автоматически при изменении одного из его свойств или ячеек.
Однако по соображениям производительности эти обновления пакетируются и задерживаются до конца кадра. Вызов этой функции заставит TileMap обновиться немедленно.
**Предупреждение:** Обновление TileMap требует больших вычислительных затрат и может повлиять на производительность. Попробуйте ограничить количество обновлений и количество плиток, на которые они влияют.

## Свойства

<a id="entry-ffa36bf173a51c"></a>

### `collision_animatable`

Тип `bool` · Запись `set_collision_animatable` · Чтение `is_collision_animatable` · По умолчанию `false`

Если включено, TileMap увидит, что его столкновения синхронизированы с физическим тиком, и изменит тип столкновения со статического на кинематический. Это необходимо для создания движущейся платформы на основе TileMap.
**Примечание:** Включение `collision_animatable` может оказать небольшое влияние на производительность, делайте это только в том случае, если TileMap движется и имеет сталкивающиеся тайлы.

<a id="entry-a59dc05eb64848"></a>

### `collision_visibility_mode`

Тип `int` · Запись `set_collision_visibility_mode` · Чтение `get_collision_visibility_mode` · Перечисление `TileMap.VisibilityMode` · По умолчанию `0`

Показать или скрыть формы столкновений TileMap. Если установлено значение `VISIBILITY_MODE_DEFAULT`, это зависит от настроек отладки столкновений.

<a id="entry-f99461a865d160"></a>

### `navigation_visibility_mode`

Тип `int` · Запись `set_navigation_visibility_mode` · Чтение `get_navigation_visibility_mode` · Перечисление `TileMap.VisibilityMode` · По умолчанию `0`

Показать или скрыть навигационные сетки TileMap. Если установлено значение `VISIBILITY_MODE_DEFAULT`, это зависит от настроек отладки навигации показа.

<a id="entry-fd180800a71e28"></a>

### `rendering_quadrant_size`

Тип `int` · Запись `set_rendering_quadrant_size` · Чтение `get_rendering_quadrant_size` · По умолчанию `16`

Размер квадранта TileMap. Квадрант — это группа тайлов, которые нужно нарисовать вместе на одном элементе холста в целях оптимизации. `rendering_quadrant_size` определяет длину стороны квадрата в системе координат карты, которая образует квадрант. Таким образом, размер квадранта по умолчанию группирует вместе `16 * 16 = 256` плиток.
Размер квадранта не применяется к слоям, отсортированным по Y, так как в этом случае тайлы группируются по положению Y.
**Примечание:** Поскольку квадранты создаются в соответствии с системой координат карты, «квадратная форма» квадранта может не выглядеть как квадрат в локальной системе координат TileMap.

<a id="entry-ccdd1390c24840"></a>

### `tile_set`

Тип `TileSet` · Запись `set_tileset` · Чтение `get_tileset`

[TileSet](type-TileSet.md), используемый этим [TileMap](type-TileMap.md). Здесь хранятся текстуры, столкновения и дополнительное поведение всех доступных плиток.

## Сигналы

<a id="entry-a888c4baed88ac"></a>

### `changed()`

Вызывается при изменении [TileSet](type-TileSet.md) данного TileMap.

## Константы и перечисления

<a id="entry-3be6fe6dd7097a"></a>

### `VISIBILITY_MODE_DEFAULT`

Значение `0` · Перечисление `VisibilityMode`

Используйте настройки отладки для определения видимости.

<a id="entry-533990ac99ca08"></a>

### `VISIBILITY_MODE_FORCE_HIDE`

Значение `2` · Перечисление `VisibilityMode`

Всегда скрывается.

<a id="entry-f32357c43b2d98"></a>

### `VISIBILITY_MODE_FORCE_SHOW`

Значение `1` · Перечисление `VisibilityMode`

Всегда показывается.

## Дополнительные методы в дампе Windows

<a id="entry-1be585b3e2e12d"></a>

### `set_tileset(tileset: TileSet) → void`

[tile_map.cpp, строка 230](../source/scene/5efa2696445f48.html#f11)

Записывает значение свойства `tile_set`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-d2fd970905a6d3"></a>

### `get_tileset() → TileSet`

[tile_map.cpp, строка 254](../source/scene/5efa2696445f48.html#f12)

Возвращает значение свойства `tile_set`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-bb5bd700624b67"></a>

### `set_rendering_quadrant_size(size: int) → void`

[tile_map.cpp, строка 216](../source/scene/5efa2696445f48.html#f9)

Записывает значение свойства `rendering_quadrant_size`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-5503de357bc7dc"></a>

### `get_rendering_quadrant_size() → int`

[tile_map.cpp, строка 226](../source/scene/5efa2696445f48.html#f10)

Возвращает значение свойства `rendering_quadrant_size`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-b07c232780f95d"></a>

### `set_collision_animatable(enabled: bool) → void`

[tile_map.cpp, строка 394](../source/scene/5efa2696445f48.html#f33)

Записывает значение свойства `collision_animatable`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-63259123266644"></a>

### `is_collision_animatable() → bool`

[tile_map.cpp, строка 406](../source/scene/5efa2696445f48.html#f34)

Возвращает значение свойства `collision_animatable`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-ff7193f6c1c24e"></a>

### `set_collision_visibility_mode(collision_visibility_mode: enum::TileMap.VisibilityMode) → void`

[tile_map.cpp, строка 410](../source/scene/5efa2696445f48.html#f35)

Записывает значение свойства `collision_visibility_mode`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-54c2f9a6006eb7"></a>

### `get_collision_visibility_mode() → enum::TileMap.VisibilityMode`

[tile_map.cpp, строка 421](../source/scene/5efa2696445f48.html#f36)

Возвращает значение свойства `collision_visibility_mode`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-c5ef137633ff7a"></a>

### `set_navigation_visibility_mode(navigation_visibility_mode: enum::TileMap.VisibilityMode) → void`

[tile_map.cpp, строка 426](../source/scene/5efa2696445f48.html#f37)

Записывает значение свойства `navigation_visibility_mode`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-afcc32cb023f79"></a>

### `get_navigation_visibility_mode() → enum::TileMap.VisibilityMode`

[tile_map.cpp, строка 437](../source/scene/5efa2696445f48.html#f38)

Возвращает значение свойства `navigation_visibility_mode`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/2d/tile_map.compat.inc](../source/scene/8e9dacb5c83cb6.html)
- [scene/2d/tile_map.cpp](../source/scene/5efa2696445f48.html)
- [scene/2d/tile_map.h](../source/scene/9bb6e79d028fa7.html)
