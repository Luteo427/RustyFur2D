# NavigationPathQueryParameters2D

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/NavigationPathQueryParameters2D.xml)

Предоставляет параметры для запросов пути 2D-навигации.

Изменяя различные свойства этого объекта, такие как начальная и целевая позиция, вы можете настроить запросы пути к [NavigationServer2D](type-NavigationServer2D.md).

**experimental** 

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Руководства

- [Using NavigationPathQueryObjects](../manual/tutorials/navigation/navigation_using_navigationpathqueryobjects.html)

## Свойства

<a id="entry-a19612563f0671"></a>

### `excluded_regions`

Тип `RID[]` · Запись `set_excluded_regions` · Чтение `get_excluded_regions` · По умолчанию `[]`

Список [RID](type-RID.md) регионов, которые будут исключены из запроса пути. Используйте `NavigationRegion2D.get_rid`, чтобы получить [RID](type-RID.md), связанный с узлом [NavigationRegion2D](type-NavigationRegion2D.md).
**Примечание:** Возвращаемый массив копируется, и любые изменения в нем не обновят исходное значение свойства. Чтобы обновить значение, вам необходимо изменить возвращаемый массив, а затем снова задать его для свойства.

<a id="entry-4c41b97347d717"></a>

### `included_regions`

Тип `RID[]` · Запись `set_included_regions` · Чтение `get_included_regions` · По умолчанию `[]`

Список [RID](type-RID.md) регионов, которые будут включены в запрос пути. Используйте `NavigationRegion2D.get_rid`, чтобы получить [RID](type-RID.md), связанный с узлом [NavigationRegion2D](type-NavigationRegion2D.md). Если оставить пустым, будут включены все регионы. Если регион окажется и включенным, и исключенным одновременно, он будет исключен.
**Примечание:** Возвращаемый массив копируется, и любые изменения в нем не обновят исходное значение свойства. Чтобы обновить значение, вам необходимо изменить возвращаемый массив, а затем снова задать его для свойства.

<a id="entry-7dd1ec29568c13"></a>

### `map`

Тип `RID` · Запись `set_map` · Чтение `get_map` · По умолчанию `RID()`

Навигационная карта [RID](type-RID.md), используемая в запросе пути.

<a id="entry-34f522d8eb7620"></a>

### `metadata_flags`

Тип `int` · Запись `set_metadata_flags` · Чтение `get_metadata_flags` · Перечисление `NavigationPathQueryParameters2D.PathMetadataFlags` · Битовая маска `true` · По умолчанию `7`

Дополнительная информация для включения в навигационный путь.

<a id="entry-b034d4d78d1344"></a>

### `navigation_layers`

Тип `int` · Запись `set_navigation_layers` · Чтение `get_navigation_layers` · По умолчанию `1`

Слои навигации, которые будет использовать запрос (в виде битовой маски).

<a id="entry-3074e328eb2602"></a>

### `path_postprocessing`

Тип `int` · Запись `set_path_postprocessing` · Чтение `get_path_postprocessing` · Перечисление `NavigationPathQueryParameters2D.PathPostProcessing` · По умолчанию `0`

Постобработка пути, примененная к необработанному коридору пути, найденному `pathfinding_algorithm`.

<a id="entry-89d4b0a96dfd74"></a>

### `path_return_max_length`

Тип `float` · Запись `set_path_return_max_length` · Чтение `get_path_return_max_length` · По умолчанию `0.0`

Максимально допустимая длина возвращаемого пути в мировых единицах. При превышении этой длины путь будет обрезан. Значение `0` или ниже считается отключенным.

<a id="entry-0e34f8cbe4146c"></a>

### `path_return_max_radius`

Тип `float` · Запись `set_path_return_max_radius` · Чтение `get_path_return_max_radius` · По умолчанию `0.0`

Максимально допустимый радиус возвращаемого пути от начала пути (в мировых единицах). Путь будет обрезан при превышении этого радиуса. Значение `0` или ниже считается отключенным.
**Примечание:** При этом будет выполнена операция обрезания пути по окружности, при этом первая точка пути будет соответствовать центру окружности.

<a id="entry-026bdb1de8f7ff"></a>

### `path_search_max_distance`

Тип `float` · Запись `set_path_search_max_distance` · Чтение `get_path_search_max_distance` · По умолчанию `0.0`

Максимальное расстояние, на которое может отдалиться искомый полигон от начального полигона, прежде чем поиск пути отменит поиск пути к целевому полигону (возможно, недостижимому или очень удалённому). В этом случае поиск пути сбрасывается и строит путь от начального полигона до полигона, который был найден ближайшим к целевой позиции. Значение `0` или ниже считается неограниченным. В случае неограниченного значения поиск пути будет искать все полигоны, соединённые с начальным полигоном, пока не будет найден целевой полигон или пока не будут исчерпаны все доступные варианты поиска полигонов.

