# GPUParticlesCollisionSDF3D

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [GPUParticlesCollision3D](type-GPUParticlesCollision3D.md) → [VisualInstance3D](type-VisualInstance3D.md) → [Node3D](type-Node3D.md) → [Node](type-Node.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/GPUParticlesCollisionSDF3D.xml)

Запеченная знаковая форма столкновения частиц в трехмерном поле расстояний, влияющая на узлы [GPUParticles3D](type-GPUParticles3D.md).

Запеченная форма столкновения частиц со знаком поля расстояний 3D, влияющая на узлы [GPUParticles3D](type-GPUParticles3D.md).
Знаковые поля расстояний (SDF) позволяют эффективно представлять приблизительные формы столкновений для выпуклых и вогнутых объектов любой формы. Это более гибко, чем [GPUParticlesCollisionHeightField3D](type-GPUParticlesCollisionHeightField3D.md), но требует этапа запекания.
**Запекание:** Текстуру поля расстояний со знаком можно запечь, выбрав узел [GPUParticlesCollisionSDF3D](type-GPUParticlesCollisionSDF3D.md) в редакторе, а затем нажав **Запечь SDF** в верхней части 3D-окна просмотра. Любые *видимые* [MeshInstance3D](type-MeshInstance3D.md) в пределах `size` будут учитываться при запекании, независимо от их `GeometryInstance3D.gi_mode`.
**Примечание:** Запекание `texture` [GPUParticlesCollisionSDF3D](type-GPUParticlesCollisionSDF3D.md) возможно только в редакторе, так как нет метода запекания, доступного для использования в экспортированных проектах. Однако все еще возможно загружать предварительно запеченные [Texture3D](type-Texture3D.md) в его свойство `texture` в экспортированном проекте.
**Примечание:** `ParticleProcessMaterial.collision_mode` должен быть `ParticleProcessMaterial.COLLISION_RIGID` или `ParticleProcessMaterial.COLLISION_HIDE_ON_CONTACT` в материале процесса [GPUParticles3D](type-GPUParticles3D.md), чтобы столкновение работало.
**Примечание:** Столкновение частиц влияет только на [GPUParticles3D](type-GPUParticles3D.md), а не на [CPUParticles3D](type-CPUParticles3D.md).

core · Создание экземпляра через ClassDB доступно

## Методы

<a id="entry-8ef0ccfa629d29"></a>

### `get_bake_mask_value(layer_number: int) → bool`

