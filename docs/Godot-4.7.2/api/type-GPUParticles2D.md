# GPUParticles2D

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Node2D](type-Node2D.md) → [CanvasItem](type-CanvasItem.md) → [Node](type-Node.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/GPUParticles2D.xml)

Двумерный излучатель частиц.

Узел 2D-частиц, используемый для создания различных систем частиц и эффектов. [GPUParticles2D](type-GPUParticles2D.md) содержит излучатель, который генерирует некоторое количество частиц с заданной скоростью.
Используйте свойство `process_material`, чтобы добавить [ParticleProcessMaterial](type-ParticleProcessMaterial.md) для настройки внешнего вида и поведения частиц. В качестве альтернативы вы можете добавить [ShaderMaterial](type-ShaderMaterial.md), который будет применен ко всем частицам.
2D-частицы могут опционально сталкиваться с узлами [LightOccluder2D](type-LightOccluder2D.md), но они не сталкиваются с узлами [PhysicsBody2D](type-PhysicsBody2D.md).

core · Создание экземпляра через ClassDB доступно

## Руководства

- [Particle systems (2D)](../manual/tutorials/2d/particle_systems_2d.html)
- [2D Particles Demo](https://godotengine.org/asset-library/asset/2724)
- [2D Dodge The Creeps Demo (uses GPUParticles2D for the trail behind the player)](https://godotengine.org/asset-library/asset/2712)

## Методы

<a id="entry-80e62e1355ca43"></a>

### `capture_rect() → Rect2`

[gpu_particles_2d.cpp, строка 414](../source/scene/c8138b8c4ec9da.html#f51)

Модификаторы `const`

Возвращает прямоугольник, содержащий позиции всех существующих частиц.
**Примечание:** При использовании потокового рендеринга этот метод синхронизирует поток рендеринга. Частый его вызов может негативно сказаться на производительности.

<a id="entry-f431b31387dfa8"></a>

### `convert_from_particles(particles: Node) → void`

[gpu_particles_2d.cpp, строка 524](../source/scene/c8138b8c4ec9da.html#f63)

Устанавливает свойства этого узла в соответствии с заданным узлом [CPUParticles2D](type-CPUParticles2D.md).

<a id="entry-b6e92c90d6188b"></a>

### `emit_particle(xform: Transform2D, velocity: Vector2, color: Color, custom: Color, flags: int) → void`

[gpu_particles_2d.cpp, строка 452](../source/scene/c8138b8c4ec9da.html#f55)

Выпускает одну частицу. Применяются ли `xform`, `velocity`, `color` и `custom`, зависит от значения `flags`. См. `EmitFlags`.
ParticleProcessMaterial по умолчанию перезапишет `color` и будет использовать содержимое `custom` как `(rotation, age, animation, life)`.
**Примечание:** `emit_particle` поддерживается только в методах рендеринга Forward+ и Mobile, но не Compatibility.

<a id="entry-52344fbb63d62f"></a>

### `request_particles_process(process_time: float, process_time_residual: float = 0) → void`

[gpu_particles_2d.cpp, строка 374](../source/scene/c8138b8c4ec9da.html#f49)

Запрашивает у частиц дополнительное время обработки в течение одного кадра.
`process_time` определяет время обработки частиц при включенном излучении. `process_time_residual` определяет время обработки частиц при выключенном излучении для моделирования. В сочетании с `speed_scale`, установленным на `0.0`, это полезно для возможности поиска временной шкалы системы частиц.

<a id="entry-a16f2252db841a"></a>

### `restart(keep_seed: bool = false) → void`

[gpu_particles_2d.cpp, строка 506](../source/scene/c8138b8c4ec9da.html#f62)

Перезапускает цикл испускания частиц, очищая существующие частицы. Чтобы избежать исчезновения частиц из области просмотра, дождитесь сигнала `finished` перед вызовом.
**Примечание:** Сигнал `finished` испускается только эмиттерами `one_shot`.
Если `keep_seed` равен `true`, текущее случайное начальное число будет сохранено. Полезно для поиска и воспроизведения.

## Свойства

<a id="entry-1f819ff4ee4dba"></a>

### `amount`

Тип `int` · Запись `set_amount` · Чтение `get_amount` · По умолчанию `8`

Количество частиц, испускаемых за один цикл испускания. Эффективная скорость испускания равна `(amount * amount_ratio) / life` частиц в секунду. Более высокие значения увеличат требования к графическому процессору, даже если не все частицы видны в данный момент времени или если `amount_ratio` уменьшено.
**Примечание:** Изменение этого значения приведет к перезапуску системы частиц. Чтобы избежать этого, измените `amount_ratio`.

<a id="entry-145cf3f355d91b"></a>

### `amount_ratio`

Тип `float` · Запись `set_amount_ratio` · Чтение `get_amount_ratio` · По умолчанию `1.0`

Соотношение частиц, которые должны быть фактически испущены. Если установлено значение ниже `1.0`, это установит количество испускаемых частиц за время жизни на `amount * amount_ratio`. В отличие от изменения `amount`, изменение `amount_ratio` во время испускания не влияет на уже испущенные частицы и не приводит к перезапуску системы частиц. `amount_ratio` можно использовать для создания эффектов, которые заставляют количество испускаемых частиц меняться со временем.
**Примечание:** Уменьшение `amount_ratio` не дает выигрыша в производительности, поскольку ресурсы должны быть выделены и обработаны для общего `amount` частиц независимо от `amount_ratio`. Если вы не собираетесь изменять количество испускаемых частиц во время испускания частиц, убедитесь, что `amount_ratio` установлено на `1` и вместо этого измените `amount` по своему усмотрению.

<a id="entry-1d56a6b1325b4c"></a>

### `collision_base_size`

Тип `float` · Запись `set_collision_base_size` · Чтение `get_collision_base_size` · По умолчанию `1.0`

Множитель радиуса столкновения частиц. `1.0` соответствует размеру спрайта. Если частицы кажутся тонущими в земле при столкновении, увеличьте это значение. Если частицы кажутся плавающими при столкновении, уменьшите это значение. Действует только если `ParticleProcessMaterial.collision_mode` равен `ParticleProcessMaterial.COLLISION_RIGID` или `ParticleProcessMaterial.COLLISION_HIDE_ON_CONTACT`.
**Примечание:** Частицы всегда имеют сферическую форму столкновения.

<a id="entry-8c9bd0680afcc1"></a>

### `draw_order`

Тип `int` · Запись `set_draw_order` · Чтение `get_draw_order` · Перечисление `GPUParticles2D.DrawOrder` · По умолчанию `1`

Порядок отрисовки частиц.

<a id="entry-c6a2bf81a327e9"></a>

### `emitting`

Тип `bool` · Запись `set_emitting` · Чтение `is_emitting` · По умолчанию `true`

Если `true`, частицы испускаются. `emitting` можно использовать для запуска и остановки испускания частиц. Однако, если `one_shot` равно `true`, установка `emitting` в `true` не перезапустит цикл испускания, пока все активные частицы не закончат обработку. Используйте сигнал `finished`, чтобы получать уведомления, как только все активные частицы закончат обработку.
**Примечание:** Для испускателей `one_shot`, из-за того, что частицы вычисляются на GPU, может быть короткий период после получения сигнала `finished`, в течение которого установка этого значения в `true` не перезапустит цикл испускания.
**Совет:** Если вашему испускателю `one_shot` необходимо немедленно возобновить испускание частиц после получения сигнала `finished`, рассмотрите возможность вызова `restart` вместо установки `emitting`.

<a id="entry-2e2de0b51a6cdb"></a>

### `explosiveness`

Тип `float` · Запись `set_explosiveness_ratio` · Чтение `get_explosiveness_ratio` · По умолчанию `0.0`

Насколько быстро выбрасываются частицы в цикле эмиссии. Если больше `0`, то будет разрыв в эмиссии до начала следующего цикла.

<a id="entry-8e538c3f280117"></a>

### `fixed_fps`

Тип `int` · Запись `set_fixed_fps` · Чтение `get_fixed_fps` · По умолчанию `30`

Частота кадров системы частиц зафиксирована на значении. Например, изменение значения на 2 заставит частицы рендериться со скоростью 2 кадра в секунду. Обратите внимание, что это не замедляет симуляцию самой системы частиц.

<a id="entry-d5d286ac7dc927"></a>

### `fract_delta`

Тип `bool` · Запись `set_fractional_delta` · Чтение `get_fractional_delta` · По умолчанию `true`

Если `true`, то выполняется дробный расчет дельты, который обеспечивает более плавный эффект отображения частиц.

<a id="entry-4942b0b3e0a2a5"></a>

### `interp_to_end`

Тип `float` · Запись `set_interp_to_end` · Чтение `get_interp_to_end` · По умолчанию `0.0`

Заставляет все частицы в этом узле интерполироваться к концу своего жизненного цикла.
**Примечание:** Это работает только при использовании с [ParticleProcessMaterial](type-ParticleProcessMaterial.md). Это необходимо вручную реализовать для шейдеров пользовательских процессов.

<a id="entry-fbbfb163555001"></a>

### `interpolate`

Тип `bool` · Запись `set_interpolate` · Чтение `get_interpolate` · По умолчанию `true`

Включает интерполяцию частиц, которая делает движение частиц более плавным, когда их `fixed_fps` ниже частоты обновления экрана.

<a id="entry-78322d4643e8bc"></a>

### `lifetime`

Тип `float` · Запись `set_lifetime` · Чтение `get_lifetime` · По умолчанию `1.0`

Количество времени, в течение которого каждая частица будет существовать (в секундах). Эффективная скорость эмиссии равна `(amount * amount_ratio) / lifetime` частиц в секунду.

<a id="entry-dd532f570863b8"></a>

### `local_coords`

Тип `bool` · Запись `set_use_local_coordinates` · Чтение `get_use_local_coordinates` · По умолчанию `false`

Если `true`, частицы используют координатное пространство родительского узла (известное как локальные координаты). Это заставит частицы двигаться и вращаться вдоль узла [GPUParticles2D](type-GPUParticles2D.md) (и его родителей) при его перемещении или повороте. Если `false`, частицы используют глобальные координаты; они не будут двигаться или вращаться вдоль узла [GPUParticles2D](type-GPUParticles2D.md) (и его родителей) при его перемещении или повороте.

<a id="entry-8ebfd2c6c5c7db"></a>

### `one_shot`

Тип `bool` · Запись `set_one_shot` · Чтение `get_one_shot` · По умолчанию `false`

Если `true`, происходит только один цикл эмиссии. Если установить `true` во время цикла, эмиссия прекратится в конце цикла.

<a id="entry-f2789effac83f3"></a>

### `preprocess`

Тип `float` · Запись `set_pre_process_time` · Чтение `get_pre_process_time` · По умолчанию `0.0`

Система частиц запускается так, как будто она уже работала столько секунд.
**Примечание:** Это может быть очень затратно, если установлено большое число, так как это требует запуска шейдера частиц количество раз, равное `fixed_fps` (или 30, если `fixed_fps` равен 0) для каждой секунды. В крайних случаях это может даже привести к сбою графического процессора из-за объема работы, выполненной за один кадр.

<a id="entry-f399fe2d8c762b"></a>

### `process_material`

Тип `Material` · Запись `set_process_material` · Чтение `get_process_material`

[Material](type-Material.md) для обработки частиц. Может быть [ParticleProcessMaterial](type-ParticleProcessMaterial.md) или [ShaderMaterial](type-ShaderMaterial.md).

<a id="entry-4e082702e22027"></a>

### `randomness`

Тип `float` · Запись `set_randomness_ratio` · Чтение `get_randomness_ratio` · По умолчанию `0.0`

Коэффициент случайности времени жизни излучения.

<a id="entry-94945ebf4bc802"></a>

### `seed`

Тип `int` · Запись `set_seed` · Чтение `get_seed` · По умолчанию `0`

Устанавливает случайное семя, используемое системой частиц. Действует только если `use_fixed_seed` равен `true`.

<a id="entry-bd1cdcec1afb3f"></a>

### `speed_scale`

Тип `float` · Запись `set_speed_scale` · Чтение `get_speed_scale` · По умолчанию `1.0`

Коэффициент масштабирования скорости работы системы частиц. Значение `0` может использоваться для остановки частиц.

<a id="entry-d1f19efa91d8f6"></a>

### `sub_emitter`

Тип `NodePath` · Запись `set_sub_emitter` · Чтение `get_sub_emitter` · По умолчанию `NodePath("")`

Путь к другому узлу [GPUParticles2D](type-GPUParticles2D.md), который будет использоваться как субэмиттер (см. `ParticleProcessMaterial.sub_emitter_mode`). Субэмиттеры можно использовать для достижения таких эффектов, как фейерверк, искры при столкновении, пузыри, лопающиеся в каплях воды, и многое другое.
**Примечание:** Когда задан `sub_emitter`, целевой узел [GPUParticles2D](type-GPUParticles2D.md) больше не будет испускать частицы самостоятельно.

<a id="entry-88695f6d58f6ea"></a>

### `texture`

Тип `Texture2D` · Запись `set_texture` · Чтение `get_texture`

Текстура частиц. Если `null`, частицы будут квадратами размером 1×1 пиксель.
**Примечание:** Чтобы использовать текстуру флипбука/атласа спрайтов, назначьте новый [CanvasItemMaterial](type-CanvasItemMaterial.md) свойству `CanvasItem.material` [GPUParticles2D](type-GPUParticles2D.md), затем включите `CanvasItemMaterial.particles_animation` и установите `CanvasItemMaterial.particles_anim_h_frames`, `CanvasItemMaterial.particles_anim_v_frames` и `CanvasItemMaterial.particles_anim_loop` для соответствия текстуре флипбука/атласа спрайтов.

<a id="entry-917a02a449da80"></a>

### `trail_enabled`

Тип `bool` · Запись `set_trail_enabled` · Чтение `is_trail_enabled` · По умолчанию `false`

Если `true`, включает следы частиц с использованием системы скиннинга сетки.
**Примечание:** В отличие от [GPUParticles3D](type-GPUParticles3D.md), количество секций и подразделений следа задается свойствами `trail_sections` и `trail_section_subdivisions`.

<a id="entry-0acc55876bf887"></a>

### `trail_lifetime`

Тип `float` · Запись `set_trail_lifetime` · Чтение `get_trail_lifetime` · По умолчанию `0.3`

Количество времени, которое должен представлять след частицы (в секундах). Действует только если `trail_enabled` равен `true`.

<a id="entry-53e84cbefbdd18"></a>

### `trail_section_subdivisions`

Тип `int` · Запись `set_trail_section_subdivisions` · Чтение `get_trail_section_subdivisions` · По умолчанию `4`

Количество подразделений, используемых для рендеринга следа частиц. Более высокие значения могут привести к более плавным кривым следа за счет производительности из-за повышенной сложности сетки. См. также `trail_sections`. Действует только если `trail_enabled` имеет значение `true`.

<a id="entry-67ca3666b08e1f"></a>

### `trail_sections`

Тип `int` · Запись `set_trail_sections` · Чтение `get_trail_sections` · По умолчанию `8`

Количество секций, используемых для рендеринга следа частиц. Более высокие значения могут привести к более плавным кривым следа за счет производительности из-за повышенной сложности сетки. См. также `trail_section_subdivisions`. Действует только если `trail_enabled` имеет значение `true`.

<a id="entry-b4b8a1c13905d4"></a>

### `use_fixed_seed`

Тип `bool` · Запись `set_use_fixed_seed` · Чтение `get_use_fixed_seed` · По умолчанию `false`

Если `true`, частицы будут использовать одно и то же семя для каждой симуляции, используя семя, определенное в `seed`. Это полезно в ситуациях, когда визуальный результат должен быть согласованным между повторами, например, при использовании режима Movie Maker.

<a id="entry-6b1cccf71ac1c4"></a>

### `visibility_rect`

Тип `Rect2` · Запись `set_visibility_rect` · Чтение `get_visibility_rect` · По умолчанию `Rect2(-100, -100, 200, 200)`

[Rect2](type-Rect2.md), который определяет область узла, которая должна быть видна на экране, чтобы система частиц была активной.
Увеличьте прямоугольник, если частицы внезапно появляются/исчезают, когда узел входит/выходит из экрана. [Rect2](type-Rect2.md) можно увеличить с помощью кода или с помощью инструмента редактора **Particles → Generate Visibility Rect**.

## Сигналы

<a id="entry-a96f4e23d371dd"></a>

### `finished()`

Вызывается, когда все активные частицы завершили обработку. Чтобы немедленно перезапустить цикл испускания, вызовите `restart`.
Этот сигнал никогда не вызывается, когда `one_shot` отключен, так как частицы будут испускаться и обрабатываться непрерывно.
**Примечание:** Для эмиттеров `one_shot`, поскольку частицы вычисляются на GPU, может быть короткий период после получения сигнала, в течение которого установка `emitting` на `true` не перезапустит цикл испускания. Эта задержка устраняется путем вызова `restart`.

## Константы и перечисления

<a id="entry-6faafe1cfe1aa7"></a>

### `DRAW_ORDER_INDEX`

Значение `0` · Перечисление `DrawOrder`

Частицы рисуются в порядке испускания.

<a id="entry-b3886a3780c77a"></a>

### `DRAW_ORDER_LIFETIME`

Значение `1` · Перечисление `DrawOrder`

Частицы рисуются в порядке оставшегося времени жизни. Другими словами, частица с наибольшим временем жизни рисуется спереди.

<a id="entry-65df0401b2b69c"></a>

### `DRAW_ORDER_REVERSE_LIFETIME`

Значение `2` · Перечисление `DrawOrder`

Частицы рисуются в обратном порядке оставшегося времени жизни. Другими словами, частица с наименьшим временем жизни рисуется спереди.

<a id="entry-ff1c9a17a3c975"></a>

### `EMIT_FLAG_POSITION`

Значение `1` · Перечисление `EmitFlags`

Частица стартует в указанной позиции.

<a id="entry-c333a6bb8a2ba8"></a>

### `EMIT_FLAG_ROTATION_SCALE`

Значение `2` · Перечисление `EmitFlags`

Частица начинается с указанного поворота и масштаба.

<a id="entry-c0970d12033af8"></a>

### `EMIT_FLAG_VELOCITY`

Значение `4` · Перечисление `EmitFlags`

Частица стартует с заданным вектором скорости, который определяет направление и скорость излучения.

<a id="entry-08bc867cc87631"></a>

### `EMIT_FLAG_COLOR`

Значение `8` · Перечисление `EmitFlags`

Частица начинается с указанного цвета.

<a id="entry-21d17473c3c550"></a>

### `EMIT_FLAG_CUSTOM`

Значение `16` · Перечисление `EmitFlags`

Частица начинается с указанных данных `CUSTOM`.

## Дополнительные методы в дампе Windows

<a id="entry-24e321066e6eff"></a>

### `set_emitting(emitting: bool) → void`

[gpu_particles_2d.cpp, строка 46](../source/scene/c8138b8c4ec9da.html#f0)

Записывает значение свойства `emitting`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-3deeb580ccdc6b"></a>

### `set_amount(amount: int) → void`

[gpu_particles_2d.cpp, строка 76](../source/scene/c8138b8c4ec9da.html#f1)

Записывает значение свойства `amount`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-9cc6ed176e1b3c"></a>

### `set_lifetime(secs: float) → void`

[gpu_particles_2d.cpp, строка 82](../source/scene/c8138b8c4ec9da.html#f2)

Записывает значение свойства `lifetime`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-ed424b66364b86"></a>

### `set_one_shot(secs: bool) → void`

[gpu_particles_2d.cpp, строка 88](../source/scene/c8138b8c4ec9da.html#f3)

Записывает значение свойства `one_shot`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-b3508b406b6361"></a>

### `set_pre_process_time(secs: float) → void`

[gpu_particles_2d.cpp, строка 104](../source/scene/c8138b8c4ec9da.html#f4)

Записывает значение свойства `preprocess`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-47c969862ef1d7"></a>

### `set_explosiveness_ratio(ratio: float) → void`

[gpu_particles_2d.cpp, строка 109](../source/scene/c8138b8c4ec9da.html#f5)

Записывает значение свойства `explosiveness`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-fc72e98293f36d"></a>

### `set_randomness_ratio(ratio: float) → void`

[gpu_particles_2d.cpp, строка 114](../source/scene/c8138b8c4ec9da.html#f6)

Записывает значение свойства `randomness`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-8e3ecd0955803c"></a>

### `set_visibility_rect(visibility_rect: Rect2) → void`

[gpu_particles_2d.cpp, строка 119](../source/scene/c8138b8c4ec9da.html#f7)

Записывает значение свойства `visibility_rect`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-8cf280adcc732d"></a>

### `set_use_local_coordinates(enable: bool) → void`

[gpu_particles_2d.cpp, строка 132](../source/scene/c8138b8c4ec9da.html#f8)

Записывает значение свойства `local_coords`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-27301cf5e65be5"></a>

### `set_fixed_fps(fps: int) → void`

[gpu_particles_2d.cpp, строка 322](../source/scene/c8138b8c4ec9da.html#f38)

Записывает значение свойства `fixed_fps`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-132e64b1f8411e"></a>

### `set_fractional_delta(enable: bool) → void`

[gpu_particles_2d.cpp, строка 331](../source/scene/c8138b8c4ec9da.html#f40)

Записывает значение свойства `fract_delta`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-e470d4db38f631"></a>

### `set_interpolate(enable: bool) → void`

[gpu_particles_2d.cpp, строка 340](../source/scene/c8138b8c4ec9da.html#f42)

Записывает значение свойства `interpolate`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-83c38beafda4f3"></a>

### `set_process_material(material: Material) → void`

[gpu_particles_2d.cpp, строка 151](../source/scene/c8138b8c4ec9da.html#f10)

Записывает значение свойства `process_material`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-abc00b26cef40e"></a>

### `set_speed_scale(scale: float) → void`

[gpu_particles_2d.cpp, строка 257](../source/scene/c8138b8c4ec9da.html#f22)

Записывает значение свойства `speed_scale`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-795dd7a3e33b35"></a>

### `set_collision_base_size(size: float) → void`

[gpu_particles_2d.cpp, строка 248](../source/scene/c8138b8c4ec9da.html#f20)

Записывает значение свойства `collision_base_size`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-63c10e303eac69"></a>

### `set_interp_to_end(interp: float) → void`

[gpu_particles_2d.cpp, строка 215](../source/scene/c8138b8c4ec9da.html#f15)

Записывает значение свойства `interp_to_end`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-c24ba5b9b53576"></a>

### `is_emitting() → bool`

[gpu_particles_2d.cpp, строка 262](../source/scene/c8138b8c4ec9da.html#f23)

Возвращает значение свойства `emitting`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-8144e282092fce"></a>

### `get_amount() → int`

[gpu_particles_2d.cpp, строка 266](../source/scene/c8138b8c4ec9da.html#f24)

Возвращает значение свойства `amount`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-b57e37d1013303"></a>

### `get_lifetime() → float`

[gpu_particles_2d.cpp, строка 270](../source/scene/c8138b8c4ec9da.html#f25)

Возвращает значение свойства `lifetime`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-94323b37171e7b"></a>

### `get_one_shot() → bool`

[gpu_particles_2d.cpp, строка 281](../source/scene/c8138b8c4ec9da.html#f28)

Возвращает значение свойства `one_shot`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-89464699aebd98"></a>

### `get_pre_process_time() → float`

[gpu_particles_2d.cpp, строка 285](../source/scene/c8138b8c4ec9da.html#f29)

Возвращает значение свойства `preprocess`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-b9dfc84af6f3ec"></a>

### `get_explosiveness_ratio() → float`

[gpu_particles_2d.cpp, строка 289](../source/scene/c8138b8c4ec9da.html#f30)

Возвращает значение свойства `explosiveness`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-7732bddcd0e21a"></a>

### `get_randomness_ratio() → float`

[gpu_particles_2d.cpp, строка 293](../source/scene/c8138b8c4ec9da.html#f31)

Возвращает значение свойства `randomness`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-e92da00c6acb54"></a>

### `get_visibility_rect() → Rect2`

[gpu_particles_2d.cpp, строка 297](../source/scene/c8138b8c4ec9da.html#f32)

Возвращает значение свойства `visibility_rect`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-904254e0bcf8f8"></a>

### `get_use_local_coordinates() → bool`

[gpu_particles_2d.cpp, строка 301](../source/scene/c8138b8c4ec9da.html#f33)

Возвращает значение свойства `local_coords`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-80a8bc8745d5ac"></a>

### `get_fixed_fps() → int`

[gpu_particles_2d.cpp, строка 327](../source/scene/c8138b8c4ec9da.html#f39)

Возвращает значение свойства `fixed_fps`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-24e121372fad76"></a>

### `get_fractional_delta() → bool`

[gpu_particles_2d.cpp, строка 336](../source/scene/c8138b8c4ec9da.html#f41)

Возвращает значение свойства `fract_delta`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-120a022f8cee56"></a>

### `get_interpolate() → bool`

[gpu_particles_2d.cpp, строка 345](../source/scene/c8138b8c4ec9da.html#f43)

Возвращает значение свойства `interpolate`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-50806aadb8255c"></a>

### `get_process_material() → Material`

[gpu_particles_2d.cpp, строка 305](../source/scene/c8138b8c4ec9da.html#f34)

Возвращает значение свойства `process_material`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-85cecab657a7ef"></a>

### `get_speed_scale() → float`

[gpu_particles_2d.cpp, строка 309](../source/scene/c8138b8c4ec9da.html#f35)

Возвращает значение свойства `speed_scale`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-1df4d86804d2ef"></a>

### `get_collision_base_size() → float`

[gpu_particles_2d.cpp, строка 253](../source/scene/c8138b8c4ec9da.html#f21)

Возвращает значение свойства `collision_base_size`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-4892fd59560096"></a>

### `get_interp_to_end() → float`

[gpu_particles_2d.cpp, строка 349](../source/scene/c8138b8c4ec9da.html#f44)

Возвращает значение свойства `interp_to_end`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-ec9079613cdba4"></a>

### `set_draw_order(order: enum::GPUParticles2D.DrawOrder) → void`

[gpu_particles_2d.cpp, строка 313](../source/scene/c8138b8c4ec9da.html#f36)

Записывает значение свойства `draw_order`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-360a81586b4762"></a>

### `get_draw_order() → enum::GPUParticles2D.DrawOrder`

[gpu_particles_2d.cpp, строка 318](../source/scene/c8138b8c4ec9da.html#f37)

Возвращает значение свойства `draw_order`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-da435adb1bf42e"></a>

### `set_texture(texture: Texture2D) → void`

[gpu_particles_2d.cpp, строка 424](../source/scene/c8138b8c4ec9da.html#f52)

Записывает значение свойства `texture`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-cd8d485624faab"></a>

### `get_texture() → Texture2D`

[gpu_particles_2d.cpp, строка 438](../source/scene/c8138b8c4ec9da.html#f53)

Возвращает значение свойства `texture`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-9894d42a928353"></a>

### `set_sub_emitter(path: NodePath) → void`

[gpu_particles_2d.cpp, строка 480](../source/scene/c8138b8c4ec9da.html#f58)

Записывает значение свойства `sub_emitter`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-59aae3ff30fb00"></a>

### `get_sub_emitter() → NodePath`

[gpu_particles_2d.cpp, строка 493](../source/scene/c8138b8c4ec9da.html#f59)

Возвращает значение свойства `sub_emitter`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-98ac9c83ee52c3"></a>

### `set_trail_enabled(enabled: bool) → void`

[gpu_particles_2d.cpp, строка 183](../source/scene/c8138b8c4ec9da.html#f11)

Записывает значение свойства `trail_enabled`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-693f929a13aeb9"></a>

### `set_trail_lifetime(secs: float) → void`

[gpu_particles_2d.cpp, строка 192](../source/scene/c8138b8c4ec9da.html#f12)

Записывает значение свойства `trail_lifetime`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-5ac71dc70b8a00"></a>

### `is_trail_enabled() → bool`

[gpu_particles_2d.cpp, строка 230](../source/scene/c8138b8c4ec9da.html#f17)

Возвращает значение свойства `trail_enabled`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-a64933d0de889e"></a>

### `get_trail_lifetime() → float`

[gpu_particles_2d.cpp, строка 234](../source/scene/c8138b8c4ec9da.html#f18)

Возвращает значение свойства `trail_lifetime`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-155d221dbe7645"></a>

### `set_trail_sections(sections: int) → void`

[gpu_particles_2d.cpp, строка 199](../source/scene/c8138b8c4ec9da.html#f13)

Записывает значение свойства `trail_sections`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-5a342fd995c361"></a>

### `get_trail_sections() → int`

[gpu_particles_2d.cpp, строка 274](../source/scene/c8138b8c4ec9da.html#f26)

Возвращает значение свойства `trail_sections`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-94729c81a484e7"></a>

### `set_trail_section_subdivisions(subdivisions: int) → void`

[gpu_particles_2d.cpp, строка 207](../source/scene/c8138b8c4ec9da.html#f14)

Записывает значение свойства `trail_section_subdivisions`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-3eb408d17a7b3c"></a>

### `get_trail_section_subdivisions() → int`

[gpu_particles_2d.cpp, строка 277](../source/scene/c8138b8c4ec9da.html#f27)

Возвращает значение свойства `trail_section_subdivisions`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-e4f07cd263c5b4"></a>

### `set_amount_ratio(ratio: float) → void`

[gpu_particles_2d.cpp, строка 497](../source/scene/c8138b8c4ec9da.html#f60)

Записывает значение свойства `amount_ratio`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-584efd2dc89a34"></a>

### `get_amount_ratio() → float`

[gpu_particles_2d.cpp, строка 502](../source/scene/c8138b8c4ec9da.html#f61)

Возвращает значение свойства `amount_ratio`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-53dbe34b088536"></a>

### `set_use_fixed_seed(use_fixed_seed: bool) → void`

[gpu_particles_2d.cpp, строка 353](../source/scene/c8138b8c4ec9da.html#f45)

Записывает значение свойства `use_fixed_seed`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-faaacbec590146"></a>

### `get_use_fixed_seed() → bool`

[gpu_particles_2d.cpp, строка 361](../source/scene/c8138b8c4ec9da.html#f46)

Возвращает значение свойства `use_fixed_seed`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-efe7e8eddfba90"></a>

### `set_seed(seed: int) → void`

[gpu_particles_2d.cpp, строка 365](../source/scene/c8138b8c4ec9da.html#f47)

Записывает значение свойства `seed`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-32aff93e1394d8"></a>

### `get_seed() → int`

[gpu_particles_2d.cpp, строка 370](../source/scene/c8138b8c4ec9da.html#f48)

Возвращает значение свойства `seed`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/2d/gpu_particles_2d.compat.inc](../source/scene/cbc7da93a7b4ae.html)
- [scene/2d/gpu_particles_2d.cpp](../source/scene/c8138b8c4ec9da.html)
