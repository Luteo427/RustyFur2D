# Performance

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/Performance.xml)

Раскрытие данных о производительности.

Этот класс предоставляет доступ к ряду различных мониторов, связанных с производительностью, таких как использование памяти, вызовы отрисовки и FPS. Они совпадают со значениями, отображаемыми на вкладке **Монитор** на панели **Отладчик** редактора. Используя метод `get_monitor` этого класса, вы можете получить доступ к этим данным из своего кода.
Вы можете добавлять пользовательские мониторы с помощью метода `add_custom_monitor`. Пользовательские мониторы доступны на вкладке **Монитор** на панели **Отладчик** редактора вместе со встроенными мониторами.
**Примечание:** Некоторые встроенные мониторы доступны только в режиме отладки и всегда возвращают `0` при использовании в проекте, экспортированном в режиме выпуска.
**Примечание:** Некоторые встроенные мониторы не обновляются в режиме реального времени по соображениям производительности, поэтому между изменениями может быть задержка до 1 секунды.
**Примечание:** Пользовательские мониторы не поддерживают отрицательные значения. Отрицательные значения ограничиваются 0.

core · Создание экземпляра через ClassDB доступно

## Методы

<a id="entry-2503d17e79a16e"></a>

### `add_custom_monitor(id: StringName, callable: Callable, arguments: Array = [], type: int = 0) → void`