[gpu_particles_collision_3d.cpp, строка 638](../source/scene/22bbc8c185a4f3.html#f40)

Модификаторы `const`

Возвращает, включен ли указанный слой `bake_mask`, учитывая `layer_number` от 1 до 32.

<a id="entry-fc976a2360e7b5"></a>

### `set_bake_mask_value(layer_number: int, value: bool) → void`

[gpu_particles_collision_3d.cpp, строка 627](../source/scene/22bbc8c185a4f3.html#f39)

На основе `value` включает или отключает указанный слой в `bake_mask`, учитывая `layer_number` от 1 до 32.

## Свойства

<a id="entry-ea54af9b43b072"></a>

### `bake_mask`

Тип `int` · Запись `set_bake_mask` · Чтение `get_bake_mask` · По умолчанию `4294967295`

Визуальные слои, которые следует учитывать при запекании SDF столкновения частиц. Только [MeshInstance3D](type-MeshInstance3D.md), чьи `VisualInstance3D.layers` соответствуют этому `bake_mask`, будут включены в сгенерированный SDF столкновения частиц. По умолчанию все объекты учитываются при запекании SDF столкновения частиц.

<a id="entry-e5c53d04619e8f"></a>

### `resolution`

Тип `int` · Запись `set_resolution` · Чтение `get_resolution` · Перечисление `GPUParticlesCollisionSDF3D.Resolution` · По умолчанию `2`

Разрешение запекания, используемое для поля расстояния со знаком `texture`. Текстуру необходимо запечь снова, чтобы изменения свойства `resolution` вступили в силу. Более высокие разрешения имеют большую стоимость производительности и требуют больше времени для запекания. Более высокие разрешения также приводят к более крупным запеченным текстурам, что приводит к увеличению требований к VRAM и пространству хранения. Чтобы улучшить производительность и сократить время запекания, используйте наименьшее возможное разрешение для объекта столкновения которое вы представляете.

<a id="entry-63160582f63405"></a>

### `size`

Тип `Vector3` · Запись `set_size` · Чтение `get_size` · По умолчанию `Vector3(2, 2, 2)`

Размер SDF столкновения в 3D-единицах. Для улучшения качества SDF `size` следует установить как можно меньше, при этом охватывая нужные вам части сцены.

<a id="entry-88695f6d58f6ea"></a>

### `texture`

Тип `Texture3D` · Запись `set_texture` · Чтение `get_texture`

Трехмерная текстура, представляющая поле расстояний со знаком.

<a id="entry-eaf94cab97b7a5"></a>

### `thickness`

Тип `float` · Запись `set_thickness` · Чтение `get_thickness` · По умолчанию `1.0`

Толщина формы столкновения. В отличие от других коллайдеров частиц, [GPUParticlesCollisionSDF3D](type-GPUParticlesCollisionSDF3D.md) на самом деле полый внутри. `thickness` можно увеличить, чтобы предотвратить туннелирование частиц через форму столкновения на высоких скоростях или при перемещении [GPUParticlesCollisionSDF3D](type-GPUParticlesCollisionSDF3D.md).

## Константы и перечисления

<a id="entry-a1c46e181b43c7"></a>

### `RESOLUTION_16`

Значение `0` · Перечисление `Resolution`

Запекаем поле расстояний со знаком 16×16×16. Это самый быстрый вариант, но и наименее точный.

<a id="entry-96ff3423c5a4bc"></a>

### `RESOLUTION_32`

Значение `1` · Перечисление `Resolution`

Запекаем поле расстояний со знаком 32×32×32.

<a id="entry-aa00969eefb145"></a>

### `RESOLUTION_64`

Значение `2` · Перечисление `Resolution`

Запекаем знаковое поле расстояний размером 64×64×64.

<a id="entry-847d70d1a188c8"></a>

### `RESOLUTION_128`

Значение `3` · Перечисление `Resolution`

Запекаем поле расстояний со знаком 128×128×128.

<a id="entry-91d554af88795f"></a>

### `RESOLUTION_256`

Значение `4` · Перечисление `Resolution`

Запекаем знаковое поле расстояний размером 256×256×256.

<a id="entry-3bac1196128309"></a>

### `RESOLUTION_512`

Значение `5` · Перечисление `Resolution`

Выпекаем поле расстояний со знаком 512×512×512. Это самый медленный вариант, но и самый точный.

<a id="entry-2242a8cdaa44c8"></a>

### `RESOLUTION_MAX`

Значение `6` · Перечисление `Resolution`

Представляет размер перечисления `Resolution`.

## Дополнительные методы в дампе Windows

<a id="entry-eca9fb94fea0f3"></a>

### `set_size(size: Vector3) → void`

[gpu_particles_collision_3d.cpp, строка 599](../source/scene/22bbc8c185a4f3.html#f33)

Записывает значение свойства `size`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-2ec199b3361a6a"></a>

### `get_size() → Vector3`

[gpu_particles_collision_3d.cpp, строка 605](../source/scene/22bbc8c185a4f3.html#f34)

Возвращает значение свойства `size`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-6a7f78c80b5468"></a>

### `set_resolution(resolution: enum::GPUParticlesCollisionSDF3D.Resolution) → void`

[gpu_particles_collision_3d.cpp, строка 609](../source/scene/22bbc8c185a4f3.html#f35)

Записывает значение свойства `resolution`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-bd0bf2b80d9430"></a>

### `get_resolution() → enum::GPUParticlesCollisionSDF3D.Resolution`

[gpu_particles_collision_3d.cpp, строка 614](../source/scene/22bbc8c185a4f3.html#f36)

Возвращает значение свойства `resolution`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-0a329fef099bf1"></a>

### `set_texture(texture: Texture3D) → void`

[gpu_particles_collision_3d.cpp, строка 643](../source/scene/22bbc8c185a4f3.html#f41)

Записывает значение свойства `texture`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-2163b6f85cd157"></a>

### `get_texture() → Texture3D`

[gpu_particles_collision_3d.cpp, строка 649](../source/scene/22bbc8c185a4f3.html#f42)

Возвращает значение свойства `texture`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-2666018879a9cc"></a>

### `set_thickness(thickness: float) → void`

[gpu_particles_collision_3d.cpp, строка 591](../source/scene/22bbc8c185a4f3.html#f31)

Записывает значение свойства `thickness`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-b431388a4b99fe"></a>

### `get_thickness() → float`

[gpu_particles_collision_3d.cpp, строка 595](../source/scene/22bbc8c185a4f3.html#f32)

Возвращает значение свойства `thickness`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-656d8c31803831"></a>

### `set_bake_mask(mask: int) → void`

[gpu_particles_collision_3d.cpp, строка 618](../source/scene/22bbc8c185a4f3.html#f37)

Записывает значение свойства `bake_mask`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-e955e5f58f5866"></a>

### `get_bake_mask() → int`

[gpu_particles_collision_3d.cpp, строка 623](../source/scene/22bbc8c185a4f3.html#f38)

Возвращает значение свойства `bake_mask`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/3d/gpu_particles_collision_3d.cpp](../source/scene/22bbc8c185a4f3.html)
