# GPUParticlesCollisionHeightField3D

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [GPUParticlesCollision3D](type-GPUParticlesCollision3D.md) → [VisualInstance3D](type-VisualInstance3D.md) → [Node3D](type-Node3D.md) → [Node](type-Node.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/GPUParticlesCollisionHeightField3D.xml)

Трехмерная форма столкновения частиц в реальном времени, имеющая форму карты высот, влияющая на узлы [GPUParticles3D](type-GPUParticles3D.md).

Форма столкновения 3D-частиц в реальном времени в форме карты высот, влияющая на узлы [GPUParticles3D](type-GPUParticles3D.md).
Формы карты высот позволяют эффективно представлять столкновения для выпуклых и вогнутых объектов с одним «полом» (например, ландшафтом). Это менее гибко, чем [GPUParticlesCollisionSDF3D](type-GPUParticlesCollisionSDF3D.md), но не требует этапа запекания.
[GPUParticlesCollisionHeightField3D](type-GPUParticlesCollisionHeightField3D.md) также может быть регенерировано в реальном времени при перемещении, при перемещении камеры или даже непрерывно. Это делает [GPUParticlesCollisionHeightField3D](type-GPUParticlesCollisionHeightField3D.md) хорошим выбором для погодных эффектов, таких как дождь и снег, и игр с высокодинамичной геометрией. Однако этот класс ограничен, поскольку карты высот не могут отображать выступы (например, в помещениях или пещерах).
**Примечание:** `ParticleProcessMaterial.collision_mode` должен быть `true` для материала процесса [GPUParticles3D](type-GPUParticles3D.md), чтобы столкновение работало.
**Примечание:** Столкновение частиц влияет только на [GPUParticles3D](type-GPUParticles3D.md), а не на [CPUParticles3D](type-CPUParticles3D.md).

core · Создание экземпляра через ClassDB доступно

## Методы

<a id="entry-635d5260df7998"></a>

### `get_heightfield_mask_value(layer_number: int) → bool`

