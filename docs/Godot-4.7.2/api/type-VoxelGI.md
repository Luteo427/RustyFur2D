# VoxelGI

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [VisualInstance3D](type-VisualInstance3D.md) → [Node3D](type-Node3D.md) → [Node](type-Node.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/VoxelGI.xml)

Зонд глобального освещения (GI) в реальном времени.

[VoxelGI](type-VoxelGI.md) используются для обеспечения высококачественного непрямого света и отражений в реальном времени для сцен. Они предварительно вычисляют эффект объектов, которые излучают свет, и эффект статической геометрии для имитации поведения сложного света в реальном времени. [VoxelGI](type-VoxelGI.md) необходимо запечь, прежде чем они будут иметь видимый эффект. Однако после запекания динамические объекты будут получать от них свет. Кроме того, источники света могут быть полностью динамическими или запеченными.
**Примечание:** [VoxelGI](type-VoxelGI.md) поддерживается только в методе рендеринга Forward+, а не в Mobile или Compatibility.
**Процедурная генерация:** [VoxelGI](type-VoxelGI.md) можно запечь в экспортированном проекте, что делает его подходящим для процедурно сгенерированных или созданных пользователем уровней, если вся геометрия сгенерирована заранее. Для игр, где геометрия генерируется в любой момент во время игрового процесса, больше подходит SDFGI (см. `Environment.sdfgi_enabled`).
**Производительность:** [VoxelGI](type-VoxelGI.md) относительно требователен к графическому процессору и не подходит для аппаратного обеспечения низкого уровня, такого как интегрированная графика (вместо этого рассмотрите [LightmapGI](type-LightmapGI.md)). Чтобы улучшить производительность, настройте `ProjectSettings.rendering/global_illumination/voxel_gi/quality` и включите `ProjectSettings.rendering/global_illumination/gi/use_half_resolution` в настройках проекта. Чтобы обеспечить резерв для аппаратного обеспечения низкого уровня, рассмотрите возможность добавления опции отключения [VoxelGI](type-VoxelGI.md) в меню параметров вашего проекта. Узел [VoxelGI](type-VoxelGI.md) можно отключить, скрыв его.
**Примечание:** Меши должны иметь достаточно толстые стенки, чтобы избежать утечек света (избегайте односторонних стен). Для внутренних уровней заключите геометрию уровня в достаточно большой ящик и соедините петли, чтобы закрыть сетку. Чтобы еще больше предотвратить утечки света, вы также можете стратегически разместить временные узлы [MeshInstance3D](type-MeshInstance3D.md) с их `GeometryInstance3D.gi_mode`, установленным на `GeometryInstance3D.GI_MODE_STATIC`. Эти временные узлы затем можно скрыть после запекания узла [VoxelGI](type-VoxelGI.md).

core · Создание экземпляра через ClassDB доступно

## Руководства

