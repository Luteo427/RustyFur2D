# NavigationAgent3D

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Node](type-Node.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/NavigationAgent3D.xml)

3D-агент, используемый для поиска пути к нужному месту с обходом препятствий.

3D-агент, используемый для поиска пути к заданной позиции с избеганием статических и динамических препятствий. Этот расчёт может использоваться родительским узлом для динамического перемещения по пути. Для корректной работы требуются навигационные данные.
Динамические препятствия обходят с помощью функции предотвращения столкновений RVO. Избегание вычисляется до физических процессов, поэтому информацию о поиске пути можно безопасно использовать на этапе физических процессов.
**Примечание:** После установки свойства `target_position` метод `get_next_path_position` необходимо использовать один раз в каждом кадре физики для обновления внутренней логики пути навигационного агента. Возвращаемая им позиция вектора должна использоваться в качестве следующей позиции движения для родительского узла агента.
**Примечание:** Некоторые методы этого класса, такие как `get_next_path_position`, могут инициировать новый расчёт пути. Вызов этих методов в обратном вызове сигнала агента, например, `waypoint_reached`, может привести к бесконечной рекурсии. Рекомендуется вызывать эти методы на этапе физики или, в качестве альтернативы, откладывать их вызов до конца кадра (см. `Object.call_deferred` или `Object.CONNECT_DEFERRED`).

**experimental** 

core · Создание экземпляра через ClassDB доступно

## Руководства

- [Using NavigationAgents](../manual/tutorials/navigation/navigation_using_navigationagents.html)

## Методы

<a id="entry-e1817e177f85b7"></a>

### `distance_to_target() → float`