<a id="entry-bee1326cc51bfd"></a>

### `path_search_max_polygons`

Тип `int` · Запись `set_path_search_max_polygons` · Чтение `get_path_search_max_polygons` · По умолчанию `4096`

Максимальное количество полигонов, которые будут просмотрены до того, как поиск пути отменит поиск пути к целевому полигону (возможно, недостижимому или очень удалённому). В этом случае поиск пути сбрасывается и строит путь от начального полигона до полигона, который был найден ближайшим к целевой позиции. Значение `0` или меньше считается неограниченным. В случае неограниченного поиска пути поиск пути будет искать все полигоны, соединённые с начальным полигоном, пока не будет найден целевой полигон или пока не будут исчерпаны все доступные варианты поиска полигонов.

<a id="entry-9f41866c173c42"></a>

### `pathfinding_algorithm`

Тип `int` · Запись `set_pathfinding_algorithm` · Чтение `get_pathfinding_algorithm` · Перечисление `NavigationPathQueryParameters2D.PathfindingAlgorithm` · По умолчанию `0`

Алгоритм поиска пути, используемый в запросе пути.

<a id="entry-3d030083196e00"></a>

### `simplify_epsilon`

Тип `float` · Запись `set_simplify_epsilon` · Чтение `get_simplify_epsilon` · По умолчанию `0.0`

Величина упрощения пути в мировых единицах.

<a id="entry-f0ab143447c8a6"></a>

### `simplify_path`

Тип `bool` · Запись `set_simplify_path` · Чтение `get_simplify_path` · По умолчанию `false`

Если `true`, будет возвращена упрощенная версия пути с удаленными менее критическими точками пути. Степень упрощения контролируется `simplify_epsilon`. Упрощение использует вариант алгоритма Ramer-Douglas-Peucker для прореживания точек кривой.
Упрощение пути может быть полезно для смягчения различных проблем следования по пути, которые могут возникнуть с определенными типами агентов и поведением сценария. Например, «рулевое управление» или избегание в «открытых полях».

<a id="entry-7dca5e3ba95c54"></a>

### `start_position`

Тип `Vector2` · Запись `set_start_position` · Чтение `get_start_position` · По умолчанию `Vector2(0, 0)`

Начальная позиция поиска пути в глобальных координатах.

<a id="entry-3ad54a2658c234"></a>

### `target_position`

Тип `Vector2` · Запись `set_target_position` · Чтение `get_target_position` · По умолчанию `Vector2(0, 0)`

Положение цели поиска пути в глобальных координатах.

## Константы и перечисления

<a id="entry-289c2cd5658696"></a>

### `PATHFINDING_ALGORITHM_ASTAR`

Значение `0` · Перечисление `PathfindingAlgorithm`

Запрос пути использует алгоритм поиска пути A* по умолчанию.

<a id="entry-21bbb4154cbb2e"></a>

### `PATH_POSTPROCESSING_CORRIDORFUNNEL`

Значение `0` · Перечисление `PathPostProcessing`

Применяет алгоритм funnel к сырому коридору пути, найденному алгоритмом поиска пути. Это даст кратчайший возможный путь внутри коридора. Данная постобработка сильно зависит от структуры полигонов навигационной сетки и созданного коридора. Особенно в тайловых или сеточных разбиениях могут возникать искусственные углы при диагональном перемещении из-за неровного коридора пути, обусловленного формами ячеек.

<a id="entry-088133a5b2ed9d"></a>

### `PATH_POSTPROCESSING_EDGECENTERED`

Значение `1` · Перечисление `PathPostProcessing`

Центрирует каждую позицию пути в середине пройденного края полигона навигационной сетки. Это создает лучшие пути для макетов на основе тайлов или сетки, которые ограничивают движение центром ячеек.

<a id="entry-0fed44752ef5f5"></a>

### `PATH_POSTPROCESSING_NONE`

Значение `2` · Перечисление `PathPostProcessing`

Не применяет постобработку и возвращает необработанный коридор пути, найденный алгоритмом поиска пути.

<a id="entry-0bcfe8cb2e22ea"></a>

### `PATH_METADATA_INCLUDE_NONE`

Значение `0` · Перечисление `PathMetadataFlags` · Битовая маска `true`

Не включайте никаких дополнительных метаданных о возвращаемом пути.

<a id="entry-910e14a26e1715"></a>

### `PATH_METADATA_INCLUDE_TYPES`

