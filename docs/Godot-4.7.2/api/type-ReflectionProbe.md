# ReflectionProbe

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [VisualInstance3D](type-VisualInstance3D.md) → [Node3D](type-Node3D.md) → [Node](type-Node.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/ReflectionProbe.xml)

Фиксирует окружающую обстановку для создания быстрых и точных отражений из заданной точки.

Захватывает свое окружение в виде кубической карты и сохраняет ее версии с увеличивающимися уровнями размытия для имитации различных шероховатостей материалов.
[ReflectionProbe](type-ReflectionProbe.md) используется для создания высококачественных отражений при низких затратах производительности (когда `update_mode` равно `UPDATE_ONCE`). [ReflectionProbe](type-ReflectionProbe.md)-ы можно плавно смешивать друг с другом и с остальной частью сцены. [ReflectionProbe](type-ReflectionProbe.md)-ы также могут комбинироваться с [VoxelGI](type-VoxelGI.md), SDFGI (`Environment.sdfgi_enabled`) и отражениями в экранном пространстве (`Environment.ssr_enabled`) для получения более точных отражений в определенных областях. [ReflectionProbe](type-ReflectionProbe.md)-ы визуализируют все объекты в пределах `cull_mask`, поэтому их обновление может быть довольно затратным. Лучше всего обновить их один раз, добавив важные статические объекты, и больше не трогать.
**Примечание:** В отличие от [VoxelGI](type-VoxelGI.md) и SDFGI, [ReflectionProbe](type-ReflectionProbe.md) получают свою среду только из узла [WorldEnvironment](type-WorldEnvironment.md). Если указать ресурс [Environment](type-Environment.md) в узле [Camera3D](type-Camera3D.md), он будет проигнорирован [ReflectionProbe](type-ReflectionProbe.md). Это может привести к неправильному освещению внутри [ReflectionProbe](type-ReflectionProbe.md).
**Примечание:** При использовании метода Mobile рендеринга на каждом ресурсе сетки могут отображаться только `8` reflection отражения, тогда как метод Compatibility рендеринга поддерживает только до `2` Reflection Probe на каждой сетке. Попытка отобразить более `8` reflection отражения на одном ресурсе сетки с помощью Mobile рендеринга приведет к мерцанию зондов отражения при движении камеры, в то время как Compatibility рендеринга не будет отображать никаких дополнительных зондов, если используется более `2` Reflection Probe.
**Примечание:** При использовании метода Mobile рендеринга Reflection Probe будут правильно воздействовать только на те сетки, видимость AABB которых пересекается с AABB Reflection Probe. При использовании шейдера для деформации сетки, выходящей за пределы AABB, необходимо увеличить `GeometryInstance3D.extra_cull_margin` сетки. В противном случае Reflection Probe может быть не виден на сетке.

core · Создание экземпляра через ClassDB доступно

## Руководства

- [Reflection probes](../manual/tutorials/3d/global_illumination/reflection_probes.html)

## Свойства

<a id="entry-d015d6fcbfa2a6"></a>

### `ambient_color`

Тип `Color` · Запись `set_ambient_color` · Чтение `get_ambient_color` · По умолчанию `Color(0, 0, 0, 1)`

Пользовательский цвет окружения для использования в поле [ReflectionProbe](type-ReflectionProbe.md), определенном его `size`. Действует только если `ambient_mode` — `AMBIENT_COLOR`.

<a id="entry-3df4a79a2d5bea"></a>

### `ambient_color_energy`

Тип `float` · Запись `set_ambient_color_energy` · Чтение `get_ambient_color_energy` · По умолчанию `1.0`

Пользовательская энергия окружающего цвета для использования в поле [ReflectionProbe](type-ReflectionProbe.md), определенном его `size`. Действует только если `ambient_mode` равно `AMBIENT_COLOR`.

<a id="entry-72aceecabdc640"></a>

### `ambient_mode`