[gpu_particles_collision_3d.cpp, строка 825](../source/scene/22bbc8c185a4f3.html#f59)

Модификаторы `const`

Возвращает `true`, если указанный слой `heightfield_mask` включен, учитывая `layer_number` между `1` и `20` включительно.

<a id="entry-577af43e6f70db"></a>

### `set_heightfield_mask_value(layer_number: int, value: bool) → void`

[gpu_particles_collision_3d.cpp, строка 813](../source/scene/22bbc8c185a4f3.html#f58)

На основе `value` включает или отключает указанный слой в `heightfield_mask` с учетом `layer_number` между `1` и `20` включительно.

## Свойства

<a id="entry-22cc6df0d7abb6"></a>

### `follow_camera_enabled`

Тип `bool` · Запись `set_follow_camera_enabled` · Чтение `is_follow_camera_enabled` · По умолчанию `false`

Если `true`, [GPUParticlesCollisionHeightField3D](type-GPUParticlesCollisionHeightField3D.md) будет следовать за текущей камерой в глобальном пространстве. [GPUParticlesCollisionHeightField3D](type-GPUParticlesCollisionHeightField3D.md) не обязательно должен быть дочерним узлом [Camera3D](type-Camera3D.md), чтобы это работало.
Следование за камерой имеет издержки производительности, так как это заставит карту высот обновляться при каждом движении камеры. Рассмотрите возможность снижения `resolution` для повышения производительности, если `follow_camera_enabled` имеет значение `true`.

<a id="entry-c1d9b89129ca60"></a>

### `heightfield_mask`

Тип `int` · Запись `set_heightfield_mask` · Чтение `get_heightfield_mask` · По умолчанию `1048575`

Визуальные слои, которые следует учитывать при обновлении карты высот. Только [MeshInstance3D](type-MeshInstance3D.md), чьи `VisualInstance3D.layers` соответствуют этому `heightfield_mask`, будут включены в обновление столкновения карты высот. По умолчанию все 20 видимых пользователю слоев учитываются для обновления столкновения карты высот.
**Примечание:** Поскольку `heightfield_mask` позволяет хранить в общей сложности 32 слоя, есть еще 12 слоев, которые используются только внутренне движком и не отображаются в редакторе. Установка `heightfield_mask` с помощью скрипта позволяет переключать эти зарезервированные слои, что может быть полезно для плагинов редактора.
Чтобы настроить `heightfield_mask` проще с помощью скрипта, используйте `get_heightfield_mask_value` и `set_heightfield_mask_value`.

<a id="entry-e5c53d04619e8f"></a>

### `resolution`

Тип `int` · Запись `set_resolution` · Чтение `get_resolution` · Перечисление `GPUParticlesCollisionHeightField3D.Resolution` · По умолчанию `2`

Более высокие разрешения могут точнее отображать мелкие детали в больших сценах, за счет снижения производительности. Если `update_mode` — это `UPDATE_MODE_ALWAYS`, рассмотрите возможность использования самого низкого возможного разрешения.

<a id="entry-63160582f63405"></a>

### `size`

Тип `Vector3` · Запись `set_size` · Чтение `get_size` · По умолчанию `Vector3(2, 2, 2)`

Размер карты высот столкновения в 3D-единицах. Для улучшения качества карты высот `size` следует установить как можно меньше, при этом охватывая нужные вам части сцены.

<a id="entry-8677a7c819da9a"></a>

### `update_mode`

Тип `int` · Запись `set_update_mode` · Чтение `get_update_mode` · Перечисление `GPUParticlesCollisionHeightField3D.UpdateMode` · По умолчанию `0`

Политика обновления, используемая для сгенерированной карты высот.

## Константы и перечисления

<a id="entry-91d554af88795f"></a>

### `RESOLUTION_256`

Значение `0` · Перечисление `Resolution`

Сгенерировать карту высот 256×256. Предназначено для сцен небольшого масштаба или более крупных сцен без далеких частиц.

<a id="entry-3bac1196128309"></a>

### `RESOLUTION_512`

Значение `1` · Перечисление `Resolution`

Сгенерировать карту высот 512×512. Предназначено для сцен среднего масштаба или более крупных сцен без далеких частиц.

<a id="entry-ce11279236f7c3"></a>

### `RESOLUTION_1024`

Значение `2` · Перечисление `Resolution`

Сгенерировать карту высот 1024×1024. Предназначено для больших сцен с удаленными частицами.

<a id="entry-ede6fc9bb39a10"></a>

### `RESOLUTION_2048`

Значение `3` · Перечисление `Resolution`

Сгенерировать карту высот 2048×2048. Предназначено для очень больших сцен с удаленными частицами.

<a id="entry-4f4992e51c028e"></a>

### `RESOLUTION_4096`

Значение `4` · Перечисление `Resolution`

Сгенерировать карту высот 4096×4096. Предназначено для огромных сцен с удаленными частицами.

<a id="entry-9d5b38661905e6"></a>

### `RESOLUTION_8192`

Значение `5` · Перечисление `Resolution`

Сгенерировать карту высот 8192×8192. Предназначено для гигантских сцен с удаленными частицами.

<a id="entry-2242a8cdaa44c8"></a>

### `RESOLUTION_MAX`

Значение `6` · Перечисление `Resolution`

Представляет размер перечисления `Resolution`.

<a id="entry-174373a143e820"></a>

### `UPDATE_MODE_WHEN_MOVED`

Значение `0` · Перечисление `UpdateMode`

Обновляйте карту высот только при перемещении узла [GPUParticlesCollisionHeightField3D](type-GPUParticlesCollisionHeightField3D.md) или при перемещении камеры, если `follow_camera_enabled` имеет значение `true`. Обновление можно принудительно выполнить, слегка переместив [GPUParticlesCollisionHeightField3D](type-GPUParticlesCollisionHeightField3D.md) в любом направлении или вызвав `RenderingServer.particles_collision_height_field_update`.

<a id="entry-ab67877d851407"></a>

### `UPDATE_MODE_ALWAYS`

Значение `1` · Перечисление `UpdateMode`

Обновляйте карту высот каждый кадр. Это имеет значительные затраты производительности. Это обновление следует использовать только тогда, когда геометрия, с которой могут сталкиваться частицы, существенно изменяется во время игры.

## Дополнительные методы в дампе Windows

<a id="entry-eca9fb94fea0f3"></a>

### `set_size(size: Vector3) → void`

[gpu_particles_collision_3d.cpp, строка 773](../source/scene/22bbc8c185a4f3.html#f50)

Записывает значение свойства `size`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-2ec199b3361a6a"></a>

### `get_size() → Vector3`

[gpu_particles_collision_3d.cpp, строка 780](../source/scene/22bbc8c185a4f3.html#f51)

Возвращает значение свойства `size`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-4aa62e91f9389d"></a>

### `set_resolution(resolution: enum::GPUParticlesCollisionHeightField3D.Resolution) → void`

[gpu_particles_collision_3d.cpp, строка 784](../source/scene/22bbc8c185a4f3.html#f52)

Записывает значение свойства `resolution`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-da5843e2a0b245"></a>

### `get_resolution() → enum::GPUParticlesCollisionHeightField3D.Resolution`

[gpu_particles_collision_3d.cpp, строка 791](../source/scene/22bbc8c185a4f3.html#f53)

Возвращает значение свойства `resolution`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-3001bad4aad7f1"></a>

### `set_update_mode(update_mode: enum::GPUParticlesCollisionHeightField3D.UpdateMode) → void`

[gpu_particles_collision_3d.cpp, строка 795](../source/scene/22bbc8c185a4f3.html#f54)

Записывает значение свойства `update_mode`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-1b1c5dff554353"></a>

### `get_update_mode() → enum::GPUParticlesCollisionHeightField3D.UpdateMode`

[gpu_particles_collision_3d.cpp, строка 800](../source/scene/22bbc8c185a4f3.html#f55)

Возвращает значение свойства `update_mode`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-ec36982dbe4d55"></a>

### `set_heightfield_mask(heightfield_mask: int) → void`

[gpu_particles_collision_3d.cpp, строка 804](../source/scene/22bbc8c185a4f3.html#f56)

Записывает значение свойства `heightfield_mask`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-13333a4850251f"></a>

### `get_heightfield_mask() → int`

[gpu_particles_collision_3d.cpp, строка 809](../source/scene/22bbc8c185a4f3.html#f57)

Возвращает значение свойства `heightfield_mask`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-f15ee0058d82f2"></a>

### `set_follow_camera_enabled(enabled: bool) → void`

[gpu_particles_collision_3d.cpp, строка 831](../source/scene/22bbc8c185a4f3.html#f60)

Записывает значение свойства `follow_camera_enabled`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-27df860ad60274"></a>

### `is_follow_camera_enabled() → bool`

[gpu_particles_collision_3d.cpp, строка 836](../source/scene/22bbc8c185a4f3.html#f61)

Возвращает значение свойства `follow_camera_enabled`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/3d/gpu_particles_collision_3d.cpp](../source/scene/22bbc8c185a4f3.html)
