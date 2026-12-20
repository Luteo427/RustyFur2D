# GPUParticles3D

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [GeometryInstance3D](type-GeometryInstance3D.md) → [VisualInstance3D](type-VisualInstance3D.md) → [Node3D](type-Node3D.md) → [Node](type-Node.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/GPUParticles3D.xml)

3D-излучатель частиц.

Узел 3D-частиц, используемый для создания различных систем частиц и эффектов. [GPUParticles3D](type-GPUParticles3D.md) содержит эмиттер, который генерирует некоторое количество частиц с заданной скоростью.
Используйте `process_material`, чтобы добавить [ParticleProcessMaterial](type-ParticleProcessMaterial.md) для настройки внешнего вида и поведения частиц. В качестве альтернативы вы можете добавить [ShaderMaterial](type-ShaderMaterial.md), который будет применен ко всем частицам.

core · Создание экземпляра через ClassDB доступно

## Руководства

- [Particle systems (3D)](../manual/tutorials/3d/particles/index.html)
- [Controlling thousands of fish with Particles](../manual/tutorials/performance/vertex_animation/controlling_thousands_of_fish.html)
- [Third Person Shooter (TPS) Demo](https://godotengine.org/asset-library/asset/2710)

## Методы

<a id="entry-79ff0ff4f699ef"></a>

### `capture_aabb() → AABB`

[gpu_particles_3d.cpp, строка 458](../source/scene/51650a59e8518a.html#f49)

Модификаторы `const`

Возвращает выровненный по осям ограничивающий прямоугольник, содержащий все частицы, активные в текущем кадре.

<a id="entry-f431b31387dfa8"></a>

### `convert_from_particles(particles: Node) → void`

[gpu_particles_3d.cpp, строка 683](../source/scene/51650a59e8518a.html#f66)

Устанавливает свойства этого узла в соответствии с заданным узлом [CPUParticles3D](type-CPUParticles3D.md).

<a id="entry-1b3908acd8946c"></a>

### `emit_particle(xform: Transform3D, velocity: Vector3, color: Color, custom: Color, flags: int) → void`

[gpu_particles_3d.cpp, строка 501](../source/scene/51650a59e8518a.html#f52)

Выпускает одну частицу. Применяются ли `xform`, `velocity`, `color` и `custom`, зависит от значения `flags`. См. `EmitFlags`.
ParticleProcessMaterial по умолчанию перезапишет `color` и будет использовать содержимое `custom` как `(rotation, age, animation, life)`.
**Примечание:** `emit_particle` поддерживается только в методах рендеринга Forward+ и Mobile, но не Compatibility.

<a id="entry-6d97057db7c1d7"></a>

### `get_draw_pass_mesh(pass: int) → Mesh`

[gpu_particles_3d.cpp, строка 308](../source/scene/51650a59e8518a.html#f40)

Модификаторы `const`

Возвращает [Mesh](type-Mesh.md), который нарисован по индексу `pass`.

<a id="entry-711890e9cdde46"></a>

### `request_particles_process(process_time: float, process_time_residual: float = 0.0) → void`

[gpu_particles_3d.cpp, строка 485](../source/scene/51650a59e8518a.html#f51)

Запрашивает у частиц дополнительное время обработки в течение одного кадра.
`process_time` определяет время обработки частиц при включенном излучении. `process_time_residual` определяет время обработки частиц при выключенном излучении для моделирования. В сочетании с `speed_scale`, установленным на `0.0`, это полезно для возможности поиска временной шкалы системы частиц.

<a id="entry-a16f2252db841a"></a>

### `restart(keep_seed: bool = false) → void`

[gpu_particles_3d.cpp, строка 442](../source/scene/51650a59e8518a.html#f48)

Перезапускает цикл испускания частиц, очищая существующие частицы. Чтобы избежать исчезновения частиц из области просмотра, дождитесь сигнала `finished` перед вызовом.
**Примечание:** Сигнал `finished` испускается только эмиттерами `one_shot`.
Если `keep_seed` равен `true`, текущее случайное начальное число будет сохранено. Полезно для поиска и воспроизведения.

<a id="entry-cacaa9cf83b051"></a>

### `set_draw_pass_mesh(pass: int, mesh: Mesh) → void`

[gpu_particles_3d.cpp, строка 284](../source/scene/51650a59e8518a.html#f39)

Устанавливает [Mesh](type-Mesh.md), который рисуется по индексу `pass`.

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

Тип `float` · Запись `set_collision_base_size` · Чтение `get_collision_base_size` · По умолчанию `0.01`

Диаметр основания для столкновения частиц в метрах. Если частицы кажутся тонущими в земле при столкновении, увеличьте это значение. Если частицы кажутся плавающими при столкновении, уменьшите это значение. Действует только если `ParticleProcessMaterial.collision_mode` равен `ParticleProcessMaterial.COLLISION_RIGID` или `ParticleProcessMaterial.COLLISION_HIDE_ON_CONTACT`.
**Примечание:** Частицы всегда имеют сферическую форму столкновения.

<a id="entry-8c9bd0680afcc1"></a>

### `draw_order`

Тип `int` · Запись `set_draw_order` · Чтение `get_draw_order` · Перечисление `GPUParticles3D.DrawOrder` · По умолчанию `0`

Порядок отрисовки частиц.
**Примечание:** `DRAW_ORDER_INDEX` — единственный параметр, поддерживающий векторы движения для эффектов типа TAA. Рекомендуется использовать этот порядок отрисовки, если частицы непрозрачны, чтобы исправить артефакты двоения.

<a id="entry-ab0bb580aa1d29"></a>

### `draw_pass_1`

Тип `Mesh` · Запись `set_draw_pass_mesh` · Чтение `get_draw_pass_mesh`

[Mesh](type-Mesh.md), который рисуется для первого прохода рисования.

<a id="entry-e030b0a9814960"></a>

### `draw_pass_2`

Тип `Mesh` · Запись `set_draw_pass_mesh` · Чтение `get_draw_pass_mesh`

[Mesh](type-Mesh.md), который рисуется для второго прохода рисования.

<a id="entry-b0349767fe6575"></a>

### `draw_pass_3`

Тип `Mesh` · Запись `set_draw_pass_mesh` · Чтение `get_draw_pass_mesh`

[Mesh](type-Mesh.md), который рисуется для третьего прохода рисования.

<a id="entry-8223eb08b0399f"></a>

### `draw_pass_4`

Тип `Mesh` · Запись `set_draw_pass_mesh` · Чтение `get_draw_pass_mesh`

[Mesh](type-Mesh.md), который рисуется для четвертого прохода рисования.

<a id="entry-7d8dd371aaa194"></a>

### `draw_passes`

Тип `int` · Запись `set_draw_passes` · Чтение `get_draw_passes` · По умолчанию `1`

Количество проходов отрисовки при рендеринге частиц.

<a id="entry-e10842358d8ced"></a>

### `draw_skin`

Тип `Skin` · Запись `set_skin` · Чтение `get_skin`

Ресурс Skin для привязок скелетной геометрии, используемой при рисовании частиц.

<a id="entry-c6a2bf81a327e9"></a>

### `emitting`

Тип `bool` · Запись `set_emitting` · Чтение `is_emitting` · По умолчанию `true`

Если `true`, частицы испускаются. `emitting` можно использовать для запуска и остановки испускания частиц. Однако, если `one_shot` равно `true`, установка `emitting` в `true` не перезапустит цикл испускания, пока все активные частицы не закончат обработку. Используйте сигнал `finished`, чтобы получать уведомления, как только все активные частицы закончат обработку.
**Примечание:** Для испускателей `one_shot`, из-за того, что частицы вычисляются на GPU, может быть короткий период после получения сигнала `finished`, в течение которого установка этого значения в `true` не перезапустит цикл испускания.
**Совет:** Если вашему испускателю `one_shot` необходимо немедленно возобновить испускание частиц после получения сигнала `finished`, рассмотрите возможность вызова `restart` вместо установки `emitting`.

<a id="entry-2e2de0b51a6cdb"></a>

### `explosiveness`

Тип `float` · Запись `set_explosiveness_ratio` · Чтение `get_explosiveness_ratio` · По умолчанию `0.0`

Соотношение времени между каждым выбросом. Если `0`, частицы выбрасываются непрерывно. Если `1`, все частицы выбрасываются одновременно.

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

Если `true`, частицы используют координатное пространство родительского узла (известное как локальные координаты). Это заставит частицы двигаться и вращаться вдоль узла [GPUParticles3D](type-GPUParticles3D.md) (и его родителей) при его перемещении или повороте. Если `false`, частицы используют глобальные координаты; они не будут двигаться или вращаться вдоль узла [GPUParticles3D](type-GPUParticles3D.md) (и его родителей) при его перемещении или повороте.

<a id="entry-8ebfd2c6c5c7db"></a>

### `one_shot`

Тип `bool` · Запись `set_one_shot` · Чтение `get_one_shot` · По умолчанию `false`

Если `true`, будет испущено количество частиц, равное `amount`.

<a id="entry-f2789effac83f3"></a>

### `preprocess`

Тип `float` · Запись `set_pre_process_time` · Чтение `get_pre_process_time` · По умолчанию `0.0`

Количество времени для предварительной обработки частиц перед началом анимации. Позволяет запустить анимацию через некоторое время после того, как частицы начали испускаться.
**Примечание:** Это может быть очень затратно, если установлено большое число, так как это требует запуска шейдера частиц количество раз, равное `fixed_fps` (или 30, если `fixed_fps` равен 0) для каждой секунды. В крайних случаях это может даже привести к сбою графического процессора из-за объема работы, проделанной за один кадр.

<a id="entry-f399fe2d8c762b"></a>

### `process_material`

Тип `Material` · Запись `set_process_material` · Чтение `get_process_material`

[Material](type-Material.md) для обработки частиц. Может быть [ParticleProcessMaterial](type-ParticleProcessMaterial.md) или [ShaderMaterial](type-ShaderMaterial.md).

<a id="entry-4e082702e22027"></a>

### `randomness`

Тип `float` · Запись `set_randomness_ratio` · Чтение `get_randomness_ratio` · По умолчанию `0.0`

Коэффициент случайности излучения.

<a id="entry-94945ebf4bc802"></a>

### `seed`

Тип `int` · Запись `set_seed` · Чтение `get_seed` · По умолчанию `0`

Устанавливает случайное семя, используемое системой частиц. Действует только если `use_fixed_seed` равен `true`.

<a id="entry-bd1cdcec1afb3f"></a>

### `speed_scale`

Тип `float` · Запись `set_speed_scale` · Чтение `get_speed_scale` · По умолчанию `1.0`

Коэффициент масштабирования скорости. Значение `0` может использоваться для остановки частиц.

<a id="entry-d1f19efa91d8f6"></a>

### `sub_emitter`

Тип `NodePath` · Запись `set_sub_emitter` · Чтение `get_sub_emitter` · По умолчанию `NodePath("")`

Путь к другому узлу [GPUParticles3D](type-GPUParticles3D.md), который будет использоваться как субэмиттер (см. `ParticleProcessMaterial.sub_emitter_mode`). Субэмиттеры можно использовать для достижения таких эффектов, как фейерверк, искры при столкновении, пузыри, лопающиеся в каплях воды, и многое другое.
**Примечание:** Когда задан `sub_emitter`, целевой узел [GPUParticles3D](type-GPUParticles3D.md) больше не будет испускать частицы самостоятельно.

<a id="entry-917a02a449da80"></a>

### `trail_enabled`

Тип `bool` · Запись `set_trail_enabled` · Чтение `is_trail_enabled` · По умолчанию `false`

Если `true`, включает следы частиц с использованием системы скиннинга сетки. Разработано для работы с [RibbonTrailMesh](type-RibbonTrailMesh.md) и [TubeTrailMesh](type-TubeTrailMesh.md).
**Примечание:** `BaseMaterial3D.use_particle_trails` также должно быть включено в материале сетки частиц. В противном случае установка `trail_enabled` на `true` не даст никакого эффекта.
**Примечание:** В отличие от [GPUParticles2D](type-GPUParticles2D.md), количество секций и подразделений следа задается в свойствах [RibbonTrailMesh](type-RibbonTrailMesh.md) или [TubeTrailMesh](type-TubeTrailMesh.md).

<a id="entry-0acc55876bf887"></a>

### `trail_lifetime`

Тип `float` · Запись `set_trail_lifetime` · Чтение `get_trail_lifetime` · По умолчанию `0.3`

Количество времени, которое должен представлять след частицы (в секундах). Действует только если `trail_enabled` равен `true`.

<a id="entry-342d6e83d82f97"></a>

### `transform_align`

Тип `int` · Запись `set_transform_align` · Чтение `get_transform_align` · Перечисление `GPUParticles3D.TransformAlign` · По умолчанию `0`

Выравнивание частиц. Используйте это для создания рекламных щитов и выравнивания по скорости.

<a id="entry-e865c9a00c6339"></a>

### `transform_align_axis`

Тип `int` · Запись `set_transform_align_axis` · Чтение `get_transform_align_axis` · Перечисление `RenderingServer.ParticlesTransformAlignAxis`

При использовании функции transform align local billboard указывается, какую ось использовать для билбординга. Поддерживаются только оси X или Y.

<a id="entry-901dcb4766d2ab"></a>

### `transform_align_channel_filter`

Тип `int` · Запись `set_transform_align_channel_filter` · Чтение `get_transform_align_channel_filter` · Перечисление `RenderingServer.ParticlesTransformAlignCustomSrc`

В случае с частицами, отображаемыми на билборде, используется специальный канал для считывания данных с целью вычисления их угла.

<a id="entry-b4b8a1c13905d4"></a>

### `use_fixed_seed`

Тип `bool` · Запись `set_use_fixed_seed` · Чтение `get_use_fixed_seed` · По умолчанию `false`

Если `true`, частицы будут использовать одно и то же семя для каждой симуляции, используя семя, определенное в `seed`. Это полезно в ситуациях, когда визуальный результат должен быть согласованным между повторами, например, при использовании режима Movie Maker.

<a id="entry-737a41250b0fbc"></a>

### `visibility_aabb`

Тип `AABB` · Запись `set_visibility_aabb` · Чтение `get_visibility_aabb` · По умолчанию `AABB(-4, -4, -4, 8, 8, 8)`

[AABB](type-AABB.md), который определяет область узла, которая должна быть видна на экране, чтобы система частиц была активной. `GeometryInstance3D.extra_cull_margin` добавляется на каждую из осей AABB. Столкновения и притяжение частиц будут происходить только в этой области.
Увеличьте поле, если частицы внезапно появляются/исчезают, когда узел входит/выходит из экрана. [AABB](type-AABB.md) можно увеличить с помощью кода или с помощью инструмента редактора **Частицы → Сгенерировать AABB**.
**Примечание:** `visibility_aabb` переопределяется `GeometryInstance3D.custom_aabb`, если это свойство установлено на значение, отличное от значения по умолчанию.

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

<a id="entry-b841c0a2e01b43"></a>

### `DRAW_ORDER_VIEW_DEPTH`

Значение `3` · Перечисление `DrawOrder`

Частицы рисуются в порядке глубины.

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

<a id="entry-b001313e0016f3"></a>

### `MAX_DRAW_PASSES`

Значение `4`

Максимальное поддерживаемое количество проходов рисования.

<a id="entry-07e91eed54f0e1"></a>

### `TRANSFORM_ALIGN_DISABLED`

Значение `0` · Перечисление `TransformAlign`

Не следует выравнивать преобразования частиц относительно камеры или скорости.

<a id="entry-ef6ec850c4bc4d"></a>

### `TRANSFORM_ALIGN_Z_BILLBOARD`

Значение `1` · Перечисление `TransformAlign`

Расположите ось Z каждой частицы так, чтобы она была направлена в сторону камеры.

<a id="entry-0c998e694a0876"></a>

### `TRANSFORM_ALIGN_Y_TO_VELOCITY`

Значение `2` · Перечисление `TransformAlign`

Выровняйте ось Y каждой частицы по вектору скорости.

<a id="entry-b7f3caf1349b1e"></a>

### `TRANSFORM_ALIGN_Z_BILLBOARD_Y_TO_VELOCITY`

Значение `3` · Перечисление `TransformAlign`

Расположите ось Z каждой частицы напротив камеры, а ось Y — относительно вектора скорости.

<a id="entry-e95e95df5d5808"></a>

### `TRANSFORM_ALIGN_LOCAL_BILLBOARD`

Значение `4` · Перечисление `TransformAlign`

Выровняйте ось Z каждой частицы так, чтобы она была направлена в сторону камеры, сохраняя при этом заданную ось (X или Y).

## Дополнительные методы в дампе Windows

<a id="entry-24e321066e6eff"></a>

### `set_emitting(emitting: bool) → void`

[gpu_particles_3d.cpp, строка 49](../source/scene/51650a59e8518a.html#f1)

Записывает значение свойства `emitting`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-3deeb580ccdc6b"></a>

### `set_amount(amount: int) → void`

[gpu_particles_3d.cpp, строка 80](../source/scene/51650a59e8518a.html#f2)

Записывает значение свойства `amount`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-9cc6ed176e1b3c"></a>

### `set_lifetime(secs: float) → void`

[gpu_particles_3d.cpp, строка 86](../source/scene/51650a59e8518a.html#f3)

Записывает значение свойства `lifetime`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-baa16054201a25"></a>

### `set_one_shot(enable: bool) → void`

[gpu_particles_3d.cpp, строка 97](../source/scene/51650a59e8518a.html#f5)

Записывает значение свойства `one_shot`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-b3508b406b6361"></a>

### `set_pre_process_time(secs: float) → void`

[gpu_particles_3d.cpp, строка 129](../source/scene/51650a59e8518a.html#f10)

Записывает значение свойства `preprocess`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-47c969862ef1d7"></a>

### `set_explosiveness_ratio(ratio: float) → void`

[gpu_particles_3d.cpp, строка 134](../source/scene/51650a59e8518a.html#f11)

Записывает значение свойства `explosiveness`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-fc72e98293f36d"></a>

### `set_randomness_ratio(ratio: float) → void`

[gpu_particles_3d.cpp, строка 139](../source/scene/51650a59e8518a.html#f12)

Записывает значение свойства `randomness`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-cdb0c51fcf702b"></a>

### `set_visibility_aabb(aabb: AABB) → void`

[gpu_particles_3d.cpp, строка 144](../source/scene/51650a59e8518a.html#f13)

Записывает значение свойства `visibility_aabb`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-8cf280adcc732d"></a>

### `set_use_local_coordinates(enable: bool) → void`

[gpu_particles_3d.cpp, строка 150](../source/scene/51650a59e8518a.html#f14)

Записывает значение свойства `local_coords`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-27301cf5e65be5"></a>

### `set_fixed_fps(fps: int) → void`

[gpu_particles_3d.cpp, строка 314](../source/scene/51650a59e8518a.html#f41)

Записывает значение свойства `fixed_fps`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-132e64b1f8411e"></a>

### `set_fractional_delta(enable: bool) → void`

[gpu_particles_3d.cpp, строка 323](../source/scene/51650a59e8518a.html#f43)

Записывает значение свойства `fract_delta`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-e470d4db38f631"></a>

### `set_interpolate(enable: bool) → void`

[gpu_particles_3d.cpp, строка 332](../source/scene/51650a59e8518a.html#f45)

Записывает значение свойства `interpolate`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-83c38beafda4f3"></a>

### `set_process_material(material: Material) → void`

[gpu_particles_3d.cpp, строка 155](../source/scene/51650a59e8518a.html#f15)

Записывает значение свойства `process_material`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-abc00b26cef40e"></a>

### `set_speed_scale(scale: float) → void`

[gpu_particles_3d.cpp, строка 179](../source/scene/51650a59e8518a.html#f16)

Записывает значение свойства `speed_scale`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-795dd7a3e33b35"></a>

### `set_collision_base_size(size: float) → void`

[gpu_particles_3d.cpp, строка 184](../source/scene/51650a59e8518a.html#f17)

Записывает значение свойства `collision_base_size`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-63c10e303eac69"></a>

### `set_interp_to_end(interp: float) → void`

[gpu_particles_3d.cpp, строка 92](../source/scene/51650a59e8518a.html#f4)

Записывает значение свойства `interp_to_end`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-c24ba5b9b53576"></a>

### `is_emitting() → bool`

[gpu_particles_3d.cpp, строка 189](../source/scene/51650a59e8518a.html#f18)

Возвращает значение свойства `emitting`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-8144e282092fce"></a>

### `get_amount() → int`

[gpu_particles_3d.cpp, строка 193](../source/scene/51650a59e8518a.html#f19)

Возвращает значение свойства `amount`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-b57e37d1013303"></a>

### `get_lifetime() → float`

[gpu_particles_3d.cpp, строка 197](../source/scene/51650a59e8518a.html#f20)

Возвращает значение свойства `lifetime`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-94323b37171e7b"></a>

### `get_one_shot() → bool`

[gpu_particles_3d.cpp, строка 205](../source/scene/51650a59e8518a.html#f22)

Возвращает значение свойства `one_shot`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-89464699aebd98"></a>

### `get_pre_process_time() → float`

[gpu_particles_3d.cpp, строка 209](../source/scene/51650a59e8518a.html#f23)

Возвращает значение свойства `preprocess`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-b9dfc84af6f3ec"></a>

### `get_explosiveness_ratio() → float`

[gpu_particles_3d.cpp, строка 213](../source/scene/51650a59e8518a.html#f24)

Возвращает значение свойства `explosiveness`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-7732bddcd0e21a"></a>

### `get_randomness_ratio() → float`

[gpu_particles_3d.cpp, строка 217](../source/scene/51650a59e8518a.html#f25)

Возвращает значение свойства `randomness`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-dd40125c795010"></a>

### `get_visibility_aabb() → AABB`

[gpu_particles_3d.cpp, строка 221](../source/scene/51650a59e8518a.html#f26)

Возвращает значение свойства `visibility_aabb`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-904254e0bcf8f8"></a>

### `get_use_local_coordinates() → bool`

[gpu_particles_3d.cpp, строка 225](../source/scene/51650a59e8518a.html#f27)

Возвращает значение свойства `local_coords`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-80a8bc8745d5ac"></a>

### `get_fixed_fps() → int`

[gpu_particles_3d.cpp, строка 319](../source/scene/51650a59e8518a.html#f42)

Возвращает значение свойства `fixed_fps`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-24e121372fad76"></a>

### `get_fractional_delta() → bool`

[gpu_particles_3d.cpp, строка 328](../source/scene/51650a59e8518a.html#f44)

Возвращает значение свойства `fract_delta`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-120a022f8cee56"></a>

### `get_interpolate() → bool`

[gpu_particles_3d.cpp, строка 337](../source/scene/51650a59e8518a.html#f46)

Возвращает значение свойства `interpolate`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-50806aadb8255c"></a>

### `get_process_material() → Material`

[gpu_particles_3d.cpp, строка 229](../source/scene/51650a59e8518a.html#f28)

Возвращает значение свойства `process_material`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-85cecab657a7ef"></a>

### `get_speed_scale() → float`

[gpu_particles_3d.cpp, строка 233](../source/scene/51650a59e8518a.html#f29)

Возвращает значение свойства `speed_scale`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-1df4d86804d2ef"></a>

### `get_collision_base_size() → float`

[gpu_particles_3d.cpp, строка 237](../source/scene/51650a59e8518a.html#f30)

Возвращает значение свойства `collision_base_size`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-4892fd59560096"></a>

### `get_interp_to_end() → float`

[gpu_particles_3d.cpp, строка 201](../source/scene/51650a59e8518a.html#f21)

Возвращает значение свойства `interp_to_end`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-53dbe34b088536"></a>

### `set_use_fixed_seed(use_fixed_seed: bool) → void`

[gpu_particles_3d.cpp, строка 108](../source/scene/51650a59e8518a.html#f6)

Записывает значение свойства `use_fixed_seed`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-faaacbec590146"></a>

### `get_use_fixed_seed() → bool`

[gpu_particles_3d.cpp, строка 116](../source/scene/51650a59e8518a.html#f7)

Возвращает значение свойства `use_fixed_seed`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-efe7e8eddfba90"></a>

### `set_seed(seed: int) → void`

[gpu_particles_3d.cpp, строка 120](../source/scene/51650a59e8518a.html#f8)

Записывает значение свойства `seed`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-32aff93e1394d8"></a>

### `get_seed() → int`

[gpu_particles_3d.cpp, строка 125](../source/scene/51650a59e8518a.html#f9)

Возвращает значение свойства `seed`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-8914f4bb9e8e72"></a>

### `set_draw_order(order: enum::GPUParticles3D.DrawOrder) → void`

[gpu_particles_3d.cpp, строка 241](../source/scene/51650a59e8518a.html#f31)

Записывает значение свойства `draw_order`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-e886974d13b6a3"></a>

### `get_draw_order() → enum::GPUParticles3D.DrawOrder`

[gpu_particles_3d.cpp, строка 266](../source/scene/51650a59e8518a.html#f36)

Возвращает значение свойства `draw_order`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-6f103bb7f9dd76"></a>

### `set_draw_passes(passes: int) → void`

[gpu_particles_3d.cpp, строка 270](../source/scene/51650a59e8518a.html#f37)

Записывает значение свойства `draw_passes`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-40d670de55cab8"></a>

### `get_draw_passes() → int`

[gpu_particles_3d.cpp, строка 280](../source/scene/51650a59e8518a.html#f38)

Возвращает значение свойства `draw_passes`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-c2eb08e8b16736"></a>

### `set_skin(skin: Skin) → void`

[gpu_particles_3d.cpp, строка 643](../source/scene/51650a59e8518a.html#f58)

Записывает значение свойства `draw_skin`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-0be2de238f571b"></a>

### `get_skin() → Skin`

[gpu_particles_3d.cpp, строка 648](../source/scene/51650a59e8518a.html#f59)

Возвращает значение свойства `draw_skin`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-9894d42a928353"></a>

### `set_sub_emitter(path: NodePath) → void`

[gpu_particles_3d.cpp, строка 515](../source/scene/51650a59e8518a.html#f54)

Записывает значение свойства `sub_emitter`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-59aae3ff30fb00"></a>

### `get_sub_emitter() → NodePath`

[gpu_particles_3d.cpp, строка 528](../source/scene/51650a59e8518a.html#f55)

Возвращает значение свойства `sub_emitter`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-98ac9c83ee52c3"></a>

### `set_trail_enabled(enabled: bool) → void`

[gpu_particles_3d.cpp, строка 246](../source/scene/51650a59e8518a.html#f32)

Записывает значение свойства `trail_enabled`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-693f929a13aeb9"></a>

### `set_trail_lifetime(secs: float) → void`

[gpu_particles_3d.cpp, строка 252](../source/scene/51650a59e8518a.html#f33)

Записывает значение свойства `trail_lifetime`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-5ac71dc70b8a00"></a>

### `is_trail_enabled() → bool`

[gpu_particles_3d.cpp, строка 258](../source/scene/51650a59e8518a.html#f34)

Возвращает значение свойства `trail_enabled`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-a64933d0de889e"></a>

### `get_trail_lifetime() → float`

[gpu_particles_3d.cpp, строка 262](../source/scene/51650a59e8518a.html#f35)

Возвращает значение свойства `trail_lifetime`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-7b56565ca36a01"></a>

### `set_transform_align(align: enum::GPUParticles3D.TransformAlign) → void`

[gpu_particles_3d.cpp, строка 652](../source/scene/51650a59e8518a.html#f60)

Записывает значение свойства `transform_align`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-0b95938f6b55ea"></a>

### `get_transform_align() → enum::GPUParticles3D.TransformAlign`

[gpu_particles_3d.cpp, строка 660](../source/scene/51650a59e8518a.html#f61)

Возвращает значение свойства `transform_align`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-89fc7a4fea4f3b"></a>

### `set_transform_align_channel_filter(channel_filter: enum::RenderingServer.ParticlesTransformAlignCustomSrc) → void`

[gpu_particles_3d.cpp, строка 664](../source/scene/51650a59e8518a.html#f62)

Записывает значение свойства `transform_align_channel_filter`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-35b3397018b831"></a>

### `get_transform_align_channel_filter() → enum::RenderingServer.ParticlesTransformAlignCustomSrc`

[gpu_particles_3d.cpp, строка 670](../source/scene/51650a59e8518a.html#f63)

Возвращает значение свойства `transform_align_channel_filter`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-9e7ef5aa373a7d"></a>

### `set_transform_align_axis(align: enum::RenderingServer.ParticlesTransformAlignAxis) → void`

[gpu_particles_3d.cpp, строка 674](../source/scene/51650a59e8518a.html#f64)

Записывает значение свойства `transform_align_axis`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-2a8bc5ba474918"></a>

### `get_transform_align_axis() → enum::RenderingServer.ParticlesTransformAlignAxis`

[gpu_particles_3d.cpp, строка 679](../source/scene/51650a59e8518a.html#f65)

Возвращает значение свойства `transform_align_axis`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-e4f07cd263c5b4"></a>

### `set_amount_ratio(ratio: float) → void`

[gpu_particles_3d.cpp, строка 774](../source/scene/51650a59e8518a.html#f68)

Записывает значение свойства `amount_ratio`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-584efd2dc89a34"></a>

### `get_amount_ratio() → float`

[gpu_particles_3d.cpp, строка 779](../source/scene/51650a59e8518a.html#f69)

Возвращает значение свойства `amount_ratio`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/3d/gpu_particles_3d.compat.inc](../source/scene/e2a7a94e1412f4.html)
- [scene/3d/gpu_particles_3d.cpp](../source/scene/51650a59e8518a.html)