Тип `int` · Запись `set_ambient_mode` · Чтение `get_ambient_mode` · Перечисление `ReflectionProbe.AmbientMode` · По умолчанию `1`

Цвет окружающего пространства для использования в поле [ReflectionProbe](type-ReflectionProbe.md), определенном его `size`. Цвет окружающего пространства будет плавно смешиваться с другими [ReflectionProbe](type-ReflectionProbe.md) и остальной частью сцены (за пределами поля [ReflectionProbe](type-ReflectionProbe.md), определенного его `size`).

<a id="entry-0e75ec299ed960"></a>

### `blend_distance`

Тип `float` · Запись `set_blend_distance` · Чтение `get_blend_distance` · По умолчанию `1.0`

Определяет расстояние в метрах, на котором зонд сливается с сценой.

<a id="entry-5255e28c8f130f"></a>

### `box_projection`

Тип `bool` · Запись `set_enable_box_projection` · Чтение `is_box_projection_enabled` · По умолчанию `false`

Если `true`, включает проекцию коробки. Это делает отражения более правильными в прямоугольных комнатах, смещая центр отражения в зависимости от расположения камеры.
**Примечание:** Чтобы лучше подогнать прямоугольные комнаты, которые не выровнены по сетке, можно повернуть узел [ReflectionProbe](type-ReflectionProbe.md).

<a id="entry-aab728b40d7920"></a>

### `cull_mask`

Тип `int` · Запись `set_cull_mask` · Чтение `get_cull_mask` · По умолчанию `1048575`

Устанавливает маску отбраковки, которая определяет, какие объекты рисуются этим зондом. Каждый [VisualInstance3D](type-VisualInstance3D.md) со слоем, включенным в эту маску отбраковки, будет визуализирован зондом. Лучше всего включать только крупные объекты, которые, вероятно, займут много места в отражении, чтобы сэкономить на стоимости рендеринга.
Это также можно использовать для предотвращения отражения объекта от самого себя (например, [ReflectionProbe](type-ReflectionProbe.md), центрированный на транспортном средстве).

<a id="entry-0210bc6e4fcd78"></a>

### `enable_shadows`

Тип `bool` · Запись `set_enable_shadows` · Чтение `are_shadows_enabled` · По умолчанию `false`

Если `true`, вычисляет тени в зонде отражения. Это замедляет рендеринг зонда отражения; вы можете отключить это, если используете `UPDATE_ALWAYS` `update_mode`.

<a id="entry-c37e4db888f30c"></a>

### `intensity`

Тип `float` · Запись `set_intensity` · Чтение `get_intensity` · По умолчанию `1.0`

Определяет интенсивность отражения. Интенсивность модулирует силу отражения.

<a id="entry-55740d8f02ccdc"></a>

### `interior`

Тип `bool` · Запись `set_as_interior` · Чтение `is_set_as_interior` · По умолчанию `false`

Если `true`, отражения будут игнорировать влияние неба.

<a id="entry-3ab7ca5fbb6970"></a>

### `max_distance`

Тип `float` · Запись `set_max_distance` · Чтение `get_max_distance` · По умолчанию `0.0`

Максимальное расстояние от [ReflectionProbe](type-ReflectionProbe.md), на котором может находиться объект, прежде чем он будет отсечен. Уменьшите это значение, чтобы улучшить производительность, особенно при использовании `UPDATE_ALWAYS` `update_mode`.
**Примечание:** Максимальное расстояние отражения всегда по крайней мере равно протяженности зонда. Это означает, что уменьшение `max_distance` не всегда будет отсеивать объекты из отражений, особенно если область зонда отражения, определяемая его `size`, уже велика.

<a id="entry-8725318afc2d1b"></a>

### `mesh_lod_threshold`

Тип `float` · Запись `set_mesh_lod_threshold` · Чтение `get_mesh_lod_threshold` · По умолчанию `1.0`

