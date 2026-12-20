# NavigationServer2D

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/NavigationServer2D.xml)

Серверный интерфейс для низкоуровневого доступа к 2D-навигации.

NavigationServer2D — это сервер, который обрабатывает навигационные карты, регионы и агентов. Он не обрабатывает навигацию A* из [AStar2D](type-AStar2D.md) или [AStarGrid2D](type-AStarGrid2D.md).
Карты делятся на регионы, которые состоят из навигационных полигонов. Вместе они определяют проходимую область в 2D-мире.
**Примечание:** Большинство изменений [NavigationServer2D](type-NavigationServer2D.md) вступают в силу после следующего физического кадра, а не немедленно. Это включает все изменения, внесенные в карты, регионы или агентов узлами, связанными с навигацией, в дереве сцены или выполненные через скрипты.
Чтобы два региона были соединены друг с другом, они должны иметь общее ребро. Ребро считается соединенным с другим, если обе его две вершины находятся на расстоянии меньшем, чем `edge_connection_margin` до вершины соответствующего другого ребра.
Вы можете назначить навигационные слои областям с помощью `NavigationServer2D.region_set_navigation_layers`, которые затем можно проверить при запросе пути с помощью `NavigationServer2D.map_get_path`. Это можно использовать для разрешения или запрета определенных областей для некоторых объектов.
Чтобы использовать систему избежания столкновений, вы можете использовать агентов. Вы можете установить целевую скорость агента, затем серверы отправят обратный вызов с измененной скоростью.
**Примечание:** Система избежания столкновений игнорирует области. Использование измененной скорости напрямую может переместить агента за пределы проходимой области. Это ограничение системы избежания столкновений, любая более сложная ситуация может потребовать использования физического движка.
Этот сервер отслеживает все вызовы и выполняет их во время фазы синхронизации. Это означает, что вы можете запросить любое изменение карты, используя любой поток, не беспокоясь.

**experimental** 

core · Создание экземпляра через ClassDB отключено

## Руководства