Значение `1` · Перечисление `PathMetadataFlags` · Битовая маска `true`

Укажите тип навигационного примитива (регион или ссылка), через который проходит каждая точка пути.

<a id="entry-aecca064a39753"></a>

### `PATH_METADATA_INCLUDE_RIDS`

Значение `2` · Перечисление `PathMetadataFlags` · Битовая маска `true`

Включите [RID](type-RID.md) регионов и ссылок, через которые проходит каждая точка пути.

<a id="entry-7e4cc00a100978"></a>

### `PATH_METADATA_INCLUDE_OWNERS`

Значение `4` · Перечисление `PathMetadataFlags` · Битовая маска `true`

Включите `ObjectID` [Object](type-Object.md), которые управляют областями и связями, через которые проходит каждая точка пути.

<a id="entry-cff2e1b9bd3484"></a>

### `PATH_METADATA_INCLUDE_ALL`

Значение `7` · Перечисление `PathMetadataFlags` · Битовая маска `true`

Включите все доступные метаданные о возвращаемом пути.

## Дополнительные методы в дампе Windows

<a id="entry-1137c220ecf1e2"></a>

### `set_pathfinding_algorithm(pathfinding_algorithm: enum::NavigationPathQueryParameters2D.PathfindingAlgorithm) → void`