Автоматическое смещение LOD для использования сеток, визуализируемых в [ReflectionProbe](type-ReflectionProbe.md) (это аналог `Viewport.mesh_lod_threshold`). Более высокие значения будут использовать менее подробные версии сеток, которые имеют сгенерированные вариации LOD. Если установлено значение `0.0`, автоматический LOD отключен. Увеличьте `mesh_lod_threshold`, чтобы улучшить производительность за счет детализации геометрии, особенно при использовании `UPDATE_ALWAYS` `update_mode`.
**Примечание:** `mesh_lod_threshold` не влияет на диапазоны видимости [GeometryInstance3D](type-GeometryInstance3D.md) (также известные как «ручной» LOD или иерархический LOD).

<a id="entry-dc5fe487db50dd"></a>

### `origin_offset`

Тип `Vector3` · Запись `set_origin_offset` · Чтение `get_origin_offset` · По умолчанию `Vector3(0, 0, 0)`

Устанавливает смещение начала координат, которое будет использоваться, когда этот [ReflectionProbe](type-ReflectionProbe.md) находится в режиме `box_projection`. Это может быть установлено на ненулевое значение, чтобы гарантировать, что отражение вписывается в прямоугольную комнату, одновременно уменьшая количество объектов, которые «мешают» отражению.

<a id="entry-42f4a8092847ac"></a>

### `reflection_mask`

Тип `int` · Запись `set_reflection_mask` · Чтение `get_reflection_mask` · По умолчанию `1048575`

Устанавливает маску отражения, которая определяет, какие объекты имеют отражения, примененные этим зондом. Каждый [VisualInstance3D](type-VisualInstance3D.md) со слоем, включенным в эту маску отражения, будет иметь отражения, примененные этим зондом. См. также `cull_mask`, который можно использовать для исключения объектов из отражения, при этом оставляя их под воздействием [ReflectionProbe](type-ReflectionProbe.md).

<a id="entry-63160582f63405"></a>

### `size`

Тип `Vector3` · Запись `set_size` · Чтение `get_size` · По умолчанию `Vector3(20, 20, 20)`

Размер зонда отражения. Чем больше размер, тем больше пространства охватывает зонд, что снижает воспринимаемое разрешение. Лучше всего сохранять размер только настолько большим, насколько это необходимо.
**Примечание:** Чтобы лучше подогнать области, которые не выровнены по сетке, можно вращать узел [ReflectionProbe](type-ReflectionProbe.md).

<a id="entry-8677a7c819da9a"></a>

### `update_mode`

Тип `int` · Запись `set_update_mode` · Чтение `get_update_mode` · Перечисление `ReflectionProbe.UpdateMode` · По умолчанию `0`

Устанавливает частоту обновления [ReflectionProbe](type-ReflectionProbe.md). Может быть `UPDATE_ONCE` или `UPDATE_ALWAYS`.

## Константы и перечисления

<a id="entry-567a802b53c613"></a>

### `UPDATE_ONCE`

Значение `0` · Перечисление `UpdateMode`

Обновите зонд один раз в следующем кадре (рекомендуется для большинства объектов). Соответствующая карта яркости будет сгенерирована в течение следующих шести кадров. Это занимает больше времени для обновления, чем `UPDATE_ALWAYS`, но имеет меньшие затраты производительности и может привести к более качественным отражениям. ReflectionProbe обновляется, когда изменяется его преобразование, но не когда изменяется близлежащая геометрия. Вы можете принудительно обновить [ReflectionProbe](type-ReflectionProbe.md), слегка переместив [ReflectionProbe](type-ReflectionProbe.md) в любом направлении.

<a id="entry-9b371c250789b5"></a>

### `UPDATE_ALWAYS`

Значение `1` · Перечисление `UpdateMode`

Обновлять зонд каждый кадр. Это обеспечивает лучшие результаты для быстро движущихся динамических объектов (например, автомобилей). Однако это имеет значительные затраты производительности. Из-за затрат рекомендуется использовать только один ReflectionProbe с `UPDATE_ALWAYS` максимум на сцену. Для всех других случаев использования используйте `UPDATE_ONCE`.