[performance.cpp, строка 549](../source/main/26d0e10c1d0250.html#f9)

Аргумент `type` · Перечисление `Performance.MonitorType`

Добавляет пользовательский монитор с именем `id`. Вы можете указать категорию монитора, используя разделители косой черты в `id` (например: `"Game/NumberOfNPCs"`). Если есть более одного разделителя косой черты, то используется категория по умолчанию. Категория по умолчанию - `"Custom"`. Выводит ошибку, если указанный `id` уже присутствует.



```gdscript
func _ready():
	var monitor_value = Callable(self, "get_monitor_value")

	# Добавляет монитор с именем "MyName" в категорию "MyCategory".
	Performance.add_custom_monitor("MyCategory/MyMonitor", monitor_value)

	# Добавляет монитор с именем "MyName" в категорию "Custom".
	# Примечание: "MyCategory/MyMonitor" и "MyMonitor" имеют одинаковое имя, но разные идентификаторы, поэтому код действителен.
	Performance.add_custom_monitor("MyMonitor", monitor_value)

	#Добавляет монитор с именем "MyName" в категорию "Custom".
	# Примечание: "MyMonitor"и "Custom/MyMonitor" имеют одинаковое имя и одну и ту же категорию, но разные идентификаторы, поэтому код действителен.
	Performance.add_custom_monitor("Custom/MyMonitor", monitor_value)

	# Добавляет монитор с именем "MyCategoryOne/MyCategoryTwo/MyMonitor" в категорию "Custom".
	Performance.add_custom_monitor("MyCategoryOne/MyCategoryTwo/MyMonitor", monitor_value)

func get_monitor_value():
	return randi() % 25
```




```csharp
public override void _Ready()
{
	var monitorValue = new Callable(this, MethodName.GetMonitorValue);

	//Добавляет монитор с именем "MyName" в категорию "MyCategory".
	Performance.AddCustomMonitor("MyCategory/MyMonitor", monitorValue);
	// Добавляет монитор с именем "MyName" в категорию "Custom".
	// Примечание: "MyCategory/MyMonitor" и "MyMonitor" имеют одинаковое имя, но разные идентификаторы, поэтому код действителен.
	Performance.AddCustomMonitor("MyMonitor", monitorValue);

	// Добавляет монитор с именем "MyName" в категорию "Custom".
	// Примечание: "MyMonitor"и "Custom/MyMonitor" имеют одинаковое имя и одну и ту же категорию, но разные идентификаторы, поэтому код действителен.
	Performance.AddCustomMonitor("Custom/MyMonitor", monitorValue);

	// Добавляет монитор с именем "MyCategoryOne/MyCategoryTwo/MyMonitor" в категорию "Custom".
	Performance.AddCustomMonitor("MyCategoryOne/MyCategoryTwo/MyMonitor", monitorValue);
}

public int GetMonitorValue()
{
	return GD.Randi() % 25;
}
```



Отладчик вызывает вызываемый объект, чтобы получить значение пользовательского монитора. Вызываемый объект должен возвращать ноль или положительное целое число или число с плавающей точкой. 
Вызываемые объекты вызываются с аргументами, указанными в массиве аргументов.

<a id="entry-2c2483eefcb1f3"></a>

### `get_custom_monitor(id: StringName) → Variant`

[performance.cpp, строка 565](../source/main/26d0e10c1d0250.html#f12)

Возвращает значение пользовательского монитора с заданным `id`. Вызываемый объект вызывается для получения значения пользовательского монитора. Смотрите также `has_custom_monitor`. Выводит сообщение об ошибке, если заданный `id` отсутствует.

<a id="entry-5ada4596c1ffab"></a>

### `get_custom_monitor_names() → StringName[]`

[performance.cpp, строка 574](../source/main/26d0e10c1d0250.html#f13)

Возвращает имена активных пользовательских мониторов в [Array](type-Array.md).

<a id="entry-3d28f5a600e8ce"></a>

### `get_custom_monitor_types() → PackedInt32Array`

[performance.cpp, строка 588](../source/main/26d0e10c1d0250.html#f14)

Возвращает значения `MonitorType` активных пользовательских мониторов в [Array](type-Array.md).

<a id="entry-d26bc314ccedf5"></a>

### `get_monitor(monitor: int) → float`

[performance.cpp, строка 239](../source/main/26d0e10c1d0250.html#f4)

Модификаторы `const`

Аргумент `monitor` · Перечисление `Performance.Monitor`

Возвращает значение одного из доступных встроенных мониторов. В качестве аргумента следует указать одну из констант `Monitor`, например, такую:



```gdscript
print(Performance.get_monitor(Performance.TIME_FPS)) # Выводит значение FPS на консоль.
```




```csharp
GD.Print(Производительность.Получить монитор(Performance.Monitor.TimeFps)); // Выводит значение FPS на консоль.
```



Смотрите `get_custom_monitor` для запроса значений пользовательских мониторов производительности.

<a id="entry-c6344c1991f49d"></a>

### `get_monitor_modification_time() → int`

[performance.cpp, строка 602](../source/main/26d0e10c1d0250.html#f15)

Возвращает последний тик, в течение которого пользовательский монитор был добавлен/удален (в микросекундах с момента запуска движка). При обновлении монитора устанавливается значение `Time.get_ticks_usec`.

<a id="entry-90ab05cf82655a"></a>

### `has_custom_monitor(id: StringName) → bool`

[performance.cpp, строка 561](../source/main/26d0e10c1d0250.html#f11)

Возвращает `true`, если присутствует пользовательский монитор с указанным `id`, в противном случае — `false`.

<a id="entry-0cace7fb36a0a5"></a>

### `remove_custom_monitor(id: StringName) → void`

[performance.cpp, строка 555](../source/main/26d0e10c1d0250.html#f10)

Удаляет пользовательский монитор с указанным `id`. Выводит ошибку, если указанный `id` уже отсутствует.

## Константы и перечисления

<a id="entry-bd737722110380"></a>

### `TIME_FPS`

Значение `0` · Перечисление `Monitor`

Количество кадров, отрисованных за последнюю секунду. Эта метрика обновляется только один раз в секунду, даже если запрашивается чаще. *Чем выше, тем лучше.*

<a id="entry-51ca103f9f7e3d"></a>

### `TIME_PROCESS`

Значение `1` · Перечисление `Monitor`

Время, необходимое для завершения одного кадра, в секундах. *Чем меньше, тем лучше.*

<a id="entry-218a8486912efb"></a>

### `TIME_PHYSICS_PROCESS`

Значение `2` · Перечисление `Monitor`

Время, необходимое для завершения одного физического кадра, в секундах. *Чем меньше, тем лучше.*

<a id="entry-bd8e6afd374de7"></a>

### `TIME_NAVIGATION_PROCESS`

Значение `3` · Перечисление `Monitor`

Время, необходимое для завершения одного шага навигации, в секундах. Сюда входят обновления навигационной карты, а также расчеты избегания агента. *Чем меньше, тем лучше.*

<a id="entry-c28ef2e7347a0c"></a>

### `MEMORY_STATIC`

Значение `4` · Перечисление `Monitor`

Статическая память, используемая в настоящее время, в байтах. Недоступно в сборках релиза. *Чем меньше, тем лучше.*

<a id="entry-fed9d6f15e6ec9"></a>

### `MEMORY_STATIC_MAX`

Значение `5` · Перечисление `Monitor`

Доступная статическая память. Недоступно в релизных сборках. *Чем меньше, тем лучше.*

<a id="entry-7aa1afda829f8c"></a>

### `MEMORY_MESSAGE_BUFFER_MAX`

Значение `6` · Перечисление `Monitor`

Наибольший объем памяти, который буфер очереди сообщений использовал, в байтах. Очередь сообщений используется для отложенных вызовов функций и уведомлений. *Чем меньше, тем лучше.*

<a id="entry-197077de810d67"></a>

### `OBJECT_COUNT`

Значение `7` · Перечисление `Monitor`

Количество объектов, экземпляры которых в данный момент созданы (включая узлы). *Чем меньше, тем лучше.*

<a id="entry-b1c5d137a91926"></a>

### `OBJECT_RESOURCE_COUNT`

Значение `8` · Перечисление `Monitor`

Количество используемых в данный момент ресурсов. *Чем меньше, тем лучше.*

<a id="entry-b5f609a6baf0ce"></a>

### `OBJECT_NODE_COUNT`

Значение `9` · Перечисление `Monitor`

Количество узлов, которые в данный момент инстанцированы в дереве сцены. Сюда также входит корневой узел. *Чем меньше, тем лучше.*

<a id="entry-f9670d41c0645c"></a>

### `OBJECT_ORPHAN_NODE_COUNT`

Значение `10` · Перечисление `Monitor`

Количество узлов-сирот, т.е. узлов, которые не являются дочерними узлами дерева сцены. *Чем меньше, тем лучше.*
**Примечание:** Эта опция доступна только в режиме отладки и всегда будет возвращать `0` при использовании в проекте, экспортированном в режиме выпуска.

<a id="entry-ba79dfed79f2df"></a>

### `RENDER_TOTAL_OBJECTS_IN_FRAME`

Значение `11` · Перечисление `Monitor`

Общее количество объектов в последнем отрисованном кадре. Эта метрика не включает отбракованные объекты (через скрытие узлов, отбраковку по усеченной области или отбраковку по окклюзии). *Чем меньше, тем лучше.*

<a id="entry-453b0a9bf3fcfd"></a>

### `RENDER_TOTAL_PRIMITIVES_IN_FRAME`

Значение `12` · Перечисление `Monitor`

Общее количество вершин или индексов, отрендеренных в последнем отрендеренном кадре. Эта метрика не включает примитивы из отбракованных объектов (через скрытие узлов, отбраковку по усеченной пирамиде или отбраковку по окклюзии). Из-за предварительного прохода глубины и проходов теней количество примитивов всегда больше фактического количества вершин в сцене (обычно вдвое или втрое больше исходного количества вершин). *Чем меньше, тем лучше.*

<a id="entry-67134f7287974b"></a>

### `RENDER_TOTAL_DRAW_CALLS_IN_FRAME`

Значение `13` · Перечисление `Monitor`

Общее количество вызовов отрисовки, выполненных в последнем отрендеренном кадре. Эта метрика не включает отбракованные объекты (через скрытие узлов, отбраковку по усеченной пирамиде или отбраковку по окклюзии), поскольку они не приводят к вызовам отрисовки. *Чем ниже, тем лучше.*

<a id="entry-91b4ea7f135391"></a>

### `RENDER_VIDEO_MEM_USED`

Значение `14` · Перечисление `Monitor`

Объем используемой видеопамяти (объединенная память текстур и вершин, в байтах). Поскольку эта метрика также включает в себя различные выделения, это значение всегда больше суммы `RENDER_TEXTURE_MEM_USED` и `RENDER_BUFFER_MEM_USED`. *Чем меньше, тем лучше.*

<a id="entry-a795305eeaf7a3"></a>

### `RENDER_TEXTURE_MEM_USED`

Значение `15` · Перечисление `Monitor`

Объем используемой памяти текстур (в байтах). *Чем меньше, тем лучше.*

<a id="entry-7c83029fc0c686"></a>

### `RENDER_BUFFER_MEM_USED`

Значение `16` · Перечисление `Monitor`

Объем используемой памяти буфера рендеринга (в байтах). *Чем меньше, тем лучше.*

<a id="entry-27ba7048f4ffe1"></a>

### `PHYSICS_2D_ACTIVE_OBJECTS`

Значение `17` · Перечисление `Monitor`

Количество активных узлов [RigidBody2D](type-RigidBody2D.md) в игре. *Чем меньше, тем лучше.*

<a id="entry-8ad659953ffb75"></a>

### `PHYSICS_2D_COLLISION_PAIRS`

Значение `18` · Перечисление `Monitor`

Количество пар столкновений в 2D физическом движке. *Чем меньше, тем лучше.*

<a id="entry-2afd3d5e747a47"></a>

### `PHYSICS_2D_ISLAND_COUNT`

Значение `19` · Перечисление `Monitor`

Количество островов в 2D физическом движке. *Чем меньше, тем лучше.*

<a id="entry-6b9f2fee4ccb74"></a>

### `PHYSICS_3D_ACTIVE_OBJECTS`

Значение `20` · Перечисление `Monitor`

Количество активных узлов [RigidBody3D](type-RigidBody3D.md) и [VehicleBody3D](type-VehicleBody3D.md) в игре. *Чем меньше, тем лучше.*

<a id="entry-dbdbeea67752d3"></a>

### `PHYSICS_3D_COLLISION_PAIRS`

Значение `21` · Перечисление `Monitor`

Количество пар столкновений в 3D физическом движке. *Чем меньше, тем лучше.*

<a id="entry-e85a3898dc397c"></a>

### `PHYSICS_3D_ISLAND_COUNT`

Значение `22` · Перечисление `Monitor`

Количество островов в 3D физическом движке. *Чем меньше, тем лучше.*

<a id="entry-ffe1709a459051"></a>

### `AUDIO_OUTPUT_LATENCY`

Значение `23` · Перечисление `Monitor`

Задержка вывода [AudioServer](type-AudioServer.md). Эквивалентно вызову `AudioServer.get_output_latency`, не рекомендуется вызывать его каждый кадр.

<a id="entry-938539046840f6"></a>

### `NAVIGATION_ACTIVE_MAPS`

Значение `24` · Перечисление `Monitor`

Количество активных навигационных карт в [NavigationServer2D](type-NavigationServer2D.md) и [NavigationServer3D](type-NavigationServer3D.md). Сюда также входят пустые навигационные карты по умолчанию, созданные экземплярами [World2D](type-World2D.md) и [World3D](type-World3D.md).

<a id="entry-be5650a2d5e6a0"></a>

### `NAVIGATION_REGION_COUNT`

Значение `25` · Перечисление `Monitor`

Количество активных навигационных регионов в [NavigationServer2D](type-NavigationServer2D.md) и [NavigationServer3D](type-NavigationServer3D.md).

<a id="entry-21759cbe8551ed"></a>

### `NAVIGATION_AGENT_COUNT`

Значение `26` · Перечисление `Monitor`

Количество активных навигационных агентов, обрабатывающих избегание в [NavigationServer2D](type-NavigationServer2D.md) и [NavigationServer3D](type-NavigationServer3D.md).

<a id="entry-a06ef4d784e68e"></a>

### `NAVIGATION_LINK_COUNT`

Значение `27` · Перечисление `Monitor`

Количество активных навигационных ссылок (link) в [NavigationServer2D](type-NavigationServer2D.md) и [NavigationServer3D](type-NavigationServer3D.md).

<a id="entry-2a917c3f971168"></a>

### `NAVIGATION_POLYGON_COUNT`

Значение `28` · Перечисление `Monitor`

Количество полигонов навигационной сетки в [NavigationServer2D](type-NavigationServer2D.md) и [NavigationServer3D](type-NavigationServer3D.md).

<a id="entry-11025702159baf"></a>

### `NAVIGATION_EDGE_COUNT`

Значение `29` · Перечисление `Monitor`

Количество ребер полигонов навигационной сетки в [NavigationServer2D](type-NavigationServer2D.md) и [NavigationServer3D](type-NavigationServer3D.md).

<a id="entry-3019faeaf8eb59"></a>

### `NAVIGATION_EDGE_MERGE_COUNT`

Значение `30` · Перечисление `Monitor`

Количество ребер полигонов навигационной сетки, которые были объединены из-за перекрытия ключей ребер в [NavigationServer2D](type-NavigationServer2D.md) и [NavigationServer3D](type-NavigationServer3D.md).

<a id="entry-4fc3e203a0e19e"></a>

### `NAVIGATION_EDGE_CONNECTION_COUNT`

Значение `31` · Перечисление `Monitor`

Количество ребер полигона, которые считаются соединенными по близости ребер [NavigationServer2D](type-NavigationServer2D.md) и [NavigationServer3D](type-NavigationServer3D.md).

<a id="entry-ba965ca4c2a96f"></a>

### `NAVIGATION_EDGE_FREE_COUNT`

Значение `32` · Перечисление `Monitor`

Количество ребер полигонов навигационной сетки, которые не удалось объединить в [NavigationServer2D](type-NavigationServer2D.md) и [NavigationServer3D](type-NavigationServer3D.md). Ребра по-прежнему могут быть соединены близостью ребер или связями (Link).

<a id="entry-cc91ebb7937316"></a>

### `NAVIGATION_OBSTACLE_COUNT`

Значение `33` · Перечисление `Monitor`

Количество активных навигационных препятствий в [NavigationServer2D](type-NavigationServer2D.md) и [NavigationServer3D](type-NavigationServer3D.md).

<a id="entry-c35ccfd50ce2f3"></a>

### `PIPELINE_COMPILATIONS_CANVAS`

Значение `34` · Перечисление `Monitor`

Количество компиляций конвейера, которые были запущены рендерером 2D Canvas.

<a id="entry-3d295d4864ca63"></a>

### `PIPELINE_COMPILATIONS_MESH`

Значение `35` · Перечисление `Monitor`

Количество компиляций конвейера, которые были вызваны загрузкой сеток. Эти компиляции будут отображаться как более длительное время загрузки при первом запуске игры пользователем, и конвейер требуется.

<a id="entry-c6cf292b2d8321"></a>

### `PIPELINE_COMPILATIONS_SURFACE`

Значение `36` · Перечисление `Monitor`

Количество компиляций конвейера, запущенных при создании кэша поверхности перед рендерингом сцены. Эти компиляции будут проявляться в виде подтормаживаний при загрузке сцены при первом запуске игры пользователем, когда требуется конвейер.

<a id="entry-3fbaf7f2fe493e"></a>

### `PIPELINE_COMPILATIONS_DRAW`

Значение `37` · Перечисление `Monitor`

Количество компиляций конвейера, которые были запущены при отрисовке сцены. Эти компиляции будут отображаться как подтормаживания во время игрового процесса, когда пользователь впервые запускает игру и требуется конвейер.

<a id="entry-5f82fdc8f8fc17"></a>

### `PIPELINE_COMPILATIONS_SPECIALIZATION`

Значение `38` · Перечисление `Monitor`

Количество компиляций конвейера, которые были запущены для оптимизации текущей сцены. Эти компиляции выполняются в фоновом режиме и не должны вызывать никаких задержек.

<a id="entry-1fc1f0d095b0f6"></a>

### `NAVIGATION_2D_ACTIVE_MAPS`

Значение `39` · Перечисление `Monitor`

Количество активных навигационных карт в [NavigationServer2D](type-NavigationServer2D.md). Сюда также входят пустые навигационные карты по умолчанию, созданные экземплярами [World2D](type-World2D.md).

<a id="entry-15bbc05a6b0a7f"></a>

### `NAVIGATION_2D_REGION_COUNT`

Значение `40` · Перечисление `Monitor`

Количество активных навигационных регионов в [NavigationServer2D](type-NavigationServer2D.md).

<a id="entry-30202e08ab16ba"></a>

### `NAVIGATION_2D_AGENT_COUNT`

Значение `41` · Перечисление `Monitor`

Количество активных навигационных агентов, обрабатывающих избегание в [NavigationServer2D](type-NavigationServer2D.md).

<a id="entry-037b754dbe0031"></a>

### `NAVIGATION_2D_LINK_COUNT`

Значение `42` · Перечисление `Monitor`

Количество активных навигационных ссылок в [NavigationServer2D](type-NavigationServer2D.md).

<a id="entry-444b4e9989da0d"></a>

### `NAVIGATION_2D_POLYGON_COUNT`

Значение `43` · Перечисление `Monitor`

Количество полигонов навигационной сетки в [NavigationServer2D](type-NavigationServer2D.md).

<a id="entry-396e17b84cf5a6"></a>

### `NAVIGATION_2D_EDGE_COUNT`

Значение `44` · Перечисление `Monitor`

Количество ребер полигонов навигационной сетки в [NavigationServer2D](type-NavigationServer2D.md).

<a id="entry-012a38ba1586d8"></a>

### `NAVIGATION_2D_EDGE_MERGE_COUNT`

Значение `45` · Перечисление `Monitor`

Количество ребер полигонов навигационной сетки, которые были объединены из-за перекрытия ключей ребер в [NavigationServer2D](type-NavigationServer2D.md).

<a id="entry-ec81d053958d0a"></a>

### `NAVIGATION_2D_EDGE_CONNECTION_COUNT`

Значение `46` · Перечисление `Monitor`

Количество ребер полигона, которые считаются соединенными по близости ребер [NavigationServer2D](type-NavigationServer2D.md).

<a id="entry-3adc423698214d"></a>

### `NAVIGATION_2D_EDGE_FREE_COUNT`

Значение `47` · Перечисление `Monitor`

Количество ребер полигонов навигационной сетки, которые не удалось объединить в [NavigationServer2D](type-NavigationServer2D.md). Ребра по-прежнему могут быть соединены близостью ребер или ссылками.

<a id="entry-cafe091a5c7ea2"></a>

### `NAVIGATION_2D_OBSTACLE_COUNT`

Значение `48` · Перечисление `Monitor`

Количество активных навигационных препятствий в [NavigationServer2D](type-NavigationServer2D.md).

<a id="entry-b4808f30d9eda3"></a>

### `NAVIGATION_3D_ACTIVE_MAPS`

Значение `49` · Перечисление `Monitor`

Количество активных навигационных карт в [NavigationServer3D](type-NavigationServer3D.md). Сюда также входят пустые навигационные карты по умолчанию, созданные экземплярами [World3D](type-World3D.md).

<a id="entry-3846826d570567"></a>

### `NAVIGATION_3D_REGION_COUNT`

Значение `50` · Перечисление `Monitor`

Количество активных навигационных регионов в [NavigationServer3D](type-NavigationServer3D.md).

<a id="entry-97de6e7dc15644"></a>

### `NAVIGATION_3D_AGENT_COUNT`

Значение `51` · Перечисление `Monitor`

Количество активных навигационных агентов, обрабатывающих избегание в [NavigationServer3D](type-NavigationServer3D.md).

<a id="entry-26a57e95dc1a02"></a>

### `NAVIGATION_3D_LINK_COUNT`

Значение `52` · Перечисление `Monitor`

Количество активных навигационных ссылок в [NavigationServer3D](type-NavigationServer3D.md).

<a id="entry-90ffee6daa3ecb"></a>

### `NAVIGATION_3D_POLYGON_COUNT`

Значение `53` · Перечисление `Monitor`

Количество полигонов навигационной сетки в [NavigationServer3D](type-NavigationServer3D.md).

<a id="entry-f12b8087d5c740"></a>

### `NAVIGATION_3D_EDGE_COUNT`

Значение `54` · Перечисление `Monitor`

Количество ребер полигонов навигационной сетки в [NavigationServer3D](type-NavigationServer3D.md).

<a id="entry-8f87cb202d204b"></a>

### `NAVIGATION_3D_EDGE_MERGE_COUNT`

Значение `55` · Перечисление `Monitor`

Количество ребер полигонов навигационной сетки, которые были объединены из-за перекрытия ключей ребер в [NavigationServer3D](type-NavigationServer3D.md).

<a id="entry-de198e35b90265"></a>

### `NAVIGATION_3D_EDGE_CONNECTION_COUNT`

Значение `56` · Перечисление `Monitor`

Количество ребер полигона, которые считаются соединенными по близости ребер [NavigationServer3D](type-NavigationServer3D.md).

<a id="entry-b0f183dc9a2b6a"></a>

### `NAVIGATION_3D_EDGE_FREE_COUNT`

Значение `57` · Перечисление `Monitor`

Количество ребер полигонов навигационной сетки, которые не удалось объединить в [NavigationServer3D](type-NavigationServer3D.md). Ребра по-прежнему могут быть соединены близостью ребер или связями.

<a id="entry-91b8e0734a7230"></a>

### `NAVIGATION_3D_OBSTACLE_COUNT`

Значение `58` · Перечисление `Monitor`

Количество активных навигационных препятствий в [NavigationServer3D](type-NavigationServer3D.md).

<a id="entry-dddc302165a2f1"></a>

### `MONITOR_MAX`

Значение `59` · Перечисление `Monitor`

Представляет размер перечисления `Monitor`.

<a id="entry-fcec1c986e3f05"></a>

### `MONITOR_TYPE_QUANTITY`

Значение `0` · Перечисление `MonitorType`

Вывод на монитор осуществляется в формате целочисленного значения.

<a id="entry-bd3e4913db77d6"></a>

### `MONITOR_TYPE_MEMORY`

Значение `1` · Перечисление `MonitorType`

Вывод на монитор осуществляется в формате, соответствующем памяти компьютера. Представленные значения должны представлять собой количество байтов.

<a id="entry-1b893359c62ef8"></a>

### `MONITOR_TYPE_TIME`

Значение `2` · Перечисление `MonitorType`

Вывод монитора форматируется как время в миллисекундах. Представленные значения должны указывать время в секундах (а не в миллисекундах).

<a id="entry-ace80fd6d0af79"></a>

### `MONITOR_TYPE_PERCENTAGE`

Значение `3` · Перечисление `MonitorType`

Вывод монитора осуществляется в виде процентов. Представленные значения должны быть дробными, а не представлять собой процент напрямую, например, `0.5` для `50.00%`.

## Реализация в исходниках

- [main/performance.compat.inc](../source/main/7946d2857ff278.html)
- [main/performance.cpp](../source/main/26d0e10c1d0250.html)
- [main/performance.h](../source/main/f9876c33a8c3c0.html)