[navigation_path_query_parameters_2d.cpp, строка 36](../source/servers/22132b877fa3e5.html#f0)

Записывает значение свойства `pathfinding_algorithm`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-51e437ab41ccaf"></a>

### `get_pathfinding_algorithm() → enum::NavigationPathQueryParameters2D.PathfindingAlgorithm`

[navigation_path_query_parameters_2d.cpp, строка 40](../source/servers/22132b877fa3e5.html#f1)

Возвращает значение свойства `pathfinding_algorithm`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-4a58d4f6c8d338"></a>

### `set_path_postprocessing(path_postprocessing: enum::NavigationPathQueryParameters2D.PathPostProcessing) → void`

[navigation_path_query_parameters_2d.cpp, строка 44](../source/servers/22132b877fa3e5.html#f2)

Записывает значение свойства `path_postprocessing`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-f767f4e786f1b8"></a>

### `get_path_postprocessing() → enum::NavigationPathQueryParameters2D.PathPostProcessing`

[navigation_path_query_parameters_2d.cpp, строка 48](../source/servers/22132b877fa3e5.html#f3)

Возвращает значение свойства `path_postprocessing`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-9cb93025cacc31"></a>

### `set_map(map: RID) → void`

[navigation_path_query_parameters_2d.cpp, строка 52](../source/servers/22132b877fa3e5.html#f4)

Записывает значение свойства `map`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-f4f81618e12afc"></a>

### `get_map() → RID`

[navigation_path_query_parameters_2d.cpp, строка 56](../source/servers/22132b877fa3e5.html#f5)

Возвращает значение свойства `map`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-a6fc9aeac361b2"></a>

### `set_start_position(start_position: Vector2) → void`

[navigation_path_query_parameters_2d.cpp, строка 60](../source/servers/22132b877fa3e5.html#f6)

Записывает значение свойства `start_position`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-12fd957e5bce2c"></a>

### `get_start_position() → Vector2`

[navigation_path_query_parameters_2d.cpp, строка 64](../source/servers/22132b877fa3e5.html#f7)

Возвращает значение свойства `start_position`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-884c9b3cd77031"></a>

### `set_target_position(target_position: Vector2) → void`

[navigation_path_query_parameters_2d.cpp, строка 68](../source/servers/22132b877fa3e5.html#f8)

Записывает значение свойства `target_position`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-b9aa881a9d5e77"></a>

### `get_target_position() → Vector2`

[navigation_path_query_parameters_2d.cpp, строка 72](../source/servers/22132b877fa3e5.html#f9)

Возвращает значение свойства `target_position`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-796d851f76938d"></a>

### `set_navigation_layers(navigation_layers: int) → void`

[navigation_path_query_parameters_2d.cpp, строка 76](../source/servers/22132b877fa3e5.html#f10)

Записывает значение свойства `navigation_layers`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-fc8a7bd0b73049"></a>

### `get_navigation_layers() → int`

[navigation_path_query_parameters_2d.cpp, строка 80](../source/servers/22132b877fa3e5.html#f11)

Возвращает значение свойства `navigation_layers`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-08690fddabe45b"></a>

### `set_metadata_flags(flags: bitfield::NavigationPathQueryParameters2D.PathMetadataFlags) → void`

[navigation_path_query_parameters_2d.cpp, строка 84](../source/servers/22132b877fa3e5.html#f12)

Записывает значение свойства `metadata_flags`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-d42d3d5f72bce7"></a>

### `get_metadata_flags() → bitfield::NavigationPathQueryParameters2D.PathMetadataFlags`

[navigation_path_query_parameters_2d.cpp, строка 88](../source/servers/22132b877fa3e5.html#f13)

Возвращает значение свойства `metadata_flags`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-44a3a000a59c4a"></a>

### `set_simplify_path(enabled: bool) → void`

[navigation_path_query_parameters_2d.cpp, строка 92](../source/servers/22132b877fa3e5.html#f14)

Записывает значение свойства `simplify_path`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-c5448571d30e09"></a>

### `get_simplify_path() → bool`

[navigation_path_query_parameters_2d.cpp, строка 96](../source/servers/22132b877fa3e5.html#f15)

Возвращает значение свойства `simplify_path`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-87ac2c59090b17"></a>

### `set_simplify_epsilon(epsilon: float) → void`

[navigation_path_query_parameters_2d.cpp, строка 100](../source/servers/22132b877fa3e5.html#f16)

Записывает значение свойства `simplify_epsilon`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-cd3f14ae978396"></a>

### `get_simplify_epsilon() → float`

[navigation_path_query_parameters_2d.cpp, строка 104](../source/servers/22132b877fa3e5.html#f17)

Возвращает значение свойства `simplify_epsilon`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-9002c96797591a"></a>

### `set_included_regions(regions: typedarray::RID) → void`

[navigation_path_query_parameters_2d.cpp, строка 108](../source/servers/22132b877fa3e5.html#f18)

Записывает значение свойства `included_regions`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-b1ff90245a0318"></a>

### `get_included_regions() → typedarray::RID`

[navigation_path_query_parameters_2d.cpp, строка 115](../source/servers/22132b877fa3e5.html#f19)

Возвращает значение свойства `included_regions`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-078fa7aeb69b1d"></a>

### `set_excluded_regions(regions: typedarray::RID) → void`

[navigation_path_query_parameters_2d.cpp, строка 124](../source/servers/22132b877fa3e5.html#f20)

Записывает значение свойства `excluded_regions`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-0f7111a9eb5030"></a>

### `get_excluded_regions() → typedarray::RID`

[navigation_path_query_parameters_2d.cpp, строка 131](../source/servers/22132b877fa3e5.html#f21)

Возвращает значение свойства `excluded_regions`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-800cc3bb861d47"></a>

### `set_path_return_max_length(length: float) → void`

[navigation_path_query_parameters_2d.cpp, строка 140](../source/servers/22132b877fa3e5.html#f22)

Записывает значение свойства `path_return_max_length`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-92434c755b006d"></a>

### `get_path_return_max_length() → float`

[navigation_path_query_parameters_2d.cpp, строка 144](../source/servers/22132b877fa3e5.html#f23)

Возвращает значение свойства `path_return_max_length`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-fbc8abbfa836b2"></a>

### `set_path_return_max_radius(radius: float) → void`

[navigation_path_query_parameters_2d.cpp, строка 148](../source/servers/22132b877fa3e5.html#f24)

Записывает значение свойства `path_return_max_radius`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-c044ce2eabdddb"></a>

### `get_path_return_max_radius() → float`

[navigation_path_query_parameters_2d.cpp, строка 152](../source/servers/22132b877fa3e5.html#f25)

Возвращает значение свойства `path_return_max_radius`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-cf1be4400c692d"></a>

### `set_path_search_max_polygons(max_polygons: int) → void`

[navigation_path_query_parameters_2d.cpp, строка 156](../source/servers/22132b877fa3e5.html#f26)

Записывает значение свойства `path_search_max_polygons`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-fd465071bef317"></a>

### `get_path_search_max_polygons() → int`

[navigation_path_query_parameters_2d.cpp, строка 160](../source/servers/22132b877fa3e5.html#f27)

Возвращает значение свойства `path_search_max_polygons`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-16c4dbae11566c"></a>

### `set_path_search_max_distance(distance: float) → void`

[navigation_path_query_parameters_2d.cpp, строка 164](../source/servers/22132b877fa3e5.html#f28)

Записывает значение свойства `path_search_max_distance`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-e64a6a3e2e19d6"></a>

### `get_path_search_max_distance() → float`

[navigation_path_query_parameters_2d.cpp, строка 168](../source/servers/22132b877fa3e5.html#f29)

Возвращает значение свойства `path_search_max_distance`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [servers/navigation_2d/navigation_path_query_parameters_2d.cpp](../source/servers/22132b877fa3e5.html)