<a id="entry-a7f4bfb326c279"></a>

### `AMBIENT_DISABLED`

Значение `0` · Перечисление `AmbientMode`

Не применяйте никакого окружающего освещения внутри поля [ReflectionProbe](type-ReflectionProbe.md), определенного его `size`.

<a id="entry-865e4daa590a73"></a>

### `AMBIENT_ENVIRONMENT`

Значение `1` · Перечисление `AmbientMode`

Применить автоматически генерируемое окружающее освещение внутри поля [ReflectionProbe](type-ReflectionProbe.md), определяемого его `size`.

<a id="entry-c284fcc5fbd43b"></a>

### `AMBIENT_COLOR`

Значение `2` · Перечисление `AmbientMode`

Применить пользовательское окружающее освещение внутри поля [ReflectionProbe](type-ReflectionProbe.md), определяемого его `size`. См. `ambient_color` и `ambient_color_energy`.

## Дополнительные методы в дампе Windows

<a id="entry-3542d8356d31d3"></a>

### `set_intensity(intensity: float) → void`

[reflection_probe.cpp, строка 37](../source/scene/b278aaeb779012.html#f0)

Записывает значение свойства `intensity`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-a1bf30c505b65f"></a>

### `get_intensity() → float`

[reflection_probe.cpp, строка 42](../source/scene/b278aaeb779012.html#f1)

Возвращает значение свойства `intensity`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-b7596ffe87df53"></a>

### `set_blend_distance(blend_distance: float) → void`

[reflection_probe.cpp, строка 46](../source/scene/b278aaeb779012.html#f2)

Записывает значение свойства `blend_distance`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-b0783fe8af0dc1"></a>

### `get_blend_distance() → float`

[reflection_probe.cpp, строка 52](../source/scene/b278aaeb779012.html#f3)

Возвращает значение свойства `blend_distance`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-7afde93a89445a"></a>

### `set_ambient_mode(ambient: enum::ReflectionProbe.AmbientMode) → void`

[reflection_probe.cpp, строка 56](../source/scene/b278aaeb779012.html#f4)

Записывает значение свойства `ambient_mode`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-2a8b1c572011c9"></a>

### `get_ambient_mode() → enum::ReflectionProbe.AmbientMode`

[reflection_probe.cpp, строка 62](../source/scene/b278aaeb779012.html#f5)

Возвращает значение свойства `ambient_mode`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-056e39a6516c27"></a>

### `set_ambient_color(ambient: Color) → void`

[reflection_probe.cpp, строка 66](../source/scene/b278aaeb779012.html#f6)

Записывает значение свойства `ambient_color`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-3dc626b4f6292a"></a>

### `get_ambient_color() → Color`

[reflection_probe.cpp, строка 80](../source/scene/b278aaeb779012.html#f9)

Возвращает значение свойства `ambient_color`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-87433a3de3f70b"></a>

### `set_ambient_color_energy(ambient_energy: float) → void`

[reflection_probe.cpp, строка 71](../source/scene/b278aaeb779012.html#f7)

Записывает значение свойства `ambient_color_energy`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-a5f51943e345b6"></a>

### `get_ambient_color_energy() → float`

[reflection_probe.cpp, строка 76](../source/scene/b278aaeb779012.html#f8)

Возвращает значение свойства `ambient_color_energy`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-d5d9ff3ec4f01e"></a>

### `set_max_distance(max_distance: float) → void`

[reflection_probe.cpp, строка 84](../source/scene/b278aaeb779012.html#f10)

Записывает значение свойства `max_distance`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-f17d3cd70285d7"></a>

### `get_max_distance() → float`

[reflection_probe.cpp, строка 90](../source/scene/b278aaeb779012.html#f11)

Возвращает значение свойства `max_distance`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-7a194c0b7f9546"></a>

### `set_mesh_lod_threshold(ratio: float) → void`

[reflection_probe.cpp, строка 94](../source/scene/b278aaeb779012.html#f12)

Записывает значение свойства `mesh_lod_threshold`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-8d47fe998b6acc"></a>

### `get_mesh_lod_threshold() → float`

[reflection_probe.cpp, строка 99](../source/scene/b278aaeb779012.html#f13)

Возвращает значение свойства `mesh_lod_threshold`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-eca9fb94fea0f3"></a>

### `set_size(size: Vector3) → void`

[reflection_probe.cpp, строка 103](../source/scene/b278aaeb779012.html#f14)

Записывает значение свойства `size`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-2ec199b3361a6a"></a>

### `get_size() → Vector3`

[reflection_probe.cpp, строка 123](../source/scene/b278aaeb779012.html#f15)

Возвращает значение свойства `size`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-a682bbac412c91"></a>

### `set_origin_offset(origin_offset: Vector3) → void`

[reflection_probe.cpp, строка 127](../source/scene/b278aaeb779012.html#f16)

Записывает значение свойства `origin_offset`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-ba407a544e1cf3"></a>

### `get_origin_offset() → Vector3`

[reflection_probe.cpp, строка 142](../source/scene/b278aaeb779012.html#f17)

Возвращает значение свойства `origin_offset`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-0c4eb9d6a364c7"></a>

### `set_as_interior(enable: bool) → void`

[reflection_probe.cpp, строка 155](../source/scene/b278aaeb779012.html#f20)

Записывает значение свойства `interior`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-447b5a720765bc"></a>

### `is_set_as_interior() → bool`

[reflection_probe.cpp, строка 160](../source/scene/b278aaeb779012.html#f21)

Возвращает значение свойства `interior`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-5b056356fe2c71"></a>

### `set_enable_box_projection(enable: bool) → void`

[reflection_probe.cpp, строка 146](../source/scene/b278aaeb779012.html#f18)

Записывает значение свойства `box_projection`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-42ffd58f5bfea8"></a>

### `is_box_projection_enabled() → bool`

[reflection_probe.cpp, строка 151](../source/scene/b278aaeb779012.html#f19)

Возвращает значение свойства `box_projection`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-45e50a377dbe98"></a>

### `set_enable_shadows(enable: bool) → void`

[reflection_probe.cpp, строка 164](../source/scene/b278aaeb779012.html#f22)

Записывает значение свойства `enable_shadows`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-f87938fceb96d2"></a>

### `are_shadows_enabled() → bool`

[reflection_probe.cpp, строка 169](../source/scene/b278aaeb779012.html#f23)

Возвращает значение свойства `enable_shadows`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-9a04b24d8207d0"></a>

### `set_cull_mask(layers: int) → void`

[reflection_probe.cpp, строка 173](../source/scene/b278aaeb779012.html#f24)

Записывает значение свойства `cull_mask`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-6953e01013d012"></a>

### `get_cull_mask() → int`

[reflection_probe.cpp, строка 178](../source/scene/b278aaeb779012.html#f25)

Возвращает значение свойства `cull_mask`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-3181ff4a042526"></a>

### `set_reflection_mask(layers: int) → void`

[reflection_probe.cpp, строка 182](../source/scene/b278aaeb779012.html#f26)

Записывает значение свойства `reflection_mask`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-2b4d4c8da7178c"></a>

### `get_reflection_mask() → int`

[reflection_probe.cpp, строка 187](../source/scene/b278aaeb779012.html#f27)

Возвращает значение свойства `reflection_mask`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-72e3dd7e36d649"></a>

### `set_update_mode(mode: enum::ReflectionProbe.UpdateMode) → void`

[reflection_probe.cpp, строка 191](../source/scene/b278aaeb779012.html#f28)

Записывает значение свойства `update_mode`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-42ede7df98cde6"></a>

### `get_update_mode() → enum::ReflectionProbe.UpdateMode`

[reflection_probe.cpp, строка 196](../source/scene/b278aaeb779012.html#f29)

Возвращает значение свойства `update_mode`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/3d/reflection_probe.cpp](../source/scene/b278aaeb779012.html)
