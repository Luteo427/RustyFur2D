# TileSet

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/TileSet.xml)

Библиотека тайлов для тайловых карт.

TileSet — это библиотека тайлов для [TileMapLayer](type-TileMapLayer.md). TileSet управляет списком [TileSetSource](type-TileSetSource.md), каждый из которых хранит набор тайлов.
Тайлы могут поступать либо из [TileSetAtlasSource](type-TileSetAtlasSource.md) (который рендерит тайлы из текстуры с поддержкой физики, навигации и т.д.), либо из [TileSetScenesCollectionSource](type-TileSetScenesCollectionSource.md) (который предоставляет тайлы на основе сцен).
Тайлы ссылаются с помощью трёх идентификаторов: source ID (идентификатор источника), atlas coordinates ID (идентификатор координат атласа) и alternative tile ID (идентификатор альтернативного тайла).
TileSet можно настроить так, чтобы его тайлы предоставляли больше или меньше свойств. Для этого ресурсы TileSet используют слои свойств, которые можно добавлять или удалять по необходимости.
Например, добавление физического слоя позволяет задавать тайлам формы столкновений. Каждый слой имеет свои свойства (например, слой и маску физики), поэтому можно добавить несколько физических слоёв TileSet для разных типов столкновений.
Подробнее см. в функциях добавления новых слоёв.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Руководства