[navigation_agent_3d.cpp, строка 735](../source/scene/34f30c4c3fc756.html#f50)

Модификаторы `const`

Возвращает расстояние до целевой позиции, используя глобальную позицию агента. Пользователь должен установить `target_position`, чтобы это было точным.

<a id="entry-ef7292bb25fb93"></a>

### `get_avoidance_layer_value(layer_number: int) → bool`

[navigation_agent_3d.cpp, строка 1037](../source/scene/34f30c4c3fc756.html#f76)

Модификаторы `const`

Возвращает, включен ли указанный слой битовой маски `avoidance_layers`, учитывая `layer_number` от 1 до 32.

<a id="entry-4bf27aaf91b405"></a>

### `get_avoidance_mask_value(mask_number: int) → bool`

[navigation_agent_3d.cpp, строка 1055](../source/scene/34f30c4c3fc756.html#f78)

Модификаторы `const`

Возвращает, включена ли указанная маска битовой маски `avoidance_mask`, если задан `mask_number` от 1 до 32.

<a id="entry-8a1c9447b49f06"></a>

### `get_current_navigation_path() → PackedVector3Array`

[navigation_agent_3d.h, строка 233](../source/scene/323d14822a1eb4.html#f16)

Модификаторы `const`

Возвращает текущий путь этого агента от начала до конца в глобальных координатах. Путь обновляется только при изменении целевой позиции или при необходимости повторного пути агента. Массив путей не предназначен для использования при прямом движении по пути, так как у агента есть собственная внутренняя логика пути, которая будет изменена при изменении массива путей вручную. Используйте предполагаемый `get_next_path_position` один раз в каждом физическом кадре, чтобы получить следующую точку пути для движения агентов, так как эта функция также обновляет внутреннюю логику пути.

<a id="entry-c76e421701e6b1"></a>

### `get_current_navigation_path_index() → int`

[navigation_agent_3d.h, строка 235](../source/scene/323d14822a1eb4.html#f17)

Модификаторы `const`

Возвращает индекс, по которому в данный момент находится агент в массиве [PackedVector3Array](type-PackedVector3Array.md) пути навигации.

<a id="entry-3cde22df6cae19"></a>

### `get_current_navigation_result() → NavigationPathQueryResult3D`

[navigation_agent_3d.h, строка 231](../source/scene/323d14822a1eb4.html#f15)

Модификаторы `const`

Возвращает результат запроса пути, по которому в данный момент следует агент.

<a id="entry-53a942454738d2"></a>

### `get_final_position() → Vector3`

[navigation_agent_3d.cpp, строка 758](../source/scene/34f30c4c3fc756.html#f55)

Возвращает достижимую конечную позицию текущего навигационного пути в глобальных координатах. Эта позиция может измениться, если агенту необходимо обновить навигационный путь, что заставляет агента испускать сигнал `path_changed`.

<a id="entry-cfa6a03e0ddb90"></a>

### `get_navigation_layer_value(layer_number: int) → bool`

[navigation_agent_3d.cpp, строка 481](../source/scene/34f30c4c3fc756.html#f13)

Модификаторы `const`

Возвращает, включен ли указанный слой битовой маски `navigation_layers`, учитывая `layer_number` от 1 до 32.

<a id="entry-a53dad11e5eb12"></a>

### `get_navigation_map() → RID`

[navigation_agent_3d.cpp, строка 586](../source/scene/34f30c4c3fc756.html#f31)

Модификаторы `const`

Возвращает [RID](type-RID.md) навигационной карты для этого узла NavigationAgent. Эта функция всегда возвращает набор карт на узле NavigationAgent, а не карту абстрактного агента на NavigationServer. Если карта агента изменяется напрямую с помощью API NavigationServer, узел NavigationAgent не будет знать об изменении карты. Используйте `set_navigation_map` для изменения навигационной карты для NavigationAgent, а также для обновления агента на NavigationServer.

<a id="entry-796a53465d05bd"></a>

### `get_next_path_position() → Vector3`

[navigation_agent_3d.cpp, строка 723](../source/scene/34f30c4c3fc756.html#f49)

Возвращает следующую позицию в глобальных координатах, в которую можно переместиться, убедившись, что на пути нет статических объектов. Если у агента нет пути навигации, он вернет позицию родителя агента. Использование этой функции один раз в каждом кадре физики требуется для обновления внутренней логики пути NavigationAgent.

<a id="entry-8c93103a9becee"></a>

### `get_path_length() → float`

[navigation_agent_3d.cpp, строка 561](../source/scene/34f30c4c3fc756.html#f28)

Модификаторы `const`

Возвращает длину текущего вычисленного пути. Возвращаемое значение — `0.0`, если путь всё ещё вычисляется или вычисление ещё не было запрошено.

<a id="entry-4824f8ab28bb94"></a>

### `get_rid() → RID`

[navigation_agent_3d.h, строка 136](../source/scene/323d14822a1eb4.html#f0)

Модификаторы `const`

Возвращает [RID](type-RID.md) этого агента на [NavigationServer3D](type-NavigationServer3D.md).

<a id="entry-c09aad26cb79c2"></a>

### `is_navigation_finished() → bool`

[navigation_agent_3d.cpp, строка 753](../source/scene/34f30c4c3fc756.html#f54)

Возвращает `true`, если навигация агента завершена. Если цель достижима, навигация завершается, когда цель достигнута. Если цель недостижима, навигация завершается, когда достигнута последняя точка маршрута пути.
**Примечание:** В то время как `true` будет прекращать вызывать функции обновления, такие как `get_next_path_position`. Это позволяет избежать дрожания стоящего агента из-за вызова повторяющихся обновлений пути.

<a id="entry-1ce8fa2d81f43a"></a>

### `is_target_reachable() → bool`

[navigation_agent_3d.cpp, строка 744](../source/scene/34f30c4c3fc756.html#f52)

Возвращает `true` , если `get_final_position` находится в пределах `target_desired_distance` от `target_position`.

<a id="entry-117f34cb0b13db"></a>

### `is_target_reached() → bool`

[navigation_agent_3d.cpp, строка 740](../source/scene/34f30c4c3fc756.html#f51)

Модификаторы `const`

Возвращает `true`, если агент достиг цели, т. е. агент переместился в пределах `target_desired_distance` от `target_position`. Не всегда возможно достичь цели, но всегда должно быть возможно достичь конечной позиции. См. `get_final_position`.

<a id="entry-f2d9c2560dc2bb"></a>

### `set_avoidance_layer_value(layer_number: int, value: bool) → void`

[navigation_agent_3d.cpp, строка 1025](../source/scene/34f30c4c3fc756.html#f75)

На основе `value` включает или отключает указанный слой в битовой маске `avoidance_layers`, учитывая `layer_number` от 1 до 32.

<a id="entry-83e94482423bae"></a>

### `set_avoidance_mask_value(mask_number: int, value: bool) → void`

[navigation_agent_3d.cpp, строка 1043](../source/scene/34f30c4c3fc756.html#f77)

На основе `value` включает или отключает указанную маску в битовой маске `avoidance_mask`, учитывая `mask_number` от 1 до 32.

<a id="entry-2e28b7983b1248"></a>

### `set_navigation_layer_value(layer_number: int, value: bool) → void`

[navigation_agent_3d.cpp, строка 469](../source/scene/34f30c4c3fc756.html#f12)

На основе `value` включает или отключает указанный слой в битовой маске `navigation_layers`, учитывая `layer_number` от 1 до 32.

<a id="entry-70fdbfc03473fb"></a>

### `set_navigation_map(navigation_map: RID) → void`

[navigation_agent_3d.cpp, строка 573](../source/scene/34f30c4c3fc756.html#f30)

Устанавливает [RID](type-RID.md) навигационной карты, которую должен использовать этот узел NavigationAgent, а также обновляет `agent` на NavigationServer.

<a id="entry-071e6188776e10"></a>

### `set_velocity_forced(velocity: Vector3) → void`

[navigation_agent_3d.cpp, строка 771](../source/scene/34f30c4c3fc756.html#f57)

Заменяет внутреннюю скорость в моделировании избегания столкновений на `velocity`. Когда агент телепортируется в новое положение, эта функция должна использоваться в том же кадре. При частом вызове эта функция может привести к застреванию агентов.

## Свойства

<a id="entry-7819797092d45b"></a>

### `avoidance_enabled`

Тип `bool` · Запись `set_avoidance_enabled` · Чтение `get_avoidance_enabled` · По умолчанию `false`

Если `true`, агент регистрируется для обратного вызова избегания RVO на [NavigationServer3D](type-NavigationServer3D.md). Когда `velocity` задано и обработка завершена, `safe_velocity` Vector3 принимается с сигнальным соединением на `velocity_computed`. Обработка избегания со многими зарегистрированными агентами имеет значительные затраты производительности и должна быть включена только для агентов, которым это в данный момент требуется.

<a id="entry-fcbcc62583aaca"></a>

### `avoidance_layers`

Тип `int` · Запись `set_avoidance_layers` · Чтение `get_avoidance_layers` · По умолчанию `1`

Битовое поле, определяющее слои избегания для этого NavigationAgent. Другие агенты с соответствующим битом в `avoidance_mask` будут избегать этого агента.

<a id="entry-c67557d4167d60"></a>

### `avoidance_mask`

Тип `int` · Запись `set_avoidance_mask` · Чтение `get_avoidance_mask` · По умолчанию `1`

Битовое поле, определяющее, какие еще агенты избегания и препятствия этот NavigationAgent будет избегать, если бит соответствует хотя бы одному из их `avoidance_layers`.

<a id="entry-1f79390a8680a4"></a>

### `avoidance_priority`

Тип `float` · Запись `set_avoidance_priority` · Чтение `get_avoidance_priority` · По умолчанию `1.0`

Агент не корректирует скорость для других агентов, которые соответствуют `avoidance_mask`, но имеют более низкий `avoidance_priority`. Это, в свою очередь, заставляет других агентов с более низким приоритетом корректировать свои скорости еще больше, чтобы избежать столкновения с этим агентом.

<a id="entry-fb42a8645d645e"></a>

### `debug_enabled`

Тип `bool` · Запись `set_debug_enabled` · Чтение `get_debug_enabled` · По умолчанию `false`

Если `true`, отображаются визуальные отладочные данные для этого агента.

<a id="entry-b168e44c691d77"></a>

### `debug_path_custom_color`

Тип `Color` · Запись `set_debug_path_custom_color` · Чтение `get_debug_path_custom_color` · По умолчанию `Color(1, 1, 1, 1)`

Если `debug_use_custom` равен `true`, то этот цвет используется для этого агента вместо глобального цвета.

<a id="entry-7bc1bac7533e7c"></a>

### `debug_path_custom_point_size`

Тип `float` · Запись `set_debug_path_custom_point_size` · Чтение `get_debug_path_custom_point_size` · По умолчанию `4.0`

Если `debug_use_custom` равен `true`, то для рендеринга точек пути этого агента, вместо глобального размера точки, используется этот растеризованный размер точки.

<a id="entry-17360c7adc8f48"></a>

### `debug_use_custom`

Тип `bool` · Запись `set_debug_use_custom` · Чтение `get_debug_use_custom` · По умолчанию `false`

Если `true`, то вместо глобального цвета используется определенный `debug_path_custom_color` для этого агента.

<a id="entry-9bd173d2272e61"></a>

### `height`

Тип `float` · Запись `set_height` · Чтение `get_height` · По умолчанию `1.0`

Высота агента избегания. Агенты будут игнорировать других агентов или препятствия, которые находятся выше или ниже их текущего положения + высота в 2D-избегании. Ничего не делает в 3D-избегании, которое использует только радиусные сферы.

<a id="entry-4c9fef3ce93ab0"></a>

### `keep_y_velocity`

Тип `bool` · Запись `set_keep_y_velocity` · Чтение `get_keep_y_velocity` · По умолчанию `true`

Если `true`, и агент использует 2D-избегание, он запомнит заданную скорость оси Y и повторно применит ее после шага избегания. В то время как 2D-избегание не имеет оси Y и моделирует на плоской плоскости, эта настройка может помочь смягчить наиболее очевидное отсечение на неровной 3D-геометрии.

<a id="entry-f2d04a872401e9"></a>

### `max_neighbors`

Тип `int` · Запись `set_max_neighbors` · Чтение `get_max_neighbors` · По умолчанию `10`

Максимальное количество соседей, которых может учитывать агент.

<a id="entry-bffefb069bfd22"></a>

### `max_speed`

Тип `float` · Запись `set_max_speed` · Чтение `get_max_speed` · По умолчанию `10.0`

Максимальная скорость, с которой может двигаться агент.

<a id="entry-b034d4d78d1344"></a>

### `navigation_layers`

Тип `int` · Запись `set_navigation_layers` · Чтение `get_navigation_layers` · По умолчанию `1`

Битовое поле, определяющее, какие навигационные слои навигационных регионов этот агент будет использовать для расчета пути. Изменение его во время выполнения очистит текущий навигационный путь и сгенерирует новый, в соответствии с новыми навигационными слоями.

<a id="entry-20988a73593f42"></a>

### `neighbor_distance`

Тип `float` · Запись `set_neighbor_distance` · Чтение `get_neighbor_distance` · По умолчанию `50.0`

Расстояние для поиска других агентов.

<a id="entry-7accc6b62aeed5"></a>

### `path_desired_distance`

Тип `float` · Запись `set_path_desired_distance` · Чтение `get_path_desired_distance` · По умолчанию `1.0`

Порог расстояния, по которому точка пути считается достигнутой. Это позволяет агентам не попадать точно в точку пути на пути, а только достигать ее общей области. Если это значение установлено слишком высоким, NavigationAgent будет пропускать точки на пути, что может привести к выходу из навигационной сетки. Если это значение установлено слишком низким, NavigationAgent застрянет в цикле повторного пути, поскольку он будет постоянно превышать расстояние до следующей точки при каждом обновлении физического кадра.

<a id="entry-8bba2963076b08"></a>

### `path_height_offset`

Тип `float` · Запись `set_path_height_offset` · Чтение `get_path_height_offset` · По умолчанию `0.0`

Смещение высоты вычитается из значения оси Y любой позиции векторного пути для этого NavigationAgent. Смещение высоты NavigationAgent не изменяет и не влияет на навигационную сетку или результат запроса поиска пути. Для поддержки агентов разного размера требуются дополнительные навигационные карты, использующие регионы с навигационными сетками, которые разработчик запекал с соответствующими значениями радиуса или высоты агента.

<a id="entry-1267c9e06f506a"></a>

### `path_max_distance`

Тип `float` · Запись `set_path_max_distance` · Чтение `get_path_max_distance` · По умолчанию `5.0`

Максимальное расстояние, на которое агент может отойти от идеального пути до конечной позиции. Это может произойти из-за попыток избежать столкновений. При превышении максимального расстояния он пересчитывает идеальный путь.

<a id="entry-7082b353b7ca67"></a>

### `path_metadata_flags`

Тип `int` · Запись `set_path_metadata_flags` · Чтение `get_path_metadata_flags` · Перечисление `NavigationPathQueryParameters3D.PathMetadataFlags` · Битовая маска `true` · По умолчанию `7`

Дополнительная информация для возврата по пути навигации.

<a id="entry-3074e328eb2602"></a>

### `path_postprocessing`

Тип `int` · Запись `set_path_postprocessing` · Чтение `get_path_postprocessing` · Перечисление `NavigationPathQueryParameters3D.PathPostProcessing` · По умолчанию `0`

Постобработка пути, примененная к необработанному коридору пути, найденному `pathfinding_algorithm`.

<a id="entry-89d4b0a96dfd74"></a>

### `path_return_max_length`

Тип `float` · Запись `set_path_return_max_length` · Чтение `get_path_return_max_length` · По умолчанию `0.0`

Максимально допустимая длина возвращаемого пути в мировых единицах. При превышении этой длины путь будет обрезан.

<a id="entry-0e34f8cbe4146c"></a>

### `path_return_max_radius`

Тип `float` · Запись `set_path_return_max_radius` · Чтение `get_path_return_max_radius` · По умолчанию `0.0`

Максимально допустимый радиус возвращаемого пути от начала пути в мировых единицах. При превышении этого радиуса путь будет обрезан. По сравнению с `path_return_max_length`, это позволяет агенту пройти значительно больше, если ему потребуется обойти угол.
**Примечание:** При этом будет выполнено обрезание сферы с учётом только фактических точек пути навигационной сетки, при этом первая точка пути будет находиться в центре сферы.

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

Тип `int` · Запись `set_pathfinding_algorithm` · Чтение `get_pathfinding_algorithm` · Перечисление `NavigationPathQueryParameters3D.PathfindingAlgorithm` · По умолчанию `0`

Алгоритм поиска пути, используемый в запросе пути.

<a id="entry-51637eaa445c09"></a>

### `radius`

Тип `float` · Запись `set_radius` · Чтение `get_radius` · По умолчанию `0.5`

Радиус агента избегания. Это «тело» агента избегания, а не начальный радиус маневра избегания (который контролируется `neighbor_distance`).
Не влияет на обычный поиск пути. Чтобы изменить радиус поиска пути актера, запеките ресурсы [NavigationMesh](type-NavigationMesh.md) с другим свойством `NavigationMesh.agent_radius` и используйте разные навигационные карты для каждого размера актера.

<a id="entry-3d030083196e00"></a>

### `simplify_epsilon`

Тип `float` · Запись `set_simplify_epsilon` · Чтение `get_simplify_epsilon` · По умолчанию `0.0`

Величина упрощения пути в мировых единицах.

<a id="entry-f0ab143447c8a6"></a>

### `simplify_path`

Тип `bool` · Запись `set_simplify_path` · Чтение `get_simplify_path` · По умолчанию `false`

Если `true`, будет возвращена упрощенная версия пути с удаленными менее критическими точками пути. Степень упрощения контролируется `simplify_epsilon`. Упрощение использует вариант алгоритма Ramer-Douglas-Peucker для прореживания точек кривой.
Упрощение пути может быть полезно для смягчения различных проблем следования по пути, которые могут возникнуть с определенными типами агентов и поведением сценария. Например, «рулевое управление» или избегание в «открытых полях».

<a id="entry-53a1317d01349e"></a>

### `target_desired_distance`

Тип `float` · Запись `set_target_desired_distance` · Чтение `get_target_desired_distance` · По умолчанию `1.0`

Порог расстояния до цели считается достигнутым. При достижении цели выдается `target_reached` и навигация завершается (см. `is_navigation_finished` и `navigation_finished`).
Вы можете сделать навигацию завершенной раньше, установив это свойство на значение большее, чем `path_desired_distance` (навигация завершится до достижения последней точки маршрута).
Вы также можете сделать навигацию завершенной ближе к цели, чем каждая индивидуальная позиция пути, установив это свойство на значение меньшее, чем `path_desired_distance` (навигация не завершится немедленно при достижении последней точки маршрута). Однако, если заданное значение слишком низкое, агент застрянет в цикле повторного пути, поскольку он будет постоянно превышать расстояние до цели при каждом обновлении физического кадра.

<a id="entry-3ad54a2658c234"></a>

### `target_position`

Тип `Vector3` · Запись `set_target_position` · Чтение `get_target_position` · По умолчанию `Vector3(0, 0, 0)`

Если установлено, то у NavigationServer запрашивается новый путь навигации от текущей позиции агента до `target_position`.

<a id="entry-1dc357884e2c99"></a>

### `time_horizon_agents`

Тип `float` · Запись `set_time_horizon_agents` · Чтение `get_time_horizon_agents` · По умолчанию `1.0`

Минимальное количество времени, в течение которого скорости этого агента, вычисленные с помощью алгоритма избегания столкновений, безопасны по отношению к другим агентам. Чем больше число, тем скорее агент отреагирует на других агентов, но тем меньше свободы в выборе своих скоростей. Слишком большое значение значительно замедлит движение агентов. Должно быть положительным.

<a id="entry-8d41b6e47e5d1f"></a>

### `time_horizon_obstacles`

Тип `float` · Запись `set_time_horizon_obstacles` · Чтение `get_time_horizon_obstacles` · По умолчанию `0.0`

Минимальное количество времени, в течение которого скорости этого агента, вычисленные с помощью алгоритма избегания столкновений, безопасны по отношению к статическим препятствиям избегания. Чем больше число, тем скорее агент отреагирует на статические препятствия избегания, но тем меньше свободы в выборе своих скоростей. Слишком большое значение значительно замедлит движение агентов. Должно быть положительным.

<a id="entry-076a615b3a9037"></a>

### `use_3d_avoidance`

Тип `bool` · Запись `set_use_3d_avoidance` · Чтение `get_use_3d_avoidance` · По умолчанию `false`

Если `true`, агент вычисляет скорости избегания в 3D всенаправленно, например, для игр, которые происходят в воздухе, под водой или в космосе. Агенты, использующие 3D-избегание, избегают только других агентов, использующих 3D-избегание, и реагируют на препятствия избегания на основе радиуса. Они игнорируют любые препятствия на основе вершин.
Если `false`, агент вычисляет скорости избегания в 2D вдоль осей x и z, игнорируя ось y. Агенты, использующие 2D-избегание, избегают только других агентов, использующих 2D-избегание, и реагируют на препятствия избегания на основе радиуса или препятствия избегания на основе вершин. Другие агенты, использующие 2D-избегание, которые находятся ниже или выше их текущего положения, включая `height`, игнорируются.

<a id="entry-375e60fdcde7d1"></a>

### `velocity`

Тип `Vector3` · Запись `set_velocity` · Чтение `get_velocity` · По умолчанию `Vector3(0, 0, 0)`

Устанавливает новую желаемую скорость для агента. Симуляция избегания попытается достичь этой скорости, если это возможно, но изменит ее, чтобы избежать столкновения с другими агентами и препятствиями. Когда агент телепортируется в новое положение, используйте также `set_velocity_forced` для сброса внутренней скорости симуляции.

## Сигналы

<a id="entry-64682bc840ad62"></a>

### `link_reached(details: Dictionary)`

Сигнализирует, что агент достиг навигационной ссылки. Выдается, когда агент перемещается в пределах `path_desired_distance` от следующей позиции пути, когда эта позиция является навигационной ссылкой.
Словарь сведений может содержать следующие ключи в зависимости от значения `path_metadata_flags`:
- `position`: начальная позиция достигнутой ссылки.
- `type`: всегда `NavigationPathQueryResult3D.PATH_SEGMENT_TYPE_LINK`.
- `rid`: [RID](type-RID.md) ссылки.
- `owner`: объект, управляющий ссылкой (обычно [NavigationLink3D](type-NavigationLink3D.md)).
- `link_entry_position`: Если доступен `owner` и владелец — [NavigationLink3D](type-NavigationLink3D.md), он будет содержать глобальную позицию точки ссылки, в которую входит агент.
- `link_exit_position`: Если доступен `owner` и владелец — [NavigationLink3D](type-NavigationLink3D.md), он будет содержать глобальную позицию точки ссылки, из которой выходит агент.

<a id="entry-9663aadd133aa0"></a>

### `navigation_finished()`

Сигнализирует о том, что навигация агента завершена. Если цель достижима, навигация заканчивается, когда цель достигнута. Если цель недостижима, навигация заканчивается, когда достигнута последняя точка маршрута. Этот сигнал выдается только один раз на загруженный путь.
Этот сигнал будет выдан сразу после `target_reached`, когда цель достижима.

<a id="entry-6d36ca338da34a"></a>

### `path_changed()`

Выдается, когда агенту необходимо обновить загруженный путь:
- потому что путь ранее был пуст.
- потому что карта навигации изменилась.
- потому что агент оттолкнулся от текущего сегмента пути дальше, чем `path_max_distance`.

<a id="entry-c44b5ca8fb1094"></a>

### `target_reached()`

Сигнализирует о том, что агент достиг цели, т. е. агент переместился в пределах `target_desired_distance` от `target_position`. Этот сигнал посылается только один раз на загруженный путь.
Этот сигнал будет посылаться непосредственно перед `navigation_finished`, когда цель достижима.
Не всегда возможно достичь цели, но всегда должно быть возможно достичь конечной позиции. См. `get_final_position`.

<a id="entry-8f3f893a99c72e"></a>

### `velocity_computed(safe_velocity: Vector3)`

Уведомляет, когда вычисляется скорость избегания столкновений. Выпускается каждое обновление, пока `avoidance_enabled` имеет значение `true` и у агента есть навигационная карта.

<a id="entry-dca003bcc94b7e"></a>

### `waypoint_reached(details: Dictionary)`

Сигнализирует о том, что агент достиг путевой точки. Выдается, когда агент перемещается в пределах `path_desired_distance` от следующей позиции пути.
Словарь сведений может содержать следующие ключи в зависимости от значения `path_metadata_flags`:
- `position`: позиция путевой точки, которая была достигнута.
- `type`: тип навигационного примитива (регион или ссылка), который содержит эту путевую точку.
- `rid`: [RID](type-RID.md) содержащего навигационного примитива (регион или ссылка).
- `owner`: объект, который управляет содержащим навигационным примитивом (регион или ссылка).

## Дополнительные методы в дампе Windows

<a id="entry-6aa7651ce1e698"></a>

### `set_avoidance_enabled(enabled: bool) → void`

[navigation_agent_3d.cpp, строка 406](../source/scene/34f30c4c3fc756.html#f7)

Записывает значение свойства `avoidance_enabled`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-c4c7d41cacbe6b"></a>

### `get_avoidance_enabled() → bool`

[navigation_agent_3d.cpp, строка 422](../source/scene/34f30c4c3fc756.html#f8)

Возвращает значение свойства `avoidance_enabled`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-e216d31d3943d3"></a>

### `set_path_desired_distance(desired_distance: float) → void`

[navigation_agent_3d.cpp, строка 595](../source/scene/34f30c4c3fc756.html#f32)

Записывает значение свойства `path_desired_distance`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-1bba7a4b67b817"></a>

### `get_path_desired_distance() → float`

[navigation_agent_3d.h, строка 168](../source/scene/323d14822a1eb4.html#f4)

Возвращает значение свойства `path_desired_distance`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-959f5ed0ac67db"></a>

### `set_target_desired_distance(desired_distance: float) → void`

[navigation_agent_3d.cpp, строка 603](../source/scene/34f30c4c3fc756.html#f33)

Записывает значение свойства `target_desired_distance`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-e61ada74ad6d86"></a>

### `get_target_desired_distance() → float`

[navigation_agent_3d.h, строка 171](../source/scene/323d14822a1eb4.html#f5)

Возвращает значение свойства `target_desired_distance`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-e0b316d5ce7f30"></a>

### `set_radius(radius: float) → void`

[navigation_agent_3d.cpp, строка 611](../source/scene/34f30c4c3fc756.html#f34)

Записывает значение свойства `radius`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-b3da3fa1833972"></a>

### `get_radius() → float`

[navigation_agent_3d.h, строка 174](../source/scene/323d14822a1eb4.html#f6)

Возвращает значение свойства `radius`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-f11185f84189e6"></a>

### `set_height(height: float) → void`

[navigation_agent_3d.cpp, строка 621](../source/scene/34f30c4c3fc756.html#f35)

Записывает значение свойства `height`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-e795c379b39894"></a>

### `get_height() → float`

[navigation_agent_3d.h, строка 177](../source/scene/323d14822a1eb4.html#f7)

Возвращает значение свойства `height`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-b48851f764af04"></a>

### `set_path_height_offset(path_height_offset: float) → void`

[navigation_agent_3d.cpp, строка 630](../source/scene/34f30c4c3fc756.html#f36)

Записывает значение свойства `path_height_offset`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-b212d478842d87"></a>

### `get_path_height_offset() → float`

[navigation_agent_3d.h, строка 180](../source/scene/323d14822a1eb4.html#f8)

Возвращает значение свойства `path_height_offset`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-04ff180699a784"></a>

### `set_use_3d_avoidance(enabled: bool) → void`

[navigation_agent_3d.cpp, строка 634](../source/scene/34f30c4c3fc756.html#f37)

Записывает значение свойства `use_3d_avoidance`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-77bfdb6a62c6ba"></a>

### `get_use_3d_avoidance() → bool`

[navigation_agent_3d.h, строка 183](../source/scene/323d14822a1eb4.html#f9)

Возвращает значение свойства `use_3d_avoidance`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-d78731292f9366"></a>

### `set_keep_y_velocity(enabled: bool) → void`

[navigation_agent_3d.cpp, строка 640](../source/scene/34f30c4c3fc756.html#f38)

Записывает значение свойства `keep_y_velocity`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-b460841f14b0d1"></a>

### `get_keep_y_velocity() → bool`

[navigation_agent_3d.cpp, строка 645](../source/scene/34f30c4c3fc756.html#f39)

Возвращает значение свойства `keep_y_velocity`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-ec5e7d6caa2c13"></a>

### `set_neighbor_distance(neighbor_distance: float) → void`

[navigation_agent_3d.cpp, строка 649](../source/scene/34f30c4c3fc756.html#f40)

Записывает значение свойства `neighbor_distance`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-975ab46d58772a"></a>

### `get_neighbor_distance() → float`

[navigation_agent_3d.h, строка 189](../source/scene/323d14822a1eb4.html#f10)

Возвращает значение свойства `neighbor_distance`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-b5ae7b363f5866"></a>

### `set_max_neighbors(max_neighbors: int) → void`

[navigation_agent_3d.cpp, строка 659](../source/scene/34f30c4c3fc756.html#f41)

Записывает значение свойства `max_neighbors`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-8d0b6e18e6a8de"></a>

### `get_max_neighbors() → int`

[navigation_agent_3d.h, строка 192](../source/scene/323d14822a1eb4.html#f11)

Возвращает значение свойства `max_neighbors`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-80b7c756a23994"></a>

### `set_time_horizon_agents(time_horizon: float) → void`

[navigation_agent_3d.cpp, строка 669](../source/scene/34f30c4c3fc756.html#f42)

Записывает значение свойства `time_horizon_agents`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-2eb2074a516160"></a>

### `get_time_horizon_agents() → float`

[navigation_agent_3d.h, строка 195](../source/scene/323d14822a1eb4.html#f12)

Возвращает значение свойства `time_horizon_agents`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-b304e2f258b505"></a>

### `set_time_horizon_obstacles(time_horizon: float) → void`

[navigation_agent_3d.cpp, строка 678](../source/scene/34f30c4c3fc756.html#f43)

Записывает значение свойства `time_horizon_obstacles`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-8fdda5664ec2a0"></a>

### `get_time_horizon_obstacles() → float`

[navigation_agent_3d.h, строка 198](../source/scene/323d14822a1eb4.html#f13)

Возвращает значение свойства `time_horizon_obstacles`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-53fdfbf410064c"></a>

### `set_max_speed(max_speed: float) → void`

[navigation_agent_3d.cpp, строка 687](../source/scene/34f30c4c3fc756.html#f44)

Записывает значение свойства `max_speed`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-fc51d0b5169823"></a>

### `get_max_speed() → float`

[navigation_agent_3d.h, строка 201](../source/scene/323d14822a1eb4.html#f14)

Возвращает значение свойства `max_speed`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-4c883674917199"></a>

### `set_path_max_distance(max_speed: float) → void`

[navigation_agent_3d.cpp, строка 697](../source/scene/34f30c4c3fc756.html#f45)

Записывает значение свойства `path_max_distance`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-7eb7121d7acb1b"></a>

### `get_path_max_distance() → float`

[navigation_agent_3d.cpp, строка 705](../source/scene/34f30c4c3fc756.html#f46)

Возвращает значение свойства `path_max_distance`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-796d851f76938d"></a>

### `set_navigation_layers(navigation_layers: int) → void`

[navigation_agent_3d.cpp, строка 453](../source/scene/34f30c4c3fc756.html#f10)

Записывает значение свойства `navigation_layers`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-fc8a7bd0b73049"></a>

### `get_navigation_layers() → int`

[navigation_agent_3d.cpp, строка 465](../source/scene/34f30c4c3fc756.html#f11)

Возвращает значение свойства `navigation_layers`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-2068ddcf7fda93"></a>

### `set_pathfinding_algorithm(pathfinding_algorithm: enum::NavigationPathQueryParameters3D.PathfindingAlgorithm) → void`

[navigation_agent_3d.cpp, строка 487](../source/scene/34f30c4c3fc756.html#f14)

Записывает значение свойства `pathfinding_algorithm`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-a880d4e80c4c1c"></a>

### `get_pathfinding_algorithm() → enum::NavigationPathQueryParameters3D.PathfindingAlgorithm`

[navigation_agent_3d.h, строка 150](../source/scene/323d14822a1eb4.html#f1)

Возвращает значение свойства `pathfinding_algorithm`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-cea689f7924266"></a>

### `set_path_postprocessing(path_postprocessing: enum::NavigationPathQueryParameters3D.PathPostProcessing) → void`

[navigation_agent_3d.cpp, строка 497](../source/scene/34f30c4c3fc756.html#f15)

Записывает значение свойства `path_postprocessing`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-eb1f91b889a581"></a>

### `get_path_postprocessing() → enum::NavigationPathQueryParameters3D.PathPostProcessing`

[navigation_agent_3d.h, строка 155](../source/scene/323d14822a1eb4.html#f2)

Возвращает значение свойства `path_postprocessing`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-2f77384eaf4f7d"></a>

### `set_path_metadata_flags(flags: bitfield::NavigationPathQueryParameters3D.PathMetadataFlags) → void`

[navigation_agent_3d.cpp, строка 565](../source/scene/34f30c4c3fc756.html#f29)

Записывает значение свойства `path_metadata_flags`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-b6efb1f36841bf"></a>

### `get_path_metadata_flags() → bitfield::NavigationPathQueryParameters3D.PathMetadataFlags`

[navigation_agent_3d.h, строка 160](../source/scene/323d14822a1eb4.html#f3)

Возвращает значение свойства `path_metadata_flags`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-7398e6fdfcfb6f"></a>

### `set_target_position(position: Vector3) → void`

[navigation_agent_3d.cpp, строка 709](../source/scene/34f30c4c3fc756.html#f47)

Записывает значение свойства `target_position`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-637342244e79a7"></a>

### `get_target_position() → Vector3`

[navigation_agent_3d.cpp, строка 719](../source/scene/34f30c4c3fc756.html#f48)

Возвращает значение свойства `target_position`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-44a3a000a59c4a"></a>

### `set_simplify_path(enabled: bool) → void`

[navigation_agent_3d.cpp, строка 507](../source/scene/34f30c4c3fc756.html#f16)

Записывает значение свойства `simplify_path`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-c5448571d30e09"></a>

### `get_simplify_path() → bool`

[navigation_agent_3d.cpp, строка 512](../source/scene/34f30c4c3fc756.html#f17)

Возвращает значение свойства `simplify_path`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-87ac2c59090b17"></a>

### `set_simplify_epsilon(epsilon: float) → void`

[navigation_agent_3d.cpp, строка 516](../source/scene/34f30c4c3fc756.html#f18)

Записывает значение свойства `simplify_epsilon`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-cd3f14ae978396"></a>

### `get_simplify_epsilon() → float`

[navigation_agent_3d.cpp, строка 521](../source/scene/34f30c4c3fc756.html#f19)

Возвращает значение свойства `simplify_epsilon`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-800cc3bb861d47"></a>

### `set_path_return_max_length(length: float) → void`

[navigation_agent_3d.cpp, строка 525](../source/scene/34f30c4c3fc756.html#f20)

Записывает значение свойства `path_return_max_length`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-92434c755b006d"></a>

### `get_path_return_max_length() → float`

[navigation_agent_3d.cpp, строка 530](../source/scene/34f30c4c3fc756.html#f21)

Возвращает значение свойства `path_return_max_length`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-fbc8abbfa836b2"></a>

### `set_path_return_max_radius(radius: float) → void`

[navigation_agent_3d.cpp, строка 534](../source/scene/34f30c4c3fc756.html#f22)

Записывает значение свойства `path_return_max_radius`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-c044ce2eabdddb"></a>

### `get_path_return_max_radius() → float`

[navigation_agent_3d.cpp, строка 539](../source/scene/34f30c4c3fc756.html#f23)

Возвращает значение свойства `path_return_max_radius`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-cf1be4400c692d"></a>

### `set_path_search_max_polygons(max_polygons: int) → void`

[navigation_agent_3d.cpp, строка 543](../source/scene/34f30c4c3fc756.html#f24)

Записывает значение свойства `path_search_max_polygons`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-fd465071bef317"></a>

### `get_path_search_max_polygons() → int`

[navigation_agent_3d.cpp, строка 548](../source/scene/34f30c4c3fc756.html#f25)

Возвращает значение свойства `path_search_max_polygons`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-16c4dbae11566c"></a>

### `set_path_search_max_distance(distance: float) → void`

[navigation_agent_3d.cpp, строка 552](../source/scene/34f30c4c3fc756.html#f26)

Записывает значение свойства `path_search_max_distance`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-e64a6a3e2e19d6"></a>

### `get_path_search_max_distance() → float`

[navigation_agent_3d.cpp, строка 557](../source/scene/34f30c4c3fc756.html#f27)

Возвращает значение свойства `path_search_max_distance`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-8e17f1473b9303"></a>

### `set_velocity(velocity: Vector3) → void`

[navigation_agent_3d.cpp, строка 780](../source/scene/34f30c4c3fc756.html#f58)

Записывает значение свойства `velocity`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-b62e50cf8da5ce"></a>

### `get_velocity() → Vector3`

[navigation_agent_3d.h, строка 244](../source/scene/323d14822a1eb4.html#f18)

Возвращает значение свойства `velocity`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-adfffdcedb15b0"></a>

### `set_avoidance_layers(layers: int) → void`

[navigation_agent_3d.cpp, строка 1007](../source/scene/34f30c4c3fc756.html#f71)

Записывает значение свойства `avoidance_layers`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-2184cb94ae03f1"></a>

### `get_avoidance_layers() → int`

[navigation_agent_3d.cpp, строка 1012](../source/scene/34f30c4c3fc756.html#f72)

Возвращает значение свойства `avoidance_layers`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-a82a57038919bb"></a>

### `set_avoidance_mask(mask: int) → void`

[navigation_agent_3d.cpp, строка 1016](../source/scene/34f30c4c3fc756.html#f73)

Записывает значение свойства `avoidance_mask`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-e814ec8bac5720"></a>

### `get_avoidance_mask() → int`

[navigation_agent_3d.cpp, строка 1021](../source/scene/34f30c4c3fc756.html#f74)

Возвращает значение свойства `avoidance_mask`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-e6821e7150ab4e"></a>

### `set_avoidance_priority(priority: float) → void`

[navigation_agent_3d.cpp, строка 1061](../source/scene/34f30c4c3fc756.html#f79)

Записывает значение свойства `avoidance_priority`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-ec00ce60b1be80"></a>

### `get_avoidance_priority() → float`

[navigation_agent_3d.cpp, строка 1068](../source/scene/34f30c4c3fc756.html#f80)

Возвращает значение свойства `avoidance_priority`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-eb80b5fe2a1eda"></a>

### `set_debug_enabled(enabled: bool) → void`

[navigation_agent_3d.cpp, строка 1074](../source/scene/34f30c4c3fc756.html#f81)

Записывает значение свойства `debug_enabled`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-ff5b30e1d449fe"></a>

### `get_debug_enabled() → bool`

[navigation_agent_3d.cpp, строка 1085](../source/scene/34f30c4c3fc756.html#f82)

Возвращает значение свойства `debug_enabled`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-6c294f9c897c99"></a>

### `set_debug_use_custom(enabled: bool) → void`

[navigation_agent_3d.cpp, строка 1089](../source/scene/34f30c4c3fc756.html#f83)

Записывает значение свойства `debug_use_custom`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-921a4e19253a70"></a>

### `get_debug_use_custom() → bool`

[navigation_agent_3d.cpp, строка 1100](../source/scene/34f30c4c3fc756.html#f84)

Возвращает значение свойства `debug_use_custom`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-522a9bdff7f9ec"></a>

### `set_debug_path_custom_color(color: Color) → void`

[navigation_agent_3d.cpp, строка 1104](../source/scene/34f30c4c3fc756.html#f85)

Записывает значение свойства `debug_path_custom_color`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-e2b0026722b554"></a>

### `get_debug_path_custom_color() → Color`

[navigation_agent_3d.cpp, строка 1115](../source/scene/34f30c4c3fc756.html#f86)

Возвращает значение свойства `debug_path_custom_color`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-5c504b473e0c33"></a>

### `set_debug_path_custom_point_size(point_size: float) → void`

[navigation_agent_3d.cpp, строка 1119](../source/scene/34f30c4c3fc756.html#f87)

Записывает значение свойства `debug_path_custom_point_size`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-d82a828b23cbdc"></a>

### `get_debug_path_custom_point_size() → float`

[navigation_agent_3d.cpp, строка 1130](../source/scene/34f30c4c3fc756.html#f88)

Возвращает значение свойства `debug_path_custom_point_size`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/3d/navigation/navigation_agent_3d.cpp](../source/scene/34f30c4c3fc756.html)
- [scene/3d/navigation/navigation_agent_3d.h](../source/scene/323d14822a1eb4.html)