- [Using NavigationServer](../manual/tutorials/navigation/navigation_using_navigationservers.html)
- [Navigation Polygon 2D Demo](https://godotengine.org/asset-library/asset/2722)

## Методы

<a id="entry-2ac75f6dff2a18"></a>

### `agent_create() → RID`

Создает агента.

<a id="entry-82f7674ca7f50e"></a>

### `agent_get_avoidance_enabled(agent: RID) → bool`

Модификаторы `const`

Верните `true`, если указанный `agent` использует избегание (аннулирование).

<a id="entry-fe75e271391052"></a>

### `agent_get_avoidance_layers(agent: RID) → int`

Модификаторы `const`

Возвращает битовую маску `avoidance_layers` указанного `agent`.

<a id="entry-81d14af7105388"></a>

### `agent_get_avoidance_mask(agent: RID) → int`

Модификаторы `const`

Возвращает битовую маску `avoidance_mask` указанного `agent`.

<a id="entry-30315d7af70b35"></a>

### `agent_get_avoidance_priority(agent: RID) → float`

Модификаторы `const`

Возвращает `avoidance_priority` указанного `agent`.

<a id="entry-1ce98279f6cb64"></a>

### `agent_get_map(agent: RID) → RID`

Модификаторы `const`

Возвращает [RID](type-RID.md) навигационной карты , которой в данный момент назначен запрошенный `agent`.

<a id="entry-2938d273e6a016"></a>

### `agent_get_max_neighbors(agent: RID) → int`

Модификаторы `const`

Возвращает максимальное количество других агентов, которые указанный `agent` учитывает при навигации.

<a id="entry-51af23642fb693"></a>

### `agent_get_max_speed(agent: RID) → float`

Модификаторы `const`

Возвращает максимальную скорость указанного `agent`.

<a id="entry-c6ed8d7e512fae"></a>

### `agent_get_neighbor_distance(agent: RID) → float`

Модификаторы `const`

Возвращает максимальное расстояние до других агентов, которое указанный `agent` учитывает при навигации.

<a id="entry-ecec64c4ec44d5"></a>

### `agent_get_paused(agent: RID) → bool`

Модификаторы `const`

Возвращает `true`, если указанный `agent` приостановлен.

<a id="entry-cd2b2b36926dc9"></a>

### `agent_get_position(agent: RID) → Vector2`

Модификаторы `const`

Возвращает позицию указанного `agent` в мировом пространстве.

<a id="entry-495342c35b30e7"></a>

### `agent_get_radius(agent: RID) → float`

Модификаторы `const`

Возвращает радиус указанного `agent`.

<a id="entry-030a93c99705f0"></a>

### `agent_get_time_horizon_agents(agent: RID) → float`

Модификаторы `const`

Возвращает минимальное количество времени, в течение которого скорости указанного `agent`, вычисленные при моделировании, безопасны по отношению к другим агентам.

<a id="entry-96160dcf7ef123"></a>

### `agent_get_time_horizon_obstacles(agent: RID) → float`

Модификаторы `const`

Возвращает минимальное количество времени, в течение которого скорости указанного `agent`, вычисленные при моделировании, безопасны по отношению к статическим препятствиям для избегания.

<a id="entry-afd72640d90ce9"></a>

### `agent_get_velocity(agent: RID) → Vector2`

Модификаторы `const`

Возвращает скорость указанного `agent`.

<a id="entry-1da54654b6838e"></a>

### `agent_has_avoidance_callback(agent: RID) → bool`

Модификаторы `const`

Верните `true`, если указанный `agent` имеет обратный вызов для избегания.

<a id="entry-dbba002ff37c81"></a>

### `agent_is_map_changed(agent: RID) → bool`

Модификаторы `const`

Возвращает `true`, если карта была изменена в предыдущем кадре.

<a id="entry-00f2edd07e40e4"></a>

### `agent_set_avoidance_callback(agent: RID, callback: Callable) → void`

Устанавливает обратный вызов [Callable](type-Callable.md), который вызывается после каждого шага обработки избегания для `agent`. Вычисленный `safe_velocity` будет отправлен с сигналом объекту непосредственно перед физическими расчетами.
**Примечание:** Созданные обратные вызовы всегда обрабатываются независимо от состояния SceneTree, пока агент находится на навигационной карте и не освобожден. Чтобы отключить отправку обратного вызова от агента, снова используйте `agent_set_avoidance_callback` с пустым [Callable](type-Callable.md).

<a id="entry-260bb0096235ca"></a>

### `agent_set_avoidance_enabled(agent: RID, enabled: bool) → void`

Если `enabled` имеет значение `true`, указанный `agent` использует избегание.

<a id="entry-7045b991a66336"></a>

### `agent_set_avoidance_layers(agent: RID, layers: int) → void`

Установите битовую маску агента `avoidance_layers`.

<a id="entry-0584ee70ecc0a7"></a>

### `agent_set_avoidance_mask(agent: RID, mask: int) → void`

Установите битовую маску `avoidance_mask` агента.

<a id="entry-a206f0b3db01fb"></a>

### `agent_set_avoidance_priority(agent: RID, priority: float) → void`

Установите `avoidance_priority` агента с `priority` от 0,0 (самый низкий приоритет) до 1,0 (самый высокий приоритет).
Указанный `agent` не корректирует скорость для других агентов, которые соответствуют `avoidance_mask`, но имеют более низкий `avoidance_priority`. Это, в свою очередь, заставляет других агентов с более низким приоритетом корректировать свои скорости еще больше, чтобы избежать столкновения с этим агентом.

<a id="entry-2296f69dc7735c"></a>

### `agent_set_map(agent: RID, map: RID) → void`

Размещает агента на карте.

<a id="entry-7424b16e67b736"></a>

### `agent_set_max_neighbors(agent: RID, count: int) → void`

Устанавливает максимальное количество других агентов, которые агент учитывает при навигации. Чем больше это число, тем дольше время выполнения симуляции. Если число слишком мало, симуляция не будет безопасной.

<a id="entry-fb8d3ba31a92fe"></a>

### `agent_set_max_speed(agent: RID, max_speed: float) → void`

Устанавливает максимальную скорость агента. Должна быть положительной.

<a id="entry-b89e2a423be1d6"></a>

### `agent_set_neighbor_distance(agent: RID, distance: float) → void`

Устанавливает максимальное расстояние до других агентов, которое этот агент учитывает при навигации. Чем больше это число, тем дольше время выполнения симуляции. Если число слишком мало, симуляция не будет безопасной.

<a id="entry-0775dc226c067f"></a>

### `agent_set_paused(agent: RID, paused: bool) → void`

Если `paused` равно `true`, указанный `agent` не будет обработан. Например, он не будет рассчитывать скорости уклонения или получать обратные вызовы уклонения.

<a id="entry-d217a95490b477"></a>

### `agent_set_position(agent: RID, position: Vector2) → void`

Устанавливает положение агента в мировом пространстве.

<a id="entry-e816af518315c3"></a>

### `agent_set_radius(agent: RID, radius: float) → void`

Устанавливает радиус действия агента.

<a id="entry-a8ff3f436f9f89"></a>

### `agent_set_time_horizon_agents(agent: RID, time_horizon: float) → void`

Минимальное количество времени, в течение которого скорости агента, вычисленные симуляцией, безопасны по отношению к другим агентам. Чем больше это число, тем скорее этот агент отреагирует на присутствие других агентов, но тем меньше у него свободы в выборе своих скоростей. Слишком большое значение значительно замедлит движение агентов. Должно быть положительным.

<a id="entry-b670dbee2eadd4"></a>

### `agent_set_time_horizon_obstacles(agent: RID, time_horizon: float) → void`

Минимальное количество времени, в течение которого скорости агента, вычисленные симуляцией, безопасны относительно статических препятствий для избегания. Чем больше это число, тем скорее этот агент отреагирует на наличие статических препятствий для избегания, но тем меньше у этого агента свободы в выборе своих скоростей. Слишком большое значение значительно замедлит движение агентов. Должно быть положительным.

<a id="entry-422ff3bc77d689"></a>

### `agent_set_velocity(agent: RID, velocity: Vector2) → void`

Устанавливает `velocity` как новую желаемую скорость для указанного `agent`. Моделирование избегания попытается достичь этой скорости, если это возможно, но изменит ее, чтобы избежать столкновения с другими агентами и препятствиями. Когда агент телепортируется в новое положение далеко, используйте `agent_set_velocity_forced` вместо этого, чтобы сбросить внутреннее состояние скорости.

<a id="entry-004b08f014884d"></a>

### `agent_set_velocity_forced(agent: RID, velocity: Vector2) → void`

Заменяет внутреннюю скорость в моделировании избегания столкновений на `velocity` для указанного `agent`. Когда агент телепортируется в новое положение далеко, эта функция должна использоваться в том же кадре. При частом вызове эта функция может привести к застреванию агентов.

<a id="entry-b5d94aa4b8f85e"></a>

### `bake_from_source_geometry_data(navigation_polygon: NavigationPolygon, source_geometry_data: NavigationMeshSourceGeometryData2D, callback: Callable = Callable()) → void`

Запекает предоставленный `navigation_polygon` с данными из предоставленного `source_geometry_data`. После завершения процесса будет вызван необязательный `callback`.

<a id="entry-7282464768eaf4"></a>

### `bake_from_source_geometry_data_async(navigation_polygon: NavigationPolygon, source_geometry_data: NavigationMeshSourceGeometryData2D, callback: Callable = Callable()) → void`

Запекает предоставленный `navigation_polygon` с данными из предоставленного `source_geometry_data` как асинхронную задачу, работающую в фоновом потоке. После завершения процесса будет вызван необязательный `callback`.

<a id="entry-32a8063c42b8b4"></a>

### `free_rid(rid: RID) → void`

[navigation_server_2d.cpp, строка 294](../source/servers/a39199a5f11863.html#f5)

Уничтожает указанный RID.

<a id="entry-d3673ce783bec5"></a>

### `get_debug_enabled() → bool`

[navigation_server_2d.cpp, строка 334](../source/servers/a39199a5f11863.html#f8)

Модификаторы `const`

Возвращает `true`, когда NavigationServer включает отладку.

<a id="entry-53bdd4b4a109bc"></a>

### `get_maps() → RID[]`

Модификаторы `const`

Возвращает все созданные навигационные карты [RID](type-RID.md) на NavigationServer. Это возвращает как 2D, так и 3D созданные навигационные карты, поскольку между ними нет технического различия.

<a id="entry-e6479504dd2439"></a>

### `get_process_info(process_info: int) → int`

Модификаторы `const`

Аргумент `process_info` · Перечисление `NavigationServer2D.ProcessInfo`

Возвращает информацию о текущем состоянии NavigationServer.

<a id="entry-1edcbd2d7a0474"></a>

### `is_baking_navigation_polygon(navigation_polygon: NavigationPolygon) → bool`

Модификаторы `const`

Возвращает `true`, когда предоставленный навигационный полигон запекается в фоновом потоке.

<a id="entry-798ebed3cd9d93"></a>

### `link_create() → RID`

Создайте новую связь (Link) между двумя позициями на карте.

<a id="entry-c369458f3bb7c6"></a>

### `link_get_enabled(link: RID) → bool`

Модификаторы `const`

Возвращает `true`, если указанная `link` включена.

<a id="entry-b11f16e93dfbb1"></a>

### `link_get_end_position(link: RID) → Vector2`

Модификаторы `const`

Возвращает конечную позицию `link`.

<a id="entry-d8bd3bdfd5806f"></a>

### `link_get_enter_cost(link: RID) → float`

Модификаторы `const`

Возвращает входную стоимость этого `link`.

<a id="entry-e3da63e57221a3"></a>

### `link_get_iteration_id(link: RID) → int`

Модификаторы `const`

Возвращает текущий идентификатор итерации навигационной ссылки. Каждый раз, когда навигационная ссылка изменяется и синхронизируется, идентификатор итерации увеличивается. Идентификатор итерации `0` означает, что навигационная ссылка никогда не синхронизировалась.
**Примечание:** Идентификатор итерации вернется к `1` после достижения предела диапазона.

<a id="entry-c47789b320a235"></a>

### `link_get_map(link: RID) → RID`

Модификаторы `const`

Возвращает навигационную карту [RID](type-RID.md), которой в данный момент назначена запрошенная `link`.

<a id="entry-4df264994f400a"></a>

### `link_get_navigation_layers(link: RID) → int`

Модификаторы `const`

Возвращает слои навигации для этого `link`.

<a id="entry-44c707993200fd"></a>

### `link_get_owner_id(link: RID) → int`

Модификаторы `const`

Возвращает `ObjectID` объекта, который управляет этой ссылкой.

<a id="entry-695a581f4227a0"></a>

### `link_get_start_position(link: RID) → Vector2`

Модификаторы `const`

Возвращает начальную позицию этого `link`.

<a id="entry-8ad2b8cbcbc8bf"></a>

### `link_get_travel_cost(link: RID) → float`

Модификаторы `const`

Возвращает стоимость поездки по этому `link`.

<a id="entry-4293c067251239"></a>

### `link_is_bidirectional(link: RID) → bool`

Модификаторы `const`

Возвращает, можно ли перемещаться по `link` в обоих направлениях.

<a id="entry-b8808b31c8498d"></a>

### `link_set_bidirectional(link: RID, bidirectional: bool) → void`

Устанавливает, можно ли перемещаться по этой `link` в обоих направлениях.

<a id="entry-2f6eef61f3e94e"></a>

### `link_set_enabled(link: RID, enabled: bool) → void`

Если `enabled` имеет значение `true`, указанная `link` будет добавлена к текущей навигационной карте.

<a id="entry-f3ae3bd3d18169"></a>

### `link_set_end_position(link: RID, position: Vector2) → void`

Устанавливает позицию выхода для `link`.

<a id="entry-b38ee7bebd36cd"></a>

### `link_set_enter_cost(link: RID, enter_cost: float) → void`

Устанавливает `enter_cost` для этого `link`.

<a id="entry-08bf25c1eca35b"></a>

### `link_set_map(link: RID, map: RID) → void`

Устанавливает навигационную карту [RID](type-RID.md) для ссылки.

<a id="entry-f34f6de28726e8"></a>

### `link_set_navigation_layers(link: RID, navigation_layers: int) → void`

Установить навигационные слои ссылок. Это позволяет выбирать ссылки из запроса пути (при использовании `NavigationServer2D.map_get_path`).

<a id="entry-bba11d83ee500d"></a>

### `link_set_owner_id(link: RID, owner_id: int) → void`

Установите `ObjectID` объекта, который управляет этой ссылкой.

<a id="entry-99275a007b7013"></a>

### `link_set_start_position(link: RID, position: Vector2) → void`

Устанавливает позицию входа для этого `link`.

<a id="entry-17925dc117b493"></a>

### `link_set_travel_cost(link: RID, travel_cost: float) → void`

Устанавливает `travel_cost` для этого `link`.

<a id="entry-ca8be8a3a1c744"></a>

### `map_create() → RID`

Создайте новую карту.

<a id="entry-3095aaf6b90670"></a>

### `map_force_update(map: RID) → void`

Эта функция немедленно принудительно синхронизирует указанную навигационную `map` [RID](type-RID.md). По умолчанию навигационные карты синхронизируются только в конце каждого физического кадра. Эту функцию можно использовать для немедленного (пере)расчета всех навигационных сеток и связей регионов навигационной карты. Это позволяет немедленно запросить навигационный путь для измененной карты в том же кадре (несколько раз, если необходимо).
Из-за технических ограничений текущая очередь команд NavigationServer будет очищена. Это означает, что будут выполнены все уже поставленные в очередь команды обновления для этого физического кадра, даже те, которые предназначены для других карт, регионов и агентов, не являющихся частью указанной карты. Дорогостоящие вычисления навигационных сеток и связей регионов карты будут выполнены только для указанной карты. Другие карты получат обычную синхронизацию в конце физического кадра. Если указанная карта получит изменения после принудительного обновления, она также обновится снова, когда другие карты получат свое обновление.
Обработка уклонения и отправка сигналов `safe_velocity` не затрагивается этой функцией и продолжает происходить для всех карт и агентов в конце физического кадра.
**Примечание:** С большой силой приходит большая ответственность. Эту функцию должны использовать только пользователи, которые действительно знают, что они делают, и имеют на это вескую причину. Принудительное немедленное обновление навигационной карты требует блокировки NavigationServer и очистки всей очереди команд NavigationServer. Это может не только серьезно повлиять на производительность игры, но и привести к ошибкам, если использовать их ненадлежащим образом без особой дальновидности.

**deprecated** Этот метод больше не поддерживается, так как он несовместим с асинхронными обновлениями. Его можно использовать только в однопоточном контексте, на свой страх и риск.

<a id="entry-726aacb432c917"></a>

### `map_get_agents(map: RID) → RID[]`

Модификаторы `const`

Возвращает все навигационные агенты [RID](type-RID.md), которые в данный момент назначены запрошенной навигационной карте `map`.

<a id="entry-5933c59cc0b260"></a>

### `map_get_cell_size(map: RID) → float`

Модификаторы `const`

Возвращает размер ячейки карты, используемый для растеризации вершин навигационной сетки.

<a id="entry-4a5fbf1aa482ad"></a>

### `map_get_closest_point(map: RID, to_point: Vector2) → Vector2`

Модификаторы `const`

Возвращает точку поверхности навигационной сетки, ближайшую к указанному `to_point` на навигационной `map`.

<a id="entry-92c7366d7ca16c"></a>

### `map_get_closest_point_owner(map: RID, to_point: Vector2) → RID`

Модификаторы `const`

Возвращает точку поверхности навигационной сетки, ближайшую к указанному `to_point` на навигационной `map`.

<a id="entry-f9b65da16532d2"></a>

### `map_get_edge_connection_margin(map: RID) → float`

Модификаторы `const`

Возвращает границу соединения ребер карты. Грань соединения ребер — это расстояние, используемое для соединения двух регионов.

<a id="entry-236a0d007a15a9"></a>

### `map_get_iteration_id(map: RID) → int`

Модификаторы `const`

Возвращает текущий идентификатор итерации навигационной карты. Каждый раз, когда навигационная карта изменяется и синхронизируется, идентификатор итерации увеличивается. Идентификатор итерации 0 означает, что навигационная карта никогда не синхронизировалась.
**Примечание:** Идентификатор итерации вернется к 1 после достижения предела диапазона.

<a id="entry-2f77cd6e3f2f75"></a>

### `map_get_link_connection_radius(map: RID) → float`

Модификаторы `const`

Возвращает радиус соединения ссылок карты. Это расстояние является максимальным диапазоном, в котором любая ссылка будет искать полигоны навигационной сетки для соединения.

<a id="entry-d1a2dd077ef8bc"></a>

### `map_get_links(map: RID) → RID[]`

Модификаторы `const`

Возвращает все навигационные ссылки [RID](type-RID.md)-ов, которые в данный момент назначены запрошенной навигационной карте `map`.

<a id="entry-ecc7f24f8cf7df"></a>

### `map_get_merge_rasterizer_cell_scale(map: RID) → float`

Модификаторы `const`

Возвращает внутренний масштаб ячеек растеризатора слияния карты.

<a id="entry-9228b18615368d"></a>

### `map_get_obstacles(map: RID) → RID[]`

Модификаторы `const`

Возвращает все навигационные препятствия [RID](type-RID.md)-ов, которые в данный момент назначены запрошенной навигационной карте `map`.

<a id="entry-dad13c1f0841a8"></a>

### `map_get_path(map: RID, origin: Vector2, destination: Vector2, optimize: bool, navigation_layers: int = 1) → PackedVector2Array`

Возвращает путь навигации для достижения пункта назначения из исходной точки. `navigation_layers` — это битовая маска всех слоев навигации региона, которым разрешено находиться на пути.

<a id="entry-03584522655830"></a>

### `map_get_random_point(map: RID, navigation_layers: int, uniformly: bool) → Vector2`

Модификаторы `const`

Возвращает случайную позицию, выбранную из всех полигонов области карты с соответствующими `navigation_layers`.
Если `uniformly` равен `true`, все области карты, полигоны и грани взвешиваются по площади их поверхности (медленнее).
Если `uniformly` равен `false`, выбираются только случайная область и случайный полигон (быстрее).

<a id="entry-9f28f4d2e0d6ea"></a>

### `map_get_regions(map: RID) → RID[]`

Модификаторы `const`

Возвращает все регионы навигации [RID](type-RID.md), которые в данный момент назначены запрошенной навигационной карте `map`.

<a id="entry-ebb9a2a8898a70"></a>

### `map_get_use_async_iterations(map: RID) → bool`

Модификаторы `const`

Возвращает `true`, если синхронизация `map` использует асинхронный процесс, работающий в фоновом потоке.

<a id="entry-ff637e05752689"></a>

### `map_get_use_edge_connections(map: RID) → bool`

Модификаторы `const`

Возвращает информацию о том, позволяет ли навигационная `map` областям навигации использовать граничные соединения для соединения с другими областями навигации в непосредственной близости от границы граничного соединения навигационной карты.

<a id="entry-688a879886f15a"></a>

### `map_is_active(map: RID) → bool`

Модификаторы `const`

Возвращает `true`, если карта активна.

<a id="entry-a0ac74c7ce6dfb"></a>

### `map_set_active(map: RID, active: bool) → void`

Делает карту активной.

<a id="entry-83408114386767"></a>

### `map_set_cell_size(map: RID, cell_size: float) → void`

Устанавливает размер ячейки карты, используемый для растеризации вершин навигационной сетки. Должен совпадать с размером ячейки используемых навигационных сеток.

<a id="entry-3d4323aa5669a8"></a>

### `map_set_edge_connection_margin(map: RID, margin: float) → void`

Установите границу соединения краев карты, используемую для склеивания краев совместимых регионов.

<a id="entry-58898b9c71f157"></a>

### `map_set_link_connection_radius(map: RID, radius: float) → void`

Установите радиус соединения ссылок карты, используемый для соединения ссылок с навигационными полигонами.

<a id="entry-f065a0e915dca7"></a>

### `map_set_merge_rasterizer_cell_scale(map: RID, scale: float) → void`

Установите внутренний масштаб ячеек растеризатора слияния карты, используемый для управления чувствительностью слияния.

<a id="entry-f5914004ccc0ff"></a>

### `map_set_use_async_iterations(map: RID, enabled: bool) → void`

Если `enabled` имеет значение `true`, то синхронизация `map` использует асинхронный процесс, который выполняется в фоновом потоке.

<a id="entry-8008d1e21613f5"></a>

### `map_set_use_edge_connections(map: RID, enabled: bool) → void`

Установите использование краевого соединения навигации `map`. Если `enabled` равно `true`, навигационная карта позволяет навигационным регионам использовать краевые соединения для соединения с другими навигационными регионами в непосредственной близости от границы краевого соединения навигационной карты.

<a id="entry-893bbcd4e95c8d"></a>

### `obstacle_create() → RID`

Создает новое навигационное препятствие (obstacle).

<a id="entry-9033fc4d455e76"></a>

### `obstacle_get_avoidance_enabled(obstacle: RID) → bool`

Модификаторы `const`

Возвращает `true`, если для предоставленного `obstacle` включено уклонение.

<a id="entry-f49483e7ea6b20"></a>

### `obstacle_get_avoidance_layers(obstacle: RID) → int`

Модификаторы `const`

Возвращает битовую маску `avoidance_layers` указанного `obstacle`.

<a id="entry-3d873160a3144b"></a>

### `obstacle_get_map(obstacle: RID) → RID`

Модификаторы `const`

Возвращает навигационную карту [RID](type-RID.md), которой в данный момент назначен запрошенный `obstacle`.

<a id="entry-179226de6c8675"></a>

### `obstacle_get_paused(obstacle: RID) → bool`

Модификаторы `const`

Возвращает `true`, если указанное `obstacle` приостановлено.

<a id="entry-524f92ed95f115"></a>

### `obstacle_get_position(obstacle: RID) → Vector2`

Модификаторы `const`

Возвращает положение указанного `obstacle` в мировом пространстве.

<a id="entry-bec41c5f748164"></a>

### `obstacle_get_radius(obstacle: RID) → float`

Модификаторы `const`

Возвращает радиус указанного динамического `obstacle`.

<a id="entry-5386956a8f1b52"></a>

### `obstacle_get_velocity(obstacle: RID) → Vector2`

Модификаторы `const`

Возвращает скорость указанного динамического `obstacle`.

<a id="entry-2f264565ad9bf8"></a>

### `obstacle_get_vertices(obstacle: RID) → PackedVector2Array`

Модификаторы `const`

Возвращает вершины контура для указанного `obstacle`.

<a id="entry-a35ffdeb1c96c2"></a>

### `obstacle_set_avoidance_enabled(obstacle: RID, enabled: bool) → void`

Если `enabled` имеет значение `true`, предоставленный `obstacle` влияет на избегание с помощью агентов.

<a id="entry-791f180fb6f8a6"></a>

### `obstacle_set_avoidance_layers(obstacle: RID, layers: int) → void`

Установите битовую маску `avoidance_layers` препятствий.

<a id="entry-ffa4b0c3bd4de2"></a>

### `obstacle_set_map(obstacle: RID, map: RID) → void`

Устанавливает навигационную карту [RID](type-RID.md) для препятствия.

<a id="entry-c544a43f784a59"></a>

### `obstacle_set_paused(obstacle: RID, paused: bool) → void`

Если `paused` равно `true`, то указанный `obstacle` не будет обработан. Например, он больше не будет влиять на скорость уклонения.

<a id="entry-08470093876256"></a>

### `obstacle_set_position(obstacle: RID, position: Vector2) → void`

Устанавливает положение препятствия в мировом пространстве.

<a id="entry-53d08cd2931332"></a>

### `obstacle_set_radius(obstacle: RID, radius: float) → void`

Устанавливает радиус динамического препятствия.

<a id="entry-b28b3a5320cbe1"></a>

### `obstacle_set_velocity(obstacle: RID, velocity: Vector2) → void`

Устанавливает `velocity` для динамического `obstacle`. Позволяет другим агентам лучше предсказывать движение динамического препятствия. Работает только в сочетании с радиусом препятствия.

<a id="entry-76dc3111d4f0ed"></a>

### `obstacle_set_vertices(obstacle: RID, vertices: PackedVector2Array) → void`

Устанавливает вершины контура для препятствия. Если вершины закручены по часовой стрелке, агенты будут вталкиваться препятствием, в противном случае они будут выталкиваться.

<a id="entry-1f73343fc046fa"></a>

### `parse_source_geometry_data(navigation_polygon: NavigationPolygon, source_geometry_data: NavigationMeshSourceGeometryData2D, root_node: Node, callback: Callable = Callable()) → void`

Анализирует [SceneTree](type-SceneTree.md) на предмет исходной геометрии в соответствии со свойствами `navigation_polygon`. Обновляет предоставленный ресурс `source_geometry_data` полученными данными. Затем ресурс можно использовать для запекания навигационной сетки с помощью `bake_from_source_geometry_data`. После завершения процесса будет вызван необязательный `callback`.
**Примечание:** Эта функция должна запускаться в основном потоке или с отложенным вызовом, поскольку SceneTree не является потокобезопасным.
**Производительность:** Несмотря на удобство, чтение массивов данных из ресурсов [Mesh](type-Mesh.md) может отрицательно повлиять на частоту кадров. Данные должны быть получены от графического процессора, что задерживает [RenderingServer](type-RenderingServer.md) в процессе. Для производительности предпочтительнее использовать, например, формы столкновений или создавать массивы данных полностью в коде.

<a id="entry-cb9d0cddba8339"></a>

### `query_path(parameters: NavigationPathQueryParameters2D, result: NavigationPathQueryResult2D, callback: Callable = Callable()) → void`

Запрашивает путь в заданной навигационной карте. Начальная и конечная позиция, а также другие параметры определяются через [NavigationPathQueryParameters2D](type-NavigationPathQueryParameters2D.md). Обновляет предоставленный объект результата [NavigationPathQueryResult2D](type-NavigationPathQueryResult2D.md) путем среди других результатов, запрошенных запросом. После завершения процесса будет вызван необязательный `callback`.

<a id="entry-1dc23b54362b9a"></a>

### `region_create() → RID`

Создает новый регион.

<a id="entry-11a67dc1c5e128"></a>

### `region_get_bounds(region: RID) → Rect2`

Модификаторы `const`

Возвращает выровненный по осям прямоугольник для преобразованной навигационной сетки `region`.

<a id="entry-7ad6b7f19b3b5c"></a>

### `region_get_closest_point(region: RID, to_point: Vector2) → Vector2`

Модификаторы `const`

Возвращает точку поверхности навигационной сетки, ближайшую к указанному `to_point` в навигационной `region`.

<a id="entry-fe280c151a5a7e"></a>

### `region_get_connection_pathway_end(region: RID, connection: int) → Vector2`

Модификаторы `const`

Возвращает конечную точку соединения. `connection` — это индекс между 0 и возвращаемым значением `region_get_connections_count`.

<a id="entry-c8add73335038b"></a>

### `region_get_connection_pathway_start(region: RID, connection: int) → Vector2`

Модификаторы `const`

Возвращает начальную точку соединения. `connection` — это индекс между 0 и возвращаемым значением `region_get_connections_count`.

<a id="entry-0a978a91d1c1fd"></a>

### `region_get_connections_count(region: RID) → int`

Модификаторы `const`

Возвращает количество связей этого `region` с другими регионами на карте.

<a id="entry-13108401907088"></a>

### `region_get_enabled(region: RID) → bool`

Модификаторы `const`

Возвращает `true`, если указанный `region` включен.

<a id="entry-df6adc3fa11a38"></a>

### `region_get_enter_cost(region: RID) → float`

Модификаторы `const`

Возвращает стоимость входа для этого `region`.

<a id="entry-a32e3e7a50d530"></a>

### `region_get_iteration_id(region: RID) → int`

Модификаторы `const`

Возвращает текущий идентификатор итерации региона навигации. Каждый раз, когда регион навигации изменяется и синхронизируется, идентификатор итерации увеличивается. Идентификатор итерации `0` означает, что регион навигации никогда не синхронизировался.
**Примечание:** Идентификатор итерации вернется к `1` после достижения предела диапазона.

<a id="entry-537b1b7766c660"></a>

### `region_get_map(region: RID) → RID`

Модификаторы `const`

Возвращает навигационную карту [RID](type-RID.md), которой в данный момент назначен запрошенный `region`.

<a id="entry-4ca2524ab2f7b4"></a>

### `region_get_navigation_layers(region: RID) → int`

Модификаторы `const`

Возвращает навигационные слои региона.

<a id="entry-61949041dde557"></a>

### `region_get_owner_id(region: RID) → int`

Модификаторы `const`

Возвращает `ObjectID` объекта, который управляет этим регионом.

<a id="entry-6ef88308141d79"></a>

### `region_get_random_point(region: RID, navigation_layers: int, uniformly: bool) → Vector2`

Модификаторы `const`

Возвращает случайную позицию, выбранную из всех полигонов региона с соответствующим `navigation_layers`.
Если `uniformly` равен `true`, все полигоны региона и грани взвешиваются по площади их поверхности (медленнее).
Если `uniformly` равен `false`, выбираются только случайный полигон и грань (быстрее).

<a id="entry-904bdcc39c43d4"></a>

### `region_get_transform(region: RID) → Transform2D`

Модификаторы `const`

Возвращает глобальное преобразование этого `region`.

<a id="entry-6abf69a08c6f51"></a>

### `region_get_travel_cost(region: RID) → float`

Модификаторы `const`

Возвращает стоимость поездки в этом `region`.

<a id="entry-acbdd3e072a885"></a>

### `region_get_use_async_iterations(region: RID) → bool`

Модификаторы `const`

Возвращает `true`, если `region` использует асинхронный процесс синхронизации, работающий в фоновом потоке.

<a id="entry-504d7b3ac4d679"></a>

### `region_get_use_edge_connections(region: RID) → bool`

Модификаторы `const`

Возвращает значение, указывающее, настроена ли навигационная область `region` на использование краевых соединений для соединения с другими навигационными областями в непосредственной близости от границы краевого соединения навигационной карты.

<a id="entry-210f1d2005c355"></a>

### `region_owns_point(region: RID, point: Vector2) → bool`

Модификаторы `const`

Возвращает `true`, если предоставленная `point` в мировом пространстве в настоящее время принадлежит предоставленной навигации `region`. Владение в этом контексте означает, что одна из граней полигонов сетки навигации региона имеет возможное положение на самом близком расстоянии к этой точке по сравнению со всеми другими сетками навигации из других регионов навигации, которые также зарегистрированы на навигационной карте предоставленного региона.
Если несколько сеток навигации имеют положения на равном расстоянии, то навигационная область, полигоны которой обрабатываются первой, выигрывает право собственности. Полигоны обрабатываются в том же порядке, в котором навигационные области были зарегистрированы на NavigationServer.
**Примечание:** Если навигационные сетки из разных регионов навигации перекрываются (чего следует избегать в целом), результат может оказаться не таким, как ожидалось.

<a id="entry-ce27e67b5306c0"></a>

### `region_set_enabled(region: RID, enabled: bool) → void`

Если `enabled` имеет значение `true`, указанный `region` будет добавлен к текущей навигационной карте.

<a id="entry-4762779c51b395"></a>

### `region_set_enter_cost(region: RID, enter_cost: float) → void`

Устанавливает `enter_cost` для этого `region`.

<a id="entry-ad6767063905ce"></a>

### `region_set_map(region: RID, map: RID) → void`

Устанавливает карту региона.

<a id="entry-2876c51cc178bf"></a>

### `region_set_navigation_layers(region: RID, navigation_layers: int) → void`

Установить навигационные слои региона. Это позволяет выбирать регионы из запроса пути (при использовании `NavigationServer2D.map_get_path`).

<a id="entry-bb3331e9d06c2a"></a>

### `region_set_navigation_polygon(region: RID, navigation_polygon: NavigationPolygon) → void`

Устанавливает `navigation_polygon` для региона.

<a id="entry-01155377c8f7d6"></a>

### `region_set_owner_id(region: RID, owner_id: int) → void`

Установите `ObjectID` объекта, который управляет этим регионом.

<a id="entry-3f64712010e0e0"></a>

### `region_set_transform(region: RID, transform: Transform2D) → void`

Устанавливает глобальную трансформацию для региона.

<a id="entry-3109555a1da007"></a>

### `region_set_travel_cost(region: RID, travel_cost: float) → void`

Устанавливает `travel_cost` для этого `region`.

<a id="entry-656d6d406c47f4"></a>

### `region_set_use_async_iterations(region: RID, enabled: bool) → void`

Если `enabled` равно `true`, то `region` использует асинхронный процесс синхронизации, который выполняется в фоновом потоке.

<a id="entry-16a2339dbc4267"></a>

### `region_set_use_edge_connections(region: RID, enabled: bool) → void`

Если `enabled` имеет значение `true`, навигационный `region` будет использовать граничные соединения для соединения с другими навигационными областями в непосредственной близости от границы граничного соединения навигационной карты.

<a id="entry-81f6bc059fd77b"></a>

### `set_active(active: bool) → void`

Управляйте активацией этого сервера.

<a id="entry-f2073778ee839a"></a>

### `set_debug_enabled(enabled: bool) → void`

[navigation_server_2d.cpp, строка 316](../source/servers/a39199a5f11863.html#f7)

Если `true` включает режим отладки на NavigationServer.

<a id="entry-1629f81e65dfa7"></a>

### `simplify_path(path: PackedVector2Array, epsilon: float) → PackedVector2Array`

Возвращает упрощенную версию `path` с удаленными менее критическими точками пути. Величина упрощения указывается в единицах измерения мира и контролируется `epsilon`. Упрощение использует вариант алгоритма Рамера-Дугласа-Пейкера для прореживания точек кривой.
Упрощение пути может быть полезно для смягчения различных проблем следования пути, которые могут возникнуть с определенными типами агентов и поведением сценария. Например, «рулевые» агенты или избегание в «открытых полях».

<a id="entry-9fca2fd9fc33c0"></a>

### `source_geometry_parser_create() → RID`

[navigation_server_2d.cpp, строка 281](../source/servers/a39199a5f11863.html#f4)

Создает новый источник парсера геометрии. Если [Callable](type-Callable.md) установлен для парсера с `source_geometry_parser_set_callback`, обратный вызов будет вызван для каждого отдельного узла, который анализируется всякий раз, когда используется `parse_source_geometry_data`.

<a id="entry-9cd2d341f374fc"></a>

### `source_geometry_parser_set_callback(parser: RID, callback: Callable) → void`

[navigation_server_2d.cpp, строка 307](../source/servers/a39199a5f11863.html#f6)

Устанавливает `callback` [Callable](type-Callable.md) для конкретной исходной геометрии `parser`. [Callable](type-Callable.md) получит вызов со следующими параметрами:
- `navigation_mesh` - Ссылка [NavigationPolygon](type-NavigationPolygon.md), используемая для определения настроек анализа. НЕ редактируйте и не добавляйте напрямую в навигационную сетку.
- `source_geometry_data` - Ссылка [NavigationMeshSourceGeometryData2D](type-NavigationMeshSourceGeometryData2D.md). Добавьте пользовательскую исходную геометрию для запекания навигационной сетки к этому объекту.
- `node` - [Node](type-Node.md), который анализируется.

## Сигналы

<a id="entry-8feb38dac5f42f"></a>

### `avoidance_debug_changed()`

Выдается при изменении настроек отладки избегания. Доступно только в отладочных сборках.

<a id="entry-fbfe9be6211c5e"></a>

### `map_changed(map: RID)`

Выдается при обновлении навигационной карты, при перемещении или изменении региона.

<a id="entry-ced4f54ac94450"></a>

### `navigation_debug_changed()`

Выдается при изменении настроек отладки навигации. Доступно только в отладочных сборках.

## Константы и перечисления

<a id="entry-e6c203539688d2"></a>

### `INFO_ACTIVE_MAPS`

Значение `0` · Перечисление `ProcessInfo`

Константа для получения количества активных навигационных карт.

<a id="entry-e9e00881742df6"></a>

### `INFO_REGION_COUNT`

Значение `1` · Перечисление `ProcessInfo`

Константа для получения количества активных навигационных регионов.

<a id="entry-bb63b90d90d390"></a>

### `INFO_AGENT_COUNT`

Значение `2` · Перечисление `ProcessInfo`

Константа для получения количества активных навигационных агентов, обрабатывающих избегание.

<a id="entry-47712cfcbdedbe"></a>

### `INFO_LINK_COUNT`

Значение `3` · Перечисление `ProcessInfo`

Константа для получения количества активных навигационных ссылок.

<a id="entry-2cedb567005468"></a>

### `INFO_POLYGON_COUNT`

Значение `4` · Перечисление `ProcessInfo`

Константа для получения количества полигонов навигационной сетки.

<a id="entry-7fe01dca9dd478"></a>

### `INFO_EDGE_COUNT`

Значение `5` · Перечисление `ProcessInfo`

Константа для получения количества ребер полигона навигационной сетки.

<a id="entry-746e420aacacb0"></a>

### `INFO_EDGE_MERGE_COUNT`

Значение `6` · Перечисление `ProcessInfo`

Константа для получения количества ребер полигонов навигационной сетки, которые были объединены из-за перекрытия ключей ребер.

<a id="entry-6c32ed96872a91"></a>

### `INFO_EDGE_CONNECTION_COUNT`

Значение `7` · Перечисление `ProcessInfo`

Константа для получения количества ребер полигонов навигационной сетки, которые считаются связанными по близости ребер.

<a id="entry-c76ace96111da0"></a>

### `INFO_EDGE_FREE_COUNT`

Значение `8` · Перечисление `ProcessInfo`

Константа для получения количества ребер полигонов навигационной сетки, которые не удалось объединить, но которые все еще могут быть соединены близостью ребер или связями.

<a id="entry-5a065aa4bcdd45"></a>

### `INFO_OBSTACLE_COUNT`

Значение `9` · Перечисление `ProcessInfo`

Константа для получения количества активных навигационных препятствий.

## Реализация в исходниках

- [servers/navigation_2d/navigation_server_2d.compat.inc](../source/servers/02c7d6090380fd.html)
- [servers/navigation_2d/navigation_server_2d.cpp](../source/servers/a39199a5f11863.html)
- [servers/navigation_2d/navigation_server_2d.h](../source/servers/4116bf2a3cd98c.html)