- [Using Tilemaps](../manual/tutorials/2d/using_tilemaps.html)
- [2D Platformer Demo](https://godotengine.org/asset-library/asset/2727)
- [2D Isometric Demo](https://godotengine.org/asset-library/asset/2718)
- [2D Hexagonal Demo](https://godotengine.org/asset-library/asset/2717)
- [2D Grid-based Navigation with AStarGrid2D Demo](https://godotengine.org/asset-library/asset/2723)
- [2D Role Playing Game (RPG) Demo](https://godotengine.org/asset-library/asset/2729)
- [2D Kinematic Character Demo](https://godotengine.org/asset-library/asset/2719)

## Методы

<a id="entry-99b64dec288024"></a>

### `add_custom_data_layer(to_position: int = -1) → void`

[tile_set.cpp, строка 1061](../source/scene/2f880a9dc947a7.html#f97)

Добавляет пользовательский слой данных в TileSet в заданной позиции `to_position` в массиве. Если `to_position` равен -1, добавляет его в конец массива.
Пользовательские слои данных позволяют назначать пользовательские свойства тайлам атласа.

<a id="entry-6834d0467eb814"></a>

### `add_navigation_layer(to_position: int = -1) → void`

[tile_set.cpp, строка 985](../source/scene/2f880a9dc947a7.html#f89)

Добавляет навигационный слой в TileSet в заданной позиции `to_position` в массиве. Если `to_position` равен -1, добавляет его в конец массива.
Навигационные слои позволяют назначать навигационную область тайлам атласа.

<a id="entry-137c3fce14bd09"></a>

### `add_occlusion_layer(to_position: int = -1) → void`

[tile_set.cpp, строка 574](../source/scene/2f880a9dc947a7.html#f52)

Добавляет слой окклюзии в TileSet в заданной позиции `to_position` в массиве. Если `to_position` равен -1, добавляет его в конец массива.
Слои окклюзии позволяют назначать полигоны окклюзии тайлам атласа.

<a id="entry-e133af0d05055c"></a>

### `add_pattern(pattern: TileMapPattern, index: int = -1) → int`

[tile_set.cpp, строка 1365](../source/scene/2f880a9dc947a7.html#f124)

Добавляет [TileMapPattern](type-TileMapPattern.md) для сохранения в ресурсе TileSet. Если указано, вставьте его в указанный `index`.

<a id="entry-08e98d915d384a"></a>

### `add_physics_layer(to_position: int = -1) → void`

[tile_set.cpp, строка 638](../source/scene/2f880a9dc947a7.html#f60)

Добавляет физический слой в TileSet в заданной позиции `to_position` в массиве. Если `to_position` равен -1, добавляет его в конец массива.
Физические слои позволяют назначать полигоны столкновений тайлам атласа.

<a id="entry-7e92d7da7c8eb6"></a>

### `add_source(source: TileSetSource, atlas_source_id_override: int = -1) → int`

[tile_set.cpp, строка 467](../source/scene/2f880a9dc947a7.html#f41)

Добавляет [TileSetSource](type-TileSetSource.md) в TileSet. Если `atlas_source_id_override` не равен -1, также задайте его идентификатор источника. В противном случае автоматически генерируется уникальный идентификатор.
Функция возвращает добавленный идентификатор источника или -1, если источник не удалось добавить.
**Предупреждение:** Источник не может принадлежать двум TileSet одновременно. Если добавленный источник был прикреплен к другому [TileSet](type-TileSet.md), он будет удален из него.

<a id="entry-ab7c100f69cdf9"></a>

### `add_terrain(terrain_set: int, to_position: int = -1) → void`

[tile_set.cpp, строка 786](../source/scene/2f880a9dc947a7.html#f78)

Добавляет новый ландшафт к заданному набору ландшафтов `terrain_set` в заданной позиции `to_position` в массиве. Если `to_position` равен -1, добавляет его в конец массива.

<a id="entry-4a54653c88f893"></a>

### `add_terrain_set(to_position: int = -1) → void`

[tile_set.cpp, строка 724](../source/scene/2f880a9dc947a7.html#f72)

Добавляет новый набор ландшафтов в заданную позицию `to_position` в массиве. Если `to_position` равен -1, добавляет его в конец массива.

<a id="entry-65e606e14a315a"></a>

### `cleanup_invalid_tile_proxies() → void`

[tile_set.cpp, строка 1318](../source/scene/2f880a9dc947a7.html#f122)

Очищает прокси тайлов, указывающие на недействительные тайлы.

<a id="entry-a08b4ba14f56ae"></a>

### `clear_terrains(terrain_set: int) → void`

[tile_set.cpp, строка 841](../source/scene/2f880a9dc947a7.html#f81)

Очищает все свойства ландшафтов для указанного набора ландшафтов.

<a id="entry-70585d654aed27"></a>

### `clear_tile_proxies() → void`

[tile_set.cpp, строка 1357](../source/scene/2f880a9dc947a7.html#f123)

Очищает все прокси-серверы плиток.

<a id="entry-006bf51962623a"></a>

### `get_alternative_level_tile_proxy(source_from: int, coords_from: Vector2i, alternative_from: int) → Array`

[tile_set.cpp, строка 1232](../source/scene/2f880a9dc947a7.html#f115)

Возвращает альтернативный уровень proxy для указанных идентификаторов. Возвращаемый массив содержит три целевых идентификатора proxy (исходный ID, ID координат atlas и альтернативный ID тайла).
Если TileSet не имеет proxy для указанных идентификаторов, возвращает пустой массив.

<a id="entry-0af2e490a937ca"></a>

### `get_coords_level_tile_proxy(source_from: int, coords_from: Vector2i) → Array`

[tile_set.cpp, строка 1201](../source/scene/2f880a9dc947a7.html#f111)

Возвращает прокси-сервер на уровне координат для указанных идентификаторов. Возвращаемый массив содержит два целевых идентификатора прокси-сервера (идентификатор источника и идентификатор координат атласа).
Если у TileSet нет прокси-сервера для указанных идентификаторов, возвращает пустой Массив.

<a id="entry-6bb3eda4e4a917"></a>

### `get_custom_data_layer_by_name(layer_name: String) → int`

[tile_set.cpp, строка 1109](../source/scene/2f880a9dc947a7.html#f100)

Модификаторы `const`

Возвращает индекс пользовательского слоя данных, идентифицированного заданным именем.

<a id="entry-64da0737d18818"></a>

### `get_custom_data_layer_name(layer_index: int) → String`

[tile_set.cpp, строка 1143](../source/scene/2f880a9dc947a7.html#f103)

Модификаторы `const`

Возвращает имя пользовательского слоя данных, идентифицированного заданным индексом.

<a id="entry-e86919165e8833"></a>

### `get_custom_data_layer_type(layer_index: int) → int`

[tile_set.cpp, строка 1159](../source/scene/2f880a9dc947a7.html#f105)

Модификаторы `const`

Перечисление результата `Variant.Type`

Возвращает тип пользовательского слоя данных, идентифицированного заданным индексом.

<a id="entry-d131dbd20b6819"></a>

### `get_custom_data_layers_count() → int`

[tile_set.cpp, строка 1057](../source/scene/2f880a9dc947a7.html#f96)

Модификаторы `const`

Возвращает количество пользовательских слоев данных.

<a id="entry-eec433d05e1cd6"></a>

### `get_navigation_layer_layer_value(layer_index: int, layer_number: int) → bool`

[tile_set.cpp, строка 1048](../source/scene/2f880a9dc947a7.html#f95)

Модификаторы `const`

Возвращает, включен ли указанный навигационный слой слоя навигационных данных TileSet, идентифицированный заданным `layer_index`, при заданном navigation_layers `layer_number` от 1 до 32.

<a id="entry-ac685b898bfaa6"></a>

### `get_navigation_layer_layers(layer_index: int) → int`

[tile_set.cpp, строка 1028](../source/scene/2f880a9dc947a7.html#f93)

Модификаторы `const`

Возвращает навигационные слои (как на навигационном сервере) заданного навигационного слоя TileSet.

<a id="entry-d0220695d89d78"></a>

### `get_navigation_layers_count() → int`

[tile_set.cpp, строка 981](../source/scene/2f880a9dc947a7.html#f88)

Модификаторы `const`

Возвращает количество слоев навигации.

<a id="entry-12375b541626e3"></a>

### `get_next_source_id() → int`

[tile_set.cpp, строка 393](../source/scene/2f880a9dc947a7.html#f38)

Модификаторы `const`

Возвращает новый неиспользованный исходный ID. Этот сгенерированный ID тот же, что вернул бы вызов `add_source`.

<a id="entry-2de69d1213180f"></a>

### `get_occlusion_layer_light_mask(layer_index: int) → int`

[tile_set.cpp, строка 617](../source/scene/2f880a9dc947a7.html#f56)

Модификаторы `const`

Возвращает световую маску слоя окклюзии.

<a id="entry-5a2bcd75e0884f"></a>

### `get_occlusion_layer_sdf_collision(layer_index: int) → bool`

[tile_set.cpp, строка 628](../source/scene/2f880a9dc947a7.html#f58)

Модификаторы `const`

Возвращает, используют ли окклюдеры из этого слоя `sdf_collision`.

<a id="entry-0c044763a8bd25"></a>

### `get_occlusion_layers_count() → int`

[tile_set.cpp, строка 570](../source/scene/2f880a9dc947a7.html#f51)

Модификаторы `const`

Возвращает количество слоев окклюзии.

<a id="entry-1bcb88249180f9"></a>

### `get_pattern(index: int = -1) → TileMapPattern`

[tile_set.cpp, строка 1380](../source/scene/2f880a9dc947a7.html#f125)

Возвращает [TileMapPattern](type-TileMapPattern.md) по указанному `index`.

<a id="entry-e324b52772b113"></a>

### `get_patterns_count() → int`

[tile_set.cpp, строка 1391](../source/scene/2f880a9dc947a7.html#f127)

Возвращает количество [TileMap Pattern], которые обрабатывает этот набор плиток.

<a id="entry-293c3045c74ac8"></a>

### `get_physics_layer_collision_layer(layer_index: int) → int`

[tile_set.cpp, строка 681](../source/scene/2f880a9dc947a7.html#f64)

Модификаторы `const`

Возвращает слой столкновений (как на физическом сервере), в котором находятся тела на физическом слое указанного TileSet.

<a id="entry-4bda5f8f9f69f9"></a>

### `get_physics_layer_collision_mask(layer_index: int) → int`

[tile_set.cpp, строка 692](../source/scene/2f880a9dc947a7.html#f66)

Модификаторы `const`

Возвращает маску столкновений тел на физическом слое указанного TileSet.

<a id="entry-71b7a65201af7d"></a>

### `get_physics_layer_collision_priority(layer_index: int) → float`

[tile_set.cpp, строка 703](../source/scene/2f880a9dc947a7.html#f68)

Модификаторы `const`

Возвращает приоритет столкновений тел на физическом слое заданного TileSet.

<a id="entry-46569c17f67e03"></a>

### `get_physics_layer_physics_material(layer_index: int) → PhysicsMaterial`

[tile_set.cpp, строка 713](../source/scene/2f880a9dc947a7.html#f70)

Модификаторы `const`

Возвращает физический материал тел на физическом слое указанного TileSet.

<a id="entry-b871a80f481cb8"></a>

### `get_physics_layers_count() → int`

[tile_set.cpp, строка 634](../source/scene/2f880a9dc947a7.html#f59)

Модификаторы `const`

Возвращает количество физических слоев.

<a id="entry-a827c99eb8056e"></a>

### `get_source(source_id: int) → TileSetSource`

[tile_set.cpp, строка 542](../source/scene/2f880a9dc947a7.html#f46)

Модификаторы `const`

Возвращает [TileSetSource](type-TileSetSource.md) с идентификатором `source_id`.

<a id="entry-43c351ca198bf4"></a>

### `get_source_count() → int`

[tile_set.cpp, строка 548](../source/scene/2f880a9dc947a7.html#f47)

Модификаторы `const`

Возвращает количество [TileSetSource](type-TileSetSource.md) в данном TileSet.

<a id="entry-e368af40754989"></a>

### `get_source_id(index: int) → int`

[tile_set.cpp, строка 552](../source/scene/2f880a9dc947a7.html#f48)

Модификаторы `const`

Возвращает идентификатор источника для источника с индексом `index`.

<a id="entry-69bc4b5031ca09"></a>

### `get_source_level_tile_proxy(source_from: int) → int`

[tile_set.cpp, строка 1172](../source/scene/2f880a9dc947a7.html#f107)

Возвращает прокси-сервер исходного уровня для указанного идентификатора источника.
Если у TileSet нет прокси-сервера для указанного идентификатора, возвращает -1.

<a id="entry-ce5fed70d0ea8f"></a>

### `get_terrain_color(terrain_set: int, terrain_index: int) → Color`

[tile_set.cpp, строка 881](../source/scene/2f880a9dc947a7.html#f85)

Модификаторы `const`

Возвращает цвет ландшафта.

<a id="entry-35281f391db264"></a>

### `get_terrain_name(terrain_set: int, terrain_index: int) → String`

[tile_set.cpp, строка 864](../source/scene/2f880a9dc947a7.html#f83)

Модификаторы `const`

Возвращает название ландшафта.

<a id="entry-b0a6aa806c7790"></a>

### `get_terrain_set_mode(terrain_set: int) → int`

[tile_set.cpp, строка 776](../source/scene/2f880a9dc947a7.html#f76)

Модификаторы `const`

Перечисление результата `TileSet.TerrainMode`

Возвращает режим набора ландшафта.

<a id="entry-8bb58a0f44fd4b"></a>

### `get_terrain_sets_count() → int`

[tile_set.cpp, строка 720](../source/scene/2f880a9dc947a7.html#f71)

Модификаторы `const`

Возвращает количество наборов ландшафта.

<a id="entry-e78849cfa92dc2"></a>

### `get_terrains_count(terrain_set: int) → int`

[tile_set.cpp, строка 781](../source/scene/2f880a9dc947a7.html#f77)

Модификаторы `const`

Возвращает количество ландшафтов в заданном наборе ландшафтов.

<a id="entry-24618ebdfde0db"></a>

### `has_alternative_level_tile_proxy(source_from: int, coords_from: Vector2i, alternative_from: int) → bool`

[tile_set.cpp, строка 1239](../source/scene/2f880a9dc947a7.html#f116)

Возвращает, существует ли прокси-сервер альтернативного уровня для указанных идентификаторов.

<a id="entry-3026decddd7c23"></a>

### `has_coords_level_tile_proxy(source_from: int, coords_from: Vector2i) → bool`

[tile_set.cpp, строка 1207](../source/scene/2f880a9dc947a7.html#f112)

Возвращает, существует ли прокси-сервер уровня координат для указанных идентификаторов.

<a id="entry-86b9e1a9abe6b9"></a>

### `has_custom_data_layer_by_name(layer_name: String) → bool`

[tile_set.cpp, строка 1139](../source/scene/2f880a9dc947a7.html#f102)

Модификаторы `const`

Возвращает, если существует пользовательский слой данных с именем `layer_name`.

<a id="entry-1cb07f2819bf14"></a>

### `has_source(source_id: int) → bool`

[tile_set.cpp, строка 538](../source/scene/2f880a9dc947a7.html#f45)

Модификаторы `const`

Возвращает, имеет ли этот TileSet источник для указанного идентификатора источника.

<a id="entry-b809a0c7d0e338"></a>

### `has_source_level_tile_proxy(source_from: int) → bool`

[tile_set.cpp, строка 1178](../source/scene/2f880a9dc947a7.html#f108)

Возвращает, существует ли прокси-сервер на уровне источника для указанного идентификатора источника.

<a id="entry-7a07f0044d1243"></a>

### `map_tile_proxy(source_from: int, coords_from: Vector2i, alternative_from: int) → Array`

[tile_set.cpp, строка 1286](../source/scene/2f880a9dc947a7.html#f121)

Модификаторы `const`

Согласно настроенным прокси, сопоставляет предоставленные идентификаторы с новым набором идентификаторов. Идентификатор источника, координат атласа и альтернативного тайла возвращаются в виде массива из 3 элементов.
Эта функция сначала ищет совпадения среди прокси на уровне альтернативных тайлов, затем на уровне координат, затем на уровне источников.
Если не найдено прокси, соответствующих предоставленным идентификаторам, возвращаются те же значения, что были переданы в аргументах.

<a id="entry-87312051c2a2f1"></a>

### `move_custom_data_layer(layer_index: int, to_position: int) → void`

[tile_set.cpp, строка 1076](../source/scene/2f880a9dc947a7.html#f98)

Перемещает пользовательский слой данных с индексом `layer_index` в заданную позицию `to_position` в массиве. Также обновляет тайлы атласа соответствующим образом.

<a id="entry-d1b639b8d20077"></a>

### `move_navigation_layer(layer_index: int, to_position: int) → void`

[tile_set.cpp, строка 1000](../source/scene/2f880a9dc947a7.html#f90)

Перемещает навигационный слой с индексом `layer_index` в заданную позицию `to_position` в массиве. Также обновляет тайлы атласа соответственно.

<a id="entry-5e437549c949b5"></a>

### `move_occlusion_layer(layer_index: int, to_position: int) → void`

[tile_set.cpp, строка 589](../source/scene/2f880a9dc947a7.html#f53)

Перемещает слой окклюзии с индексом `layer_index` в заданную позицию `to_position` в массиве. Также обновляет тайлы атласа соответственно.

<a id="entry-ca0cdd161e58df"></a>

### `move_physics_layer(layer_index: int, to_position: int) → void`

[tile_set.cpp, строка 653](../source/scene/2f880a9dc947a7.html#f61)

Перемещает физический слой с индексом `layer_index` в заданную позицию `to_position` в массиве. Также обновляет тайлы атласа соответственно.

<a id="entry-e31bd11ee5205e"></a>

### `move_terrain(terrain_set: int, terrain_index: int, to_position: int) → void`

[tile_set.cpp, строка 811](../source/scene/2f880a9dc947a7.html#f79)

Перемещает ландшафт с индексом `terrain_index` для набора ландшафтов `terrain_set` в заданную позицию `to_position` в массиве. Также обновляет тайлы атласа соответственно.

<a id="entry-88807621860eb9"></a>

### `move_terrain_set(terrain_set: int, to_position: int) → void`

[tile_set.cpp, строка 740](../source/scene/2f880a9dc947a7.html#f73)

Перемещает набор ландшафтов по индексу `terrain_set` в заданную позицию `to_position` в массиве. Также обновляет тайлы атласа соответственно.

<a id="entry-0165b0f37c38c2"></a>

### `remove_alternative_level_tile_proxy(source_from: int, coords_from: Vector2i, alternative_from: int) → void`

[tile_set.cpp, строка 1244](../source/scene/2f880a9dc947a7.html#f117)

Удаляет прокси-сервер альтернативного уровня для указанных идентификаторов.

<a id="entry-b24b95e16e420b"></a>

### `remove_coords_level_tile_proxy(source_from: int, coords_from: Vector2i) → void`

[tile_set.cpp, строка 1212](../source/scene/2f880a9dc947a7.html#f113)

Удаляет прокси-сервер уровня координат для указанных идентификаторов.

<a id="entry-71e80061d725ad"></a>

### `remove_custom_data_layer(layer_index: int) → void`

[tile_set.cpp, строка 1088](../source/scene/2f880a9dc947a7.html#f99)

Удаляет пользовательский слой данных по индексу `layer_index`. Также обновляет тайлы атласа соответствующим образом.

<a id="entry-2da04b9ba22c03"></a>

### `remove_navigation_layer(layer_index: int) → void`

[tile_set.cpp, строка 1012](../source/scene/2f880a9dc947a7.html#f91)

Удаляет навигационный слой с индексом `layer_index`. Также обновляет тайлы атласа соответствующим образом.

<a id="entry-5abc43bdc7c748"></a>

### `remove_occlusion_layer(layer_index: int) → void`

[tile_set.cpp, строка 601](../source/scene/2f880a9dc947a7.html#f54)

Удаляет слой окклюзии с индексом `layer_index`. Также обновляет тайлы атласа соответствующим образом.

<a id="entry-359961f79e5ab3"></a>

### `remove_pattern(index: int) → void`

[tile_set.cpp, строка 1385](../source/scene/2f880a9dc947a7.html#f126)

Удалить [TileMapPattern](type-TileMapPattern.md) по указанному индексу.

<a id="entry-874ce2bc4ccac9"></a>

### `remove_physics_layer(layer_index: int) → void`

[tile_set.cpp, строка 665](../source/scene/2f880a9dc947a7.html#f62)

Удаляет физический слой по индексу `layer_index`. Также обновляет тайлы атласа соответствующим образом.

<a id="entry-bfeb8669a17f60"></a>

### `remove_source(source_id: int) → void`

[tile_set.cpp, строка 492](../source/scene/2f880a9dc947a7.html#f42)

Удаляет источник с указанным идентификатором источника.

<a id="entry-086281ae6056a0"></a>

### `remove_source_level_tile_proxy(source_from: int) → void`

[tile_set.cpp, строка 1182](../source/scene/2f880a9dc947a7.html#f109)

Удаляет прокси тайла на уровне источника.

<a id="entry-69fd24a4fc2efd"></a>

### `remove_terrain(terrain_set: int, terrain_index: int) → void`

[tile_set.cpp, строка 827](../source/scene/2f880a9dc947a7.html#f80)

Удаляет ландшафт с индексом `terrain_index` в заданном наборе ландшафтов `terrain_set`. Также обновляет тайлы атласа соответствующим образом.

<a id="entry-72a8d71f1ef413"></a>

### `remove_terrain_set(terrain_set: int) → void`

[tile_set.cpp, строка 753](../source/scene/2f880a9dc947a7.html#f74)

Удаляет набор ландшафтов по индексу `terrain_set`. Также обновляет тайлы атласа соответствующим образом.

<a id="entry-cd2c7ea63879fb"></a>

### `set_alternative_level_tile_proxy(source_from: int, coords_from: Vector2i, alternative_from: int, source_to: int, coords_to: Vector2i, alternative_to: int) → void`

[tile_set.cpp, строка 1221](../source/scene/2f880a9dc947a7.html#f114)

Создайте альтернативный уровень proxy для заданных идентификаторов. Прокси сопоставит набор идентификаторов тайлов с другим набором идентификаторов.
Прокси-тайлы можно автоматически заменить в узлах TileMapLayer с помощью редактора.

<a id="entry-c0cc81ba152563"></a>

### `set_coords_level_tile_proxy(source_from: int, coords_from: Vector2i, source_to: int, coords_to: Vector2i) → void`

[tile_set.cpp, строка 1190](../source/scene/2f880a9dc947a7.html#f110)

Создает прокси на уровне координат для заданных идентификаторов. Прокси сопоставляет набор идентификаторов тайлов с другим набором идентификаторов. Альтернативный идентификатор тайла остается тем же при использовании прокси на уровне координат.
Прокси-тайлы можно автоматически заменить в узлах TileMapLayer с помощью редактора.

<a id="entry-c7c68f0162ae2b"></a>

### `set_custom_data_layer_name(layer_index: int, layer_name: String) → void`

[tile_set.cpp, строка 1117](../source/scene/2f880a9dc947a7.html#f101)

Устанавливает имя пользовательского слоя данных, идентифицированного заданным индексом. Имена являются идентификаторами слоя, поэтому, если имя уже занято, произойдет сбой и возникнет ошибка.

<a id="entry-9fe9bb40c8f3f4"></a>

### `set_custom_data_layer_type(layer_index: int, layer_type: int) → void`

[tile_set.cpp, строка 1148](../source/scene/2f880a9dc947a7.html#f104)

Аргумент `layer_type` · Перечисление `Variant.Type`

Устанавливает тип пользовательского слоя данных, идентифицированного заданным индексом.

<a id="entry-fd6f3633a1ef84"></a>

### `set_navigation_layer_layer_value(layer_index: int, layer_number: int, value: bool) → void`

[tile_set.cpp, строка 1033](../source/scene/2f880a9dc947a7.html#f94)

На основе `value` включает или отключает указанный навигационный слой слоя навигационных данных TileSet, идентифицированный заданным `layer_index`, при заданном значении navigation_layers `layer_number` от 1 до 32.

<a id="entry-8e34a4836d727e"></a>

### `set_navigation_layer_layers(layer_index: int, layers: int) → void`

[tile_set.cpp, строка 1022](../source/scene/2f880a9dc947a7.html#f92)

Устанавливает навигационные слои (как на навигационном сервере) для навигационных регионов в заданном навигационном слое TileSet.

<a id="entry-92b0f20d589705"></a>

### `set_occlusion_layer_light_mask(layer_index: int, light_mask: int) → void`

[tile_set.cpp, строка 611](../source/scene/2f880a9dc947a7.html#f55)

Устанавливает слой окклюзии (как на сервере рендеринга) для окклюдеров в заданном слое окклюзии TileSet.

<a id="entry-69238eebf5c0c8"></a>

### `set_occlusion_layer_sdf_collision(layer_index: int, sdf_collision: bool) → void`

[tile_set.cpp, строка 622](../source/scene/2f880a9dc947a7.html#f57)

Включает или отключает столкновение SDF для окклюдеров в заданном слое окклюзии TileSet.

<a id="entry-009adc3a48490b"></a>

### `set_physics_layer_collision_layer(layer_index: int, layer: int) → void`

[tile_set.cpp, строка 675](../source/scene/2f880a9dc947a7.html#f63)

Устанавливает слой столкновений (как на физическом сервере) для тел в заданном физическом слое TileSet.

<a id="entry-d614b7e9d4c98c"></a>

### `set_physics_layer_collision_mask(layer_index: int, mask: int) → void`

[tile_set.cpp, строка 686](../source/scene/2f880a9dc947a7.html#f65)

Устанавливает маску столкновений для тел в заданном физическом слое TileSet.

<a id="entry-ff7f98ecd7e665"></a>

### `set_physics_layer_collision_priority(layer_index: int, priority: float) → void`

[tile_set.cpp, строка 697](../source/scene/2f880a9dc947a7.html#f67)

Устанавливает приоритет столкновений для тел в заданном физическом слое TileSet.

<a id="entry-64ad3b24a981d7"></a>

### `set_physics_layer_physics_material(layer_index: int, physics_material: PhysicsMaterial) → void`

[tile_set.cpp, строка 708](../source/scene/2f880a9dc947a7.html#f69)

Устанавливает физический материал для тел в заданном физическом слое TileSet.

<a id="entry-956d8351b9f90e"></a>

### `set_source_id(source_id: int, new_source_id: int) → void`

[tile_set.cpp, строка 516](../source/scene/2f880a9dc947a7.html#f44)

Изменяет идентификатор источника.

<a id="entry-86bfff7023f67e"></a>

### `set_source_level_tile_proxy(source_from: int, source_to: int) → void`

[tile_set.cpp, строка 1164](../source/scene/2f880a9dc947a7.html#f106)

Создаёт прокси на уровне источника для заданного идентификатора источника. Прокси будет сопоставлять набор идентификаторов тайлов с другим набором идентификаторов. Идентификатор координат атласа и идентификатор альтернативного тайла остаются неизменными при использовании прокси на уровне источника.
Проксированные тайлы могут автоматически заменяться в узлах TileMapLayer с помощью редактора.

<a id="entry-1a37b30c850394"></a>

### `set_terrain_color(terrain_set: int, terrain_index: int, color: Color) → void`

[tile_set.cpp, строка 870](../source/scene/2f880a9dc947a7.html#f84)

Задает цвет ландшафта. Этот цвет используется для идентификации различных ландшафтов в редакторе TileSet.

<a id="entry-faec127f245b61"></a>

### `set_terrain_name(terrain_set: int, terrain_index: int, name: String) → void`

[tile_set.cpp, строка 857](../source/scene/2f880a9dc947a7.html#f82)

Устанавливает название местности.

<a id="entry-19b6d00e159b90"></a>

### `set_terrain_set_mode(terrain_set: int, mode: int) → void`

[tile_set.cpp, строка 764](../source/scene/2f880a9dc947a7.html#f75)

Аргумент `mode` · Перечисление `TileSet.TerrainMode`

Устанавливает режим местности. Каждый режим определяет, какие части формы тайла используются для соответствия ландшафтам соседних тайлов.

## Свойства

<a id="entry-708537a347285b"></a>

### `tile_layout`

Тип `int` · Запись `set_tile_layout` · Чтение `get_tile_layout` · Перечисление `TileSet.TileLayout` · По умолчанию `0`

Для всех форм с половинным смещением (изометрическая, шестиугольная и квадратная с половинным смещением) изменяет способ индексации плиток в сетке [TileMapLayer](type-TileMapLayer.md).

<a id="entry-e64850cbe276da"></a>

### `tile_offset_axis`

Тип `int` · Запись `set_tile_offset_axis` · Чтение `get_tile_offset_axis` · Перечисление `TileSet.TileOffsetAxis` · По умолчанию `0`

Для всех полусмещенных форм (изометрических, шестиугольных и полусмещенных квадратных) определяет ось смещения.

<a id="entry-973d22a3e66842"></a>

### `tile_shape`

Тип `int` · Запись `set_tile_shape` · Чтение `get_tile_shape` · Перечисление `TileSet.TileShape` · По умолчанию `0`

Форма тайла.

<a id="entry-3cac226251abab"></a>

### `tile_size`

Тип `Vector2i` · Запись `set_tile_size` · Чтение `get_tile_size` · По умолчанию `Vector2i(16, 16)`

Размер тайла в пикселях. Для всех форм тайлов этот размер соответствует охватывающему прямоугольнику формы тайла. Таким образом, это минимальный размер ячейки, требуемый в атласе.

<a id="entry-18d3860eb5adfd"></a>

### `uv_clipping`

Тип `bool` · Запись `set_uv_clipping` · Чтение `is_uv_clipping` · По умолчанию `false`

Включает/отключает UV-обрезку при рендеринге плиток.

## Константы и перечисления

<a id="entry-48de5c5aeebed7"></a>

### `TILE_SHAPE_SQUARE`

Значение `0` · Перечисление `TileShape`

Четырёхугольный тайл.

<a id="entry-96520bf510876e"></a>

### `TILE_SHAPE_ISOMETRIC`

Значение `1` · Перечисление `TileShape`

Форма тайла в виде ромба (для изометрического вида).
**Примечание:** Изометрический [TileSet](type-TileSet.md) работает лучше всего, если все родственные [TileMapLayer](type-TileMapLayer.md) и их родитель, унаследованный от [Node2D](type-Node2D.md), имеют включённую сортировку по оси Y.

<a id="entry-020302fe0f5f9f"></a>

### `TILE_SHAPE_HALF_OFFSET_SQUARE`

Значение `2` · Перечисление `TileShape`

Прямоугольная форма тайла, в которой один ряд/столбец из двух смещен на половину тайла.

<a id="entry-98704ecdaf476f"></a>

### `TILE_SHAPE_HEXAGON`

Значение `3` · Перечисление `TileShape`

Шестиугольная форма тайла.

<a id="entry-3f39d3b8c0ae42"></a>

### `TILE_LAYOUT_STACKED`

Значение `0` · Перечисление `TileLayout`

Координатная компоновка тайла, в которой обе оси остаются согласованными с соответствующими им локальными горизонтальными и вертикальными осями.

<a id="entry-624b062c1b6844"></a>

### `TILE_LAYOUT_STACKED_OFFSET`

Значение `1` · Перечисление `TileLayout`

То же, что и `TILE_LAYOUT_STACKED`, но первая половина смещения отрицательная, а не положительная.

<a id="entry-43b876f2e820cd"></a>

### `TILE_LAYOUT_STAIRS_RIGHT`

Значение `2` · Перечисление `TileLayout`

Расположение координат тайлов, при котором горизонтальная ось остаётся горизонтальной, а вертикальная ось направлена вниз-вправо.

<a id="entry-4a30f6a29f5aef"></a>

### `TILE_LAYOUT_STAIRS_DOWN`

Значение `3` · Перечисление `TileLayout`

Расположение координат тайлов, при котором вертикальная ось остаётся вертикальной, а горизонтальная ось направлена вниз-вправо.

<a id="entry-72c8bdecff5f1f"></a>

### `TILE_LAYOUT_DIAMOND_RIGHT`

Значение `4` · Перечисление `TileLayout`

Расположение координат тайлов, при котором горизонтальная ось направлена вверх-вправо, а вертикальная ось направлена вниз-вправо.

<a id="entry-aba9a7c64af8ee"></a>

### `TILE_LAYOUT_DIAMOND_DOWN`

Значение `5` · Перечисление `TileLayout`

Расположение координат тайлов, при котором горизонтальная ось направлена вниз-вправо, а вертикальная ось направлена вниз-влево.

<a id="entry-ca2128637ed868"></a>

### `TILE_OFFSET_AXIS_HORIZONTAL`

Значение `0` · Перечисление `TileOffsetAxis`

Горизонтальный полусдвиг.

<a id="entry-e17b3dfd2e68e9"></a>

### `TILE_OFFSET_AXIS_VERTICAL`

Значение `1` · Перечисление `TileOffsetAxis`

Вертикальный полусдвиг.

<a id="entry-9cf711ce67f4a7"></a>

### `CELL_NEIGHBOR_RIGHT_SIDE`

Значение `0` · Перечисление `CellNeighbor`

Сосед с правой стороны.

<a id="entry-1521b36cf6d45e"></a>

### `CELL_NEIGHBOR_RIGHT_CORNER`

Значение `1` · Перечисление `CellNeighbor`

Сосед в правом углу.

<a id="entry-d8286147db3433"></a>

### `CELL_NEIGHBOR_BOTTOM_RIGHT_SIDE`

Значение `2` · Перечисление `CellNeighbor`

Сосед снизу справа.

<a id="entry-2dc7e3ea9213ab"></a>

### `CELL_NEIGHBOR_BOTTOM_RIGHT_CORNER`

Значение `3` · Перечисление `CellNeighbor`

Сосед в правом нижнем углу.

<a id="entry-9fda8343ef4ea2"></a>

### `CELL_NEIGHBOR_BOTTOM_SIDE`

Значение `4` · Перечисление `CellNeighbor`

Сосед снизу.

<a id="entry-d478001c4167fb"></a>

### `CELL_NEIGHBOR_BOTTOM_CORNER`

Значение `5` · Перечисление `CellNeighbor`

Сосед в нижнем углу.

<a id="entry-76a6fc5e27687f"></a>

### `CELL_NEIGHBOR_BOTTOM_LEFT_SIDE`

Значение `6` · Перечисление `CellNeighbor`

Сосед снизу слева.

<a id="entry-6c48416ac87a40"></a>

### `CELL_NEIGHBOR_BOTTOM_LEFT_CORNER`

Значение `7` · Перечисление `CellNeighbor`

Сосед в левом нижнем углу.

<a id="entry-a56286f7c7c321"></a>

### `CELL_NEIGHBOR_LEFT_SIDE`

Значение `8` · Перечисление `CellNeighbor`

Сосед слева.

<a id="entry-061459a2e2292a"></a>

### `CELL_NEIGHBOR_LEFT_CORNER`

Значение `9` · Перечисление `CellNeighbor`

Сосед в левом углу.

<a id="entry-91dd58d5d7792e"></a>

### `CELL_NEIGHBOR_TOP_LEFT_SIDE`

Значение `10` · Перечисление `CellNeighbor`

Сосед слева вверху.

<a id="entry-48de90a5b90173"></a>

### `CELL_NEIGHBOR_TOP_LEFT_CORNER`

Значение `11` · Перечисление `CellNeighbor`

Сосед в левом верхнем углу.

<a id="entry-3d8a1343c01b4c"></a>

### `CELL_NEIGHBOR_TOP_SIDE`

Значение `12` · Перечисление `CellNeighbor`

Сосед сверху.

<a id="entry-6754938a99d522"></a>

### `CELL_NEIGHBOR_TOP_CORNER`

Значение `13` · Перечисление `CellNeighbor`

Сосед в верхнем углу.

<a id="entry-81b184ff5ccc05"></a>

### `CELL_NEIGHBOR_TOP_RIGHT_SIDE`

Значение `14` · Перечисление `CellNeighbor`

Сосед вверху справа.

<a id="entry-f613b5b9e4e9fc"></a>

### `CELL_NEIGHBOR_TOP_RIGHT_CORNER`

Значение `15` · Перечисление `CellNeighbor`

Сосед в правом верхнем углу.

<a id="entry-d06094ee822c53"></a>

### `TERRAIN_MODE_MATCH_CORNERS_AND_SIDES`

Значение `0` · Перечисление `TerrainMode`

Необходимо, чтобы углы и стороны совпадали с ландшафтом соседних плиток.

<a id="entry-f722ae1729d163"></a>

### `TERRAIN_MODE_MATCH_CORNERS`

Значение `1` · Перечисление `TerrainMode`

Необходимо, чтобы углы совпадали с рельефом соседних плиток.

<a id="entry-1f23610ccc5e0f"></a>

### `TERRAIN_MODE_MATCH_SIDES`

Значение `2` · Перечисление `TerrainMode`

Требует, чтобы стороны совпадали с ландшафтом соседних плиток.

## Дополнительные методы в дампе Windows

<a id="entry-b9b813370b1328"></a>

### `set_tile_shape(shape: enum::TileSet.TileShape) → void`

[tile_set.cpp, строка 343](../source/scene/2f880a9dc947a7.html#f30)

Записывает значение свойства `tile_shape`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-e1ce73e3749853"></a>

### `get_tile_shape() → enum::TileSet.TileShape`

[tile_set.cpp, строка 355](../source/scene/2f880a9dc947a7.html#f31)

Возвращает значение свойства `tile_shape`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-060360ca310cd0"></a>

### `set_tile_layout(layout: enum::TileSet.TileLayout) → void`

[tile_set.cpp, строка 359](../source/scene/2f880a9dc947a7.html#f32)

Записывает значение свойства `tile_layout`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-477bb7996d2a6f"></a>

### `get_tile_layout() → enum::TileSet.TileLayout`

[tile_set.cpp, строка 363](../source/scene/2f880a9dc947a7.html#f33)

Возвращает значение свойства `tile_layout`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-eb35bb9fc706bf"></a>

### `set_tile_offset_axis(alignment: enum::TileSet.TileOffsetAxis) → void`

[tile_set.cpp, строка 367](../source/scene/2f880a9dc947a7.html#f34)

Записывает значение свойства `tile_offset_axis`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-8f3ed35f60a781"></a>

### `get_tile_offset_axis() → enum::TileSet.TileOffsetAxis`

[tile_set.cpp, строка 378](../source/scene/2f880a9dc947a7.html#f35)

Возвращает значение свойства `tile_offset_axis`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-6d52dd44b775cf"></a>

### `set_tile_size(size: Vector2i) → void`

[tile_set.cpp, строка 382](../source/scene/2f880a9dc947a7.html#f36)

Записывает значение свойства `tile_size`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-5ffdf72454e315"></a>

### `get_tile_size() → Vector2i`

[tile_set.cpp, строка 389](../source/scene/2f880a9dc947a7.html#f37)

Возвращает значение свойства `tile_size`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-1bee363bb12998"></a>

### `set_uv_clipping(uv_clipping: bool) → void`

[tile_set.cpp, строка 558](../source/scene/2f880a9dc947a7.html#f49)

Записывает значение свойства `uv_clipping`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-8316ba518a6d86"></a>

### `is_uv_clipping() → bool`

[tile_set.cpp, строка 566](../source/scene/2f880a9dc947a7.html#f50)

Возвращает значение свойства `uv_clipping`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/resources/2d/tile_set.cpp](../source/scene/2f880a9dc947a7.html)
- [scene/resources/2d/tile_set.h](../source/scene/0ac14a6474f663.html)