- [Using Voxel global illumination](../manual/tutorials/3d/global_illumination/using_voxel_gi.html)
- [Third Person Shooter (TPS) Demo](https://godotengine.org/asset-library/asset/2710)

## Методы

<a id="entry-607cee96e785bb"></a>

### `bake(from_node: Node = null, create_visual_debug: bool = false) → void`

[voxel_gi.cpp, строка 434](../source/scene/83b85cc2f3f0ec.html#f43)

Запекает эффект из всех [GeometryInstance3D](type-GeometryInstance3D.md), отмеченных `GeometryInstance3D.GI_MODE_STATIC`, и [Light3D](type-Light3D.md), отмеченных либо `Light3D.BAKE_STATIC`, либо `Light3D.BAKE_DYNAMIC`. Если `create_visual_debug` имеет значение `true`, после запекания света будет сгенерирована [MultiMesh](type-MultiMesh.md), в которой есть куб, представляющий каждую сплошную ячейку, причем каждый куб окрашен в цвет альбедо ячейки. Это можно использовать для визуализации данных [VoxelGI](type-VoxelGI.md) и отладки любых проблем, которые могут возникнуть.
**Примечание:** `bake` работает из редактора и в экспортированных проектах. Это делает его подходящим для процедурно сгенерированных или созданных пользователем уровней. Запекание узла [VoxelGI](type-VoxelGI.md) обычно занимает от 5 до 20 секунд в большинстве сцен. Уменьшение `subdiv` может ускорить запекание.
**Примечание:** [GeometryInstance3D](type-GeometryInstance3D.md) и [Light3D](type-Light3D.md) должны быть полностью готовы до вызова `bake`. Если вы создаете их процедурно и в вашем запеченном [VoxelGI](type-VoxelGI.md) отсутствуют некоторые сетки или источники света, используйте `call_deferred("bake")` вместо прямого вызова `bake`.

<a id="entry-4a1ccbf8b13a61"></a>

### `debug_bake() → void`

Вызывает метод `bake` с включенным `create_visual_debug`.

## Свойства

<a id="entry-6334de21b8b230"></a>

### `camera_attributes`

Тип `CameraAttributes` · Запись `set_camera_attributes` · Чтение `get_camera_attributes`

Ресурс [CameraAttributes](type-CameraAttributes.md), который определяет уровни экспозиции для запекания. Свойства автоматической экспозиции и отсутствия экспозиции будут игнорироваться. Настройки экспозиции следует использовать для уменьшения динамического диапазона, присутствующего при запекании. Если экспозиция слишком высокая, [VoxelGI](type-VoxelGI.md) будет иметь артефакты полос или может иметь артефакты переэкспонирования.

<a id="entry-279d896cf8389e"></a>

### `data`

Тип `VoxelGIData` · Запись `set_probe_data` · Чтение `get_probe_data`

Ресурс [VoxelGIData](type-VoxelGIData.md), содержащий данные для этого [VoxelGI](type-VoxelGI.md).

<a id="entry-63160582f63405"></a>

### `size`

Тип `Vector3` · Запись `set_size` · Чтение `get_size` · По умолчанию `Vector3(20, 20, 20)`

Размер области, покрываемой [VoxelGI](type-VoxelGI.md). Он должен быть `1.0` или больше по каждой оси.
**Примечание:** Если вы увеличите размер, не увеличивая количество подразделений с помощью `subdiv`, размер каждой ячейки увеличится, что приведет к менее детальному освещению.

<a id="entry-f9adefb769f2c5"></a>

### `subdiv`

Тип `int` · Запись `set_subdiv` · Чтение `get_subdiv` · Перечисление `VoxelGI.Subdiv` · По умолчанию `1`

Количество раз, когда нужно разделить сетку, над которой работает [VoxelGI](type-VoxelGI.md). Большее число приводит к более мелкой детализации и, следовательно, к более высокому визуальному качеству, тогда как меньшее число приводит к лучшей производительности.

## Константы и перечисления

<a id="entry-3efa3da7e0b59d"></a>

### `SUBDIV_64`

Значение `0` · Перечисление `Subdiv`

Используйте 64 подразделений. Это самая низкая настройка качества, но самая быстрая. Используйте ее, если можете, но особенно используйте ее на слабом оборудовании.

<a id="entry-567fd7bc1cccf4"></a>

### `SUBDIV_128`

Значение `1` · Перечисление `Subdiv`

Использовать 128 подразделений. Это настройка качества по умолчанию.

<a id="entry-b37233fd1569ff"></a>

### `SUBDIV_256`

Значение `2` · Перечисление `Subdiv`

Использовать 256 делений.

<a id="entry-782bd76f95ceb7"></a>

### `SUBDIV_512`

Значение `3` · Перечисление `Subdiv`

Использовать 512 подразбиений. Это настройка наивысшего качества, но медленная. На слабом оборудовании это может привести к остановке GPU.

<a id="entry-57c3d6b8025836"></a>

### `SUBDIV_MAX`

Значение `4` · Перечисление `Subdiv`

Представляет размер перечисления `Subdiv`.

## Дополнительные методы в дампе Windows

<a id="entry-8027e69dddaab0"></a>

### `set_probe_data(data: VoxelGIData) → void`

[voxel_gi.cpp, строка 273](../source/scene/83b85cc2f3f0ec.html#f30)

Записывает значение свойства `data`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-e96082a6f23ec4"></a>

### `get_probe_data() → VoxelGIData`

[voxel_gi.cpp, строка 285](../source/scene/83b85cc2f3f0ec.html#f31)

Возвращает значение свойства `data`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-43a8fdf5fc72a3"></a>

### `set_subdiv(subdiv: enum::VoxelGI.Subdiv) → void`

[voxel_gi.cpp, строка 289](../source/scene/83b85cc2f3f0ec.html#f32)

Записывает значение свойства `subdiv`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-44aacec44e0588"></a>

### `get_subdiv() → enum::VoxelGI.Subdiv`

[voxel_gi.cpp, строка 295](../source/scene/83b85cc2f3f0ec.html#f33)

Возвращает значение свойства `subdiv`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-eca9fb94fea0f3"></a>

### `set_size(size: Vector3) → void`

[voxel_gi.cpp, строка 299](../source/scene/83b85cc2f3f0ec.html#f34)

Записывает значение свойства `size`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-2ec199b3361a6a"></a>

### `get_size() → Vector3`

[voxel_gi.cpp, строка 305](../source/scene/83b85cc2f3f0ec.html#f35)

Возвращает значение свойства `size`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-616e003e2dc0d1"></a>

### `set_camera_attributes(camera_attributes: CameraAttributes) → void`

[voxel_gi.cpp, строка 309](../source/scene/83b85cc2f3f0ec.html#f36)

Записывает значение свойства `camera_attributes`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-afa2cdb1289023"></a>

### `get_camera_attributes() → CameraAttributes`

[voxel_gi.cpp, строка 317](../source/scene/83b85cc2f3f0ec.html#f37)

Возвращает значение свойства `camera_attributes`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/3d/voxel_gi.cpp](../source/scene/83b85cc2f3f0ec.html)
