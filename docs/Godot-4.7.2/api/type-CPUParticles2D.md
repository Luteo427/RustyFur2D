# CPUParticles2D

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Node2D](type-Node2D.md) → [CanvasItem](type-CanvasItem.md) → [Node](type-Node.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/CPUParticles2D.xml)

Двумерный излучатель частиц на базе ЦП (CPU).

Узел 2D-частиц на базе ЦП, используемый для создания различных систем частиц и эффектов.
См. также [GPUParticles2D](type-GPUParticles2D.md), который обеспечивает ту же функциональность с аппаратным ускорением, но может не работать на старых устройствах.

core · Создание экземпляра через ClassDB доступно

## Руководства

- [Particle systems (2D)](../manual/tutorials/2d/particle_systems_2d.html)

## Методы

<a id="entry-f431b31387dfa8"></a>

### `convert_from_particles(particles: Node) → void`

[cpu_particles_2d.cpp, строка 1400](../source/scene/b156f3a92330a8.html#f93)

Устанавливает свойства этого узла для соответствия заданному узлу [GPUParticles2D](type-GPUParticles2D.md) с назначенным [ParticleProcessMaterial](type-ParticleProcessMaterial.md).

<a id="entry-19759984fd93e9"></a>

### `get_param_curve(param: int) → Curve`

[cpu_particles_2d.cpp, строка 445](../source/scene/b156f3a92330a8.html#f44)

Модификаторы `const`

Аргумент `param` · Перечисление `CPUParticles2D.Parameter`

Возвращает [Curve](type-Curve.md) параметра, указанного в `Parameter`.

<a id="entry-6ff25dd0d8b87b"></a>

### `get_param_max(param: int) → float`

[cpu_particles_2d.cpp, строка 383](../source/scene/b156f3a92330a8.html#f41)

Модификаторы `const`

Аргумент `param` · Перечисление `CPUParticles2D.Parameter`

Возвращает максимальный диапазон значений для заданного параметра.

<a id="entry-1052df004cce9a"></a>

### `get_param_min(param: int) → float`

[cpu_particles_2d.cpp, строка 366](../source/scene/b156f3a92330a8.html#f39)

Модификаторы `const`

Аргумент `param` · Перечисление `CPUParticles2D.Parameter`

Возвращает минимальный диапазон значений для заданного параметра.

<a id="entry-3762215e960c7f"></a>

### `get_particle_flag(particle_flag: int) → bool`

[cpu_particles_2d.cpp, строка 480](../source/scene/b156f3a92330a8.html#f52)

Модификаторы `const`

Аргумент `particle_flag` · Перечисление `CPUParticles2D.ParticleFlags`

Возвращает включенное состояние заданного флага частицы.

<a id="entry-711890e9cdde46"></a>

### `request_particles_process(process_time: float, process_time_residual: float = 0.0) → void`

[cpu_particles_2d.cpp, строка 635](../source/scene/b156f3a92330a8.html#f82)

Запрашивает у частиц дополнительное время обработки в течение одного кадра.
`process_time` определяет время обработки частиц при включенном излучении. `process_time_residual` определяет время обработки частиц при выключенном излучении для моделирования. В сочетании с `speed_scale`, установленным на `0.0`, это полезно для возможности поиска временной шкалы системы частиц.

<a id="entry-a16f2252db841a"></a>

### `restart(keep_seed: bool = false) → void`

[cpu_particles_2d.cpp, строка 319](../source/scene/b156f3a92330a8.html#f33)

Перезапускает излучатель частиц.
Если `keep_seed` равен `true`, текущее случайное семя будет сохранено. Полезно для поиска и воспроизведения.

<a id="entry-61731c24bf204b"></a>

### `set_param_curve(param: int, curve: Curve) → void`

[cpu_particles_2d.cpp, строка 398](../source/scene/b156f3a92330a8.html#f43)

Аргумент `param` · Перечисление `CPUParticles2D.Parameter`

Устанавливает [Curve](type-Curve.md) параметра, указанного в `Parameter`. Должен быть единицей [Curve](type-Curve.md).

<a id="entry-e92ef666864051"></a>

### `set_param_max(param: int, value: float) → void`

[cpu_particles_2d.cpp, строка 372](../source/scene/b156f3a92330a8.html#f40)

Аргумент `param` · Перечисление `CPUParticles2D.Parameter`

Устанавливает максимальное значение для данного параметра.

<a id="entry-806ff1919214b5"></a>

### `set_param_min(param: int, value: float) → void`

[cpu_particles_2d.cpp, строка 357](../source/scene/b156f3a92330a8.html#f38)

Аргумент `param` · Перечисление `CPUParticles2D.Parameter`

Устанавливает минимальное значение для данного параметра.

<a id="entry-56df659198236d"></a>

### `set_particle_flag(particle_flag: int, enable: bool) → void`

[cpu_particles_2d.cpp, строка 475](../source/scene/b156f3a92330a8.html#f51)

Аргумент `particle_flag` · Перечисление `CPUParticles2D.ParticleFlags`

Включает или отключает указанный флаг частицы.

## Свойства

<a id="entry-1f819ff4ee4dba"></a>

### `amount`

Тип `int` · Запись `set_amount` · Чтение `get_amount` · По умолчанию `8`

Количество частиц, выбрасываемых за один цикл выброса.

<a id="entry-40bccb512229bc"></a>

### `angle_curve`

Тип `Curve` · Запись `set_param_curve` · Чтение `get_param_curve`

Вращение каждой частицы будет анимировано вдоль этой [Curve](type-Curve.md). Должна быть единица [Curve](type-Curve.md).

<a id="entry-a700cb6ebddb97"></a>

### `angle_max`

Тип `float` · Запись `set_param_max` · Чтение `get_param_max` · По умолчанию `0.0`

Максимальное начальное вращение, применяемое к каждой частице, в градусах.

<a id="entry-36a166af465bd6"></a>

### `angle_min`

Тип `float` · Запись `set_param_min` · Чтение `get_param_min` · По умолчанию `0.0`

Минимальный эквивалент `angle_max`.

<a id="entry-459f721625b2e3"></a>

### `angular_velocity_curve`

Тип `Curve` · Запись `set_param_curve` · Чтение `get_param_curve`

Угловая скорость каждой частицы будет меняться вдоль этой [Кривой]. Должна быть единицей [Кривой].

<a id="entry-86cb8f81175309"></a>

### `angular_velocity_max`

Тип `float` · Запись `set_param_max` · Чтение `get_param_max` · По умолчанию `0.0`

Максимальная начальная угловая скорость (ск. вращения), приложенная к каждой частице в *градусах* в секунду.

<a id="entry-21f992e2190164"></a>

### `angular_velocity_min`

Тип `float` · Запись `set_param_min` · Чтение `get_param_min` · По умолчанию `0.0`

Минимальный эквивалент `angular_velocity_max`.

<a id="entry-366f71984e595d"></a>

### `anim_offset_curve`

Тип `Curve` · Запись `set_param_curve` · Чтение `get_param_curve`

Смещение анимации каждой частицы будет меняться вдоль этой [Curve](type-Curve.md). Должно быть единицей [Curve](type-Curve.md).

<a id="entry-eb48598e36de54"></a>

### `anim_offset_max`

Тип `float` · Запись `set_param_max` · Чтение `get_param_max` · По умолчанию `0.0`

Максимальное смещение анимации, соответствующее индексу кадра в текстуре. `0` — первый кадр, `1` — последний. См. `CanvasItemMaterial.particles_animation`.

<a id="entry-897ec4bfbd4ee1"></a>

### `anim_offset_min`

Тип `float` · Запись `set_param_min` · Чтение `get_param_min` · По умолчанию `0.0`

Минимальный эквивалент `anim_offset_max`.

<a id="entry-cd8343c42a4a95"></a>

### `anim_speed_curve`

Тип `Curve` · Запись `set_param_curve` · Чтение `get_param_curve`

Скорость анимации каждой частицы будет меняться вдоль этой [Кривой]. Должна быть единицей [Кривой].

<a id="entry-8fb61080490432"></a>

### `anim_speed_max`

Тип `float` · Запись `set_param_max` · Чтение `get_param_max` · По умолчанию `0.0`

Максимальная скорость анимации частиц. Скорость анимации `1` означает, что частицы будут делать полный цикл смещения от `0` до `1` в течение жизни, `2` означает `2` циклов и т. д. 
При скорости анимации больше `1` не забудьте включить свойство `CanvasItemMaterial.particles_anim_loop`, если вы хотите, чтобы анимация повторялась.

<a id="entry-c7bf4f96e4b65c"></a>

### `anim_speed_min`

Тип `float` · Запись `set_param_min` · Чтение `get_param_min` · По умолчанию `0.0`

Минимальный эквивалент `anim_speed_max`.

<a id="entry-da950eb218d3eb"></a>

### `color`

Тип `Color` · Запись `set_color` · Чтение `get_color` · По умолчанию `Color(1, 1, 1, 1)` · keywords `colour`

Начальный цвет каждой частицы. Если `texture` определена, она будет умножена на этот цвет.

<a id="entry-ac227eb7ccf544"></a>

### `color_initial_ramp`

Тип `Gradient` · Запись `set_color_initial_ramp` · Чтение `get_color_initial_ramp`

Первоначальный цвет каждой частицы будет меняться в соответствии с этим [Gradient](type-Gradient.md) (умноженным на `colors`).

<a id="entry-0fd212282a394e"></a>

### `color_ramp`

Тип `Gradient` · Запись `set_color_ramp` · Чтение `get_color_ramp`

Цвет каждой частицы будет меняться в соответствии с этим [Gradient](type-Gradient.md) в течение ее жизни (умноженным на `colors`).

<a id="entry-028bb5816c3af4"></a>

### `damping_curve`

Тип `Curve` · Запись `set_param_curve` · Чтение `get_param_curve`

Затухание будет меняться вдоль этой [Curve](type-Curve.md). Должно быть единицей [Curve](type-Curve.md).

<a id="entry-77bc2e2a08f585"></a>

### `damping_max`

Тип `float` · Запись `set_param_max` · Чтение `get_param_max` · По умолчанию `0.0`

Максимальная скорость, с которой частицы теряют скорость. Например, значение `100` означает, что частица перейдет от скорости `100` до `0` за `1` секунду.

<a id="entry-f28ee9b12f5176"></a>

### `damping_min`

Тип `float` · Запись `set_param_min` · Чтение `get_param_min` · По умолчанию `0.0`

Минимальный эквивалент `damping_max`.

<a id="entry-f77d472db447e9"></a>

### `direction`

Тип `Vector2` · Запись `set_direction` · Чтение `get_direction` · По умолчанию `Vector2(1, 0)`

Единичный вектор, задающий направление испускания частиц.

<a id="entry-8c9bd0680afcc1"></a>

### `draw_order`

Тип `int` · Запись `set_draw_order` · Чтение `get_draw_order` · Перечисление `CPUParticles2D.DrawOrder` · По умолчанию `0`

Порядок отрисовки частиц.

<a id="entry-7999be01426282"></a>

### `emission_colors`

Тип `PackedColorArray` · Запись `set_emission_colors` · Чтение `get_emission_colors`

Устанавливает [Color](type-Color.md)s для модуляции частиц при использовании `EMISSION_SHAPE_POINTS` или `EMISSION_SHAPE_DIRECTED_POINTS`.

<a id="entry-be5fbe107084bb"></a>

### `emission_normals`

Тип `PackedVector2Array` · Запись `set_emission_normals` · Чтение `get_emission_normals`

Задает направление, в котором будут испускаться частицы при использовании `EMISSION_SHAPE_DIRECTED_POINTS`.

<a id="entry-dc28db44a7d8fe"></a>

### `emission_points`

Тип `PackedVector2Array` · Запись `set_emission_points` · Чтение `get_emission_points`

Устанавливает начальные позиции для создания частиц при использовании `EMISSION_SHAPE_POINTS` или `EMISSION_SHAPE_DIRECTED_POINTS`.

<a id="entry-bc70a6210d8040"></a>

### `emission_rect_extents`

Тип `Vector2` · Запись `set_emission_rect_extents` · Чтение `get_emission_rect_extents`

Границы прямоугольника, если `emission_shape` установлен в `EMISSION_SHAPE_RECTANGLE`.

<a id="entry-f52b7d3ee27467"></a>

### `emission_ring_inner_radius`

Тип `float` · Запись `set_emission_ring_inner_radius` · Чтение `get_emission_ring_inner_radius`

Внутренний радиус кольца, если параметр `emission_shape` установлен на `EMISSION_SHAPE_RING`.

<a id="entry-5fcf82090da8b5"></a>

### `emission_ring_radius`

Тип `float` · Запись `set_emission_ring_radius` · Чтение `get_emission_ring_radius`

Внешний радиус кольца, если параметр `emission_shape` установлен на `EMISSION_SHAPE_RING`.

<a id="entry-3373dca91ab48a"></a>

### `emission_shape`

Тип `int` · Запись `set_emission_shape` · Чтение `get_emission_shape` · Перечисление `CPUParticles2D.EmissionShape` · По умолчанию `0`

Внутри этой области будут испускаться частицы.

<a id="entry-953ae9d9a6e6e6"></a>

### `emission_sphere_radius`

Тип `float` · Запись `set_emission_sphere_radius` · Чтение `get_emission_sphere_radius`

Радиус сферы, если `emission_shape` установлен в `EMISSION_SHAPE_SPHERE`.

<a id="entry-c6a2bf81a327e9"></a>

### `emitting`

Тип `bool` · Запись `set_emitting` · Чтение `is_emitting` · По умолчанию `true`

Если `true`, частицы испускаются. `emitting` можно использовать для запуска и остановки испускания частиц. Однако, если `one_shot` равно `true`, установка `emitting` в `true` не перезапустит цикл испускания, пока все активные частицы не закончат обработку. Вы можете использовать сигнал [signalfinished], чтобы получать уведомления, как только все активные частицы закончат обработку.

<a id="entry-2e2de0b51a6cdb"></a>

### `explosiveness`

Тип `float` · Запись `set_explosiveness_ratio` · Чтение `get_explosiveness_ratio` · По умолчанию `0.0`

Насколько быстро выбрасываются частицы в цикле эмиссии. Если больше `0`, то будет разрыв в эмиссии до начала следующего цикла.

<a id="entry-8e538c3f280117"></a>

### `fixed_fps`

Тип `int` · Запись `set_fixed_fps` · Чтение `get_fixed_fps` · По умолчанию `0`

Частота кадров системы частиц зафиксирована на значении. Например, изменение значения на 2 заставит частицы рендериться со скоростью 2 кадра в секунду. Обратите внимание, что это не замедляет симуляцию самой системы частиц.

<a id="entry-d5d286ac7dc927"></a>

### `fract_delta`

Тип `bool` · Запись `set_fractional_delta` · Чтение `get_fractional_delta` · По умолчанию `true`

Если `true`, то выполняется дробный расчет дельты, который обеспечивает более плавный эффект отображения частиц.

<a id="entry-7827a522f9fe40"></a>

### `gravity`

Тип `Vector2` · Запись `set_gravity` · Чтение `get_gravity` · По умолчанию `Vector2(0, 980)`

Гравитация действует на каждую частицу.

<a id="entry-19eb781bde31c3"></a>

### `hue_variation_curve`

Тип `Curve` · Запись `set_param_curve` · Чтение `get_param_curve`

Оттенок каждой частицы будет меняться вдоль этой [Curve](type-Curve.md). Должна быть единица [Curve](type-Curve.md).

<a id="entry-654db892d6e3b6"></a>

### `hue_variation_max`

Тип `float` · Запись `set_param_max` · Чтение `get_param_max` · По умолчанию `0.0`

Максимальное начальное изменение оттенка, применяемое к каждой частице. Это изменит оттенок цвета частицы.

<a id="entry-94790556ebb3a1"></a>

### `hue_variation_min`

Тип `float` · Запись `set_param_min` · Чтение `get_param_min` · По умолчанию `0.0`

Минимальный эквивалент `hue_variation_max`.

<a id="entry-3f75310989e022"></a>

### `initial_velocity_max`

Тип `float` · Запись `set_param_max` · Чтение `get_param_max` · По умолчанию `0.0`

Максимальная начальная величина скорости для каждой частицы. Направление определяется из `direction` и `spread`.

<a id="entry-e688e4a1cce692"></a>

### `initial_velocity_min`

Тип `float` · Запись `set_param_min` · Чтение `get_param_min` · По умолчанию `0.0`

Минимальный эквивалент `initial_velocity_max`.

<a id="entry-78322d4643e8bc"></a>

### `lifetime`

Тип `float` · Запись `set_lifetime` · Чтение `get_lifetime` · По умолчанию `1.0`

Количество времени, в течение которого каждая частица будет существовать.

<a id="entry-31aebfe63ed740"></a>

### `lifetime_randomness`

Тип `float` · Запись `set_lifetime_randomness` · Чтение `get_lifetime_randomness` · По умолчанию `0.0`

Коэффициент случайности времени жизни частицы.

<a id="entry-bfb66fbad758aa"></a>

### `linear_accel_curve`

Тип `Curve` · Запись `set_param_curve` · Чтение `get_param_curve`

Линейное ускорение каждой частицы будет изменяться вдоль этой [Curve](type-Curve.md). Должно быть единицей [Curve](type-Curve.md).

<a id="entry-cef27c45a1893d"></a>

### `linear_accel_max`

Тип `float` · Запись `set_param_max` · Чтение `get_param_max` · По умолчанию `0.0`

Максимальное линейное ускорение, приложенное к каждой частице в направлении движения.

<a id="entry-251cc7de144913"></a>

### `linear_accel_min`

Тип `float` · Запись `set_param_min` · Чтение `get_param_min` · По умолчанию `0.0`

Минимальный эквивалент `linear_accel_max`.

<a id="entry-dd532f570863b8"></a>

### `local_coords`

Тип `bool` · Запись `set_use_local_coordinates` · Чтение `get_use_local_coordinates` · По умолчанию `false`

Если `true`, частицы используют координатное пространство родительского узла (известное как локальные координаты). Это заставит частицы двигаться и вращаться вдоль узла [CPUParticles2D](type-CPUParticles2D.md) (и его родителей) при его перемещении или повороте. Если `false`, частицы используют глобальные координаты; они не будут двигаться или вращаться вдоль узла [CPUParticles2D](type-CPUParticles2D.md) (и его родителей) при его перемещении или повороте.

<a id="entry-8ebfd2c6c5c7db"></a>

### `one_shot`

Тип `bool` · Запись `set_one_shot` · Чтение `get_one_shot` · По умолчанию `false`

Если `true`, происходит только один цикл эмиссии. Если установить `true` во время цикла, эмиссия прекратится в конце цикла.

<a id="entry-f503b224a3fa2c"></a>

### `orbit_velocity_curve`

Тип `Curve` · Запись `set_param_curve` · Чтение `get_param_curve`

Орбитальная скорость каждой частицы будет меняться вдоль этой [Curve](type-Curve.md). Должна быть единицей [Curve](type-Curve.md).

<a id="entry-8e03875f7381de"></a>

### `orbit_velocity_max`

Тип `float` · Запись `set_param_max` · Чтение `get_param_max` · По умолчанию `0.0`

Максимальная орбитальная скорость, применяемая к каждой частице. Заставляет частицы вращаться вокруг начала координат. Указывается в количестве полных оборотов вокруг начала координат в секунду.

<a id="entry-5bb5e14b353c3c"></a>

### `orbit_velocity_min`

Тип `float` · Запись `set_param_min` · Чтение `get_param_min` · По умолчанию `0.0`

Минимальный эквивалент `orbit_velocity_max`.

<a id="entry-7c54b2f789fc43"></a>

### `particle_flag_align_y`

Тип `bool` · Запись `set_particle_flag` · Чтение `get_particle_flag` · По умолчанию `false`

Совместите ось Y частицы с направлением ее скорости.

<a id="entry-f3b676bf673813"></a>

### `physics_interpolation_mode`

Тип `int` · Запись `set_physics_interpolation_mode` · Чтение `get_physics_interpolation_mode` · Переопределяет `Node` · Перечисление `Node.PhysicsInterpolationMode` · По умолчанию `2`

Свойство унаследовано от [Node](type-Node.md). Здесь приведено значение для CPUParticles2D.

Режим интерполяции физики для данного узла. Действует только в том случае, если `ProjectSettings.physics/common/physics_interpolation` или `SceneTree.physics_interpolation` имеет значение `true`.
По умолчанию узлы наследуют режим интерполяции физики от своего родителя. Это свойство может включать или отключать интерполяцию физики индивидуально для каждого узла, независимо от режима интерполяции физики их родителей.
**Примечание:** В некоторых типах узлов, таких как [VehicleWheel3D](type-VehicleWheel3D.md), интерполяция физики отключена по умолчанию, поскольку они используют собственное решение.
**Примечание:** При телепортации узла в удалённое положение рекомендуется временно отключить интерполяцию с помощью `Node.reset_physics_interpolation` *после* перемещения узла. Это позволит избежать визуального перехода между старым и новым положением.

<a id="entry-f2789effac83f3"></a>

### `preprocess`

Тип `float` · Запись `set_pre_process_time` · Чтение `get_pre_process_time` · По умолчанию `0.0`

Система частиц запускается так, как будто она уже проработала указанное количество секунд.

<a id="entry-a7b61681c4a511"></a>

### `radial_accel_curve`

Тип `Curve` · Запись `set_param_curve` · Чтение `get_param_curve`

Радиальное ускорение каждой частицы будет изменяться вдоль этой [Curve](type-Curve.md). Должно быть единицей [Curve](type-Curve.md).

<a id="entry-d1f994a33c6e47"></a>

### `radial_accel_max`

Тип `float` · Запись `set_param_max` · Чтение `get_param_max` · По умолчанию `0.0`

Максимальное радиальное ускорение, применяемое к каждой частице. Заставляет частицу ускоряться от начала координат или к нему, если отрицательно.

<a id="entry-4e124ff206a9f2"></a>

### `radial_accel_min`

Тип `float` · Запись `set_param_min` · Чтение `get_param_min` · По умолчанию `0.0`

Минимальный эквивалент `radial_accel_max`.

<a id="entry-4e082702e22027"></a>

### `randomness`

Тип `float` · Запись `set_randomness_ratio` · Чтение `get_randomness_ratio` · По умолчанию `0.0`

Коэффициент случайности времени жизни излучения.

<a id="entry-27bfc427abf2ab"></a>

### `scale_amount_curve`

Тип `Curve` · Запись `set_param_curve` · Чтение `get_param_curve`

Масштаб каждой частицы будет меняться вдоль этой [Curve](type-Curve.md). Должен быть единицей [Curve](type-Curve.md).

<a id="entry-cd9835425ee500"></a>

### `scale_amount_max`

Тип `float` · Запись `set_param_max` · Чтение `get_param_max` · По умолчанию `1.0`

Максимальный начальный масштаб, применяемый к каждой частице.

<a id="entry-2a1dbcc90a1791"></a>

### `scale_amount_min`

Тип `float` · Запись `set_param_min` · Чтение `get_param_min` · По умолчанию `1.0`

Минимальный эквивалент `scale_amount_max`.

<a id="entry-bad88bae69b171"></a>

### `scale_curve_x`

Тип `Curve` · Запись `set_scale_curve_x` · Чтение `get_scale_curve_x`

Горизонтальный масштаб каждой частицы будет меняться вдоль этой [Curve](type-Curve.md). Должен быть единичным [Curve](type-Curve.md). 
`split_scale` должен быть включен.

<a id="entry-6d7963c11d41f4"></a>

### `scale_curve_y`

Тип `Curve` · Запись `set_scale_curve_y` · Чтение `get_scale_curve_y`

Вертикальный масштаб каждой частицы будет меняться вдоль этой [Curve](type-Curve.md). Должен быть единичным [Curve](type-Curve.md). 
`split_scale` должен быть включен.

<a id="entry-94945ebf4bc802"></a>

### `seed`

Тип `int` · Запись `set_seed` · Чтение `get_seed` · По умолчанию `0`

Устанавливает случайное семя, используемое системой частиц. Действует только если `use_fixed_seed` равен `true`.

<a id="entry-bd1cdcec1afb3f"></a>

### `speed_scale`

Тип `float` · Запись `set_speed_scale` · Чтение `get_speed_scale` · По умолчанию `1.0`

Коэффициент масштабирования скорости работы системы частиц. Значение `0` может использоваться для остановки частиц.

<a id="entry-bb9559ac3c2132"></a>

### `split_scale`

Тип `bool` · Запись `set_split_scale` · Чтение `get_split_scale` · По умолчанию `false`

Если `true`, кривая шкалы будет разделена на компоненты x и y. См. `scale_curve_x` и `scale_curve_y`.

<a id="entry-edbda2a7cec231"></a>

### `spread`

Тип `float` · Запись `set_spread` · Чтение `get_spread` · По умолчанию `45.0`

Начальное направление каждой частицы варьируется от `+распространение` до `-распространение` градусов.

<a id="entry-f3f4f43a97dd2b"></a>

### `tangential_accel_curve`

Тип `Curve` · Запись `set_param_curve` · Чтение `get_param_curve`

Тангенциальное ускорение каждой частицы будет меняться вдоль этой [Curve](type-Curve.md). Должно быть единицей [Curve](type-Curve.md).

<a id="entry-4b92628a729727"></a>

### `tangential_accel_max`

Тип `float` · Запись `set_param_max` · Чтение `get_param_max` · По умолчанию `0.0`

Максимальное тангенциальное ускорение, приложенное к каждой частице. Тангенциальное ускорение перпендикулярно скорости частицы, что придает частицам вихревое движение.

<a id="entry-26d6d0ac7eb451"></a>

### `tangential_accel_min`

Тип `float` · Запись `set_param_min` · Чтение `get_param_min` · По умолчанию `0.0`

Минимальный эквивалент `tangential_accel_max`.

<a id="entry-88695f6d58f6ea"></a>

### `texture`

Тип `Texture2D` · Запись `set_texture` · Чтение `get_texture`

Текстура частиц. Если `null`, частицы будут квадратными.

<a id="entry-b4b8a1c13905d4"></a>

### `use_fixed_seed`

Тип `bool` · Запись `set_use_fixed_seed` · Чтение `get_use_fixed_seed` · По умолчанию `false`

Если `true`, частицы будут использовать одно и то же семя для каждой симуляции, используя семя, определенное в `seed`. Это полезно в ситуациях, когда визуальный результат должен быть согласованным между повторами, например, при использовании режима Movie Maker.

## Сигналы

<a id="entry-a96f4e23d371dd"></a>

### `finished()`

Выпускается, когда все активные частицы завершили обработку. Когда `one_shot` отключен, частицы будут обрабатываться непрерывно, поэтому это никогда не выпускается.

## Константы и перечисления

<a id="entry-6faafe1cfe1aa7"></a>

### `DRAW_ORDER_INDEX`

Значение `0` · Перечисление `DrawOrder`

Частицы рисуются в порядке испускания.

<a id="entry-b3886a3780c77a"></a>

### `DRAW_ORDER_LIFETIME`

Значение `1` · Перечисление `DrawOrder`

Частицы рисуются в порядке оставшегося времени жизни. Другими словами, частица с наибольшим временем жизни рисуется спереди.

<a id="entry-8eb09688bd4387"></a>

### `PARAM_INITIAL_LINEAR_VELOCITY`

Значение `0` · Перечисление `Parameter`

Используйте с `set_param_min`, `set_param_max` и `set_param_curve` для установки начальных свойств скорости.

<a id="entry-41ab863c234568"></a>

### `PARAM_ANGULAR_VELOCITY`

Значение `1` · Перечисление `Parameter`

Используйте с `set_param_min`, `set_param_max` и `set_param_curve` для установки свойств угловой скорости.

<a id="entry-cb945e80913cdd"></a>

### `PARAM_ORBIT_VELOCITY`

Значение `2` · Перечисление `Parameter`

Используйте с `set_param_min`, `set_param_max` и `set_param_curve` для задания свойств орбитальной скорости.

<a id="entry-30872099215edd"></a>

### `PARAM_LINEAR_ACCEL`

Значение `3` · Перечисление `Parameter`

Используйте с `set_param_min`, `set_param_max` и `set_param_curve` для установки свойств линейного ускорения.

<a id="entry-8f31d32a11b3d1"></a>

### `PARAM_RADIAL_ACCEL`

Значение `4` · Перечисление `Parameter`

Используйте с `set_param_min`, `set_param_max` и `set_param_curve` для установки свойств радиального ускорения.

<a id="entry-a5c306efd1f6d7"></a>

### `PARAM_TANGENTIAL_ACCEL`

Значение `5` · Перечисление `Parameter`

Используйте с `set_param_min`, `set_param_max` и `set_param_curve` для установки свойств тангенциального ускорения.

<a id="entry-131b8402d268c8"></a>

### `PARAM_DAMPING`

Значение `6` · Перечисление `Parameter`

Используйте с `set_param_min`, `set_param_max` и `set_param_curve` для установки свойств демпфирования.

<a id="entry-52870b0362842a"></a>

### `PARAM_ANGLE`

Значение `7` · Перечисление `Parameter`

Используйте с `set_param_min`, `set_param_max` и `set_param_curve` для установки свойств угла.

<a id="entry-8fcffc6333b0f8"></a>

### `PARAM_SCALE`

Значение `8` · Перечисление `Parameter`

Используйте с `set_param_min`, `set_param_max` и `set_param_curve` для установки свойств масштаба.

<a id="entry-06bba4929a7807"></a>

### `PARAM_HUE_VARIATION`

Значение `9` · Перечисление `Parameter`

Используйте с `set_param_min`, `set_param_max` и `set_param_curve` для установки свойств изменения оттенка.

<a id="entry-9961fdf6a7e141"></a>

### `PARAM_ANIM_SPEED`

Значение `10` · Перечисление `Parameter`

Используйте с `set_param_min`, `set_param_max` и `set_param_curve` для установки свойств скорости анимации.

<a id="entry-3b6e4e9831f87d"></a>

### `PARAM_ANIM_OFFSET`

Значение `11` · Перечисление `Parameter`

Используйте с `set_param_min`, `set_param_max` и `set_param_curve` для установки свойств смещения анимации.

<a id="entry-ce22d4a8c6f733"></a>

### `PARAM_MAX`

Значение `12` · Перечисление `Parameter`

Представляет размер перечисления `Parameter`.

<a id="entry-598e79ca4f7d4f"></a>

### `PARTICLE_FLAG_ALIGN_Y_TO_VELOCITY`

Значение `0` · Перечисление `ParticleFlags`

Используйте с `set_particle_flag` для установки `particle_flag_align_y`.

<a id="entry-3073ce25fbf6a3"></a>

### `PARTICLE_FLAG_ROTATE_Y`

Значение `1` · Перечисление `ParticleFlags`

Присутствует для согласованности с узлами 3D-частиц, не используется в 2D.

<a id="entry-a752acc864f4dd"></a>

### `PARTICLE_FLAG_DISABLE_Z`

Значение `2` · Перечисление `ParticleFlags`

Присутствует для согласованности с узлами 3D-частиц, не используется в 2D.

<a id="entry-c26b21052e190b"></a>

### `PARTICLE_FLAG_MAX`

Значение `3` · Перечисление `ParticleFlags`

Представляет размер перечисления `ParticleFlags`.

<a id="entry-65bd8c97d84031"></a>

### `EMISSION_SHAPE_POINT`

Значение `0` · Перечисление `EmissionShape`

Все частицы будут испускаться из одной точки.

<a id="entry-81674d95fff742"></a>

### `EMISSION_SHAPE_SPHERE`

Значение `1` · Перечисление `EmissionShape`

Частицы будут испускаться в объеме сферы, сплющенной в двух измерениях.

<a id="entry-b1c5cf1d42edc7"></a>

### `EMISSION_SHAPE_SPHERE_SURFACE`

Значение `2` · Перечисление `EmissionShape`

Частицы будут испускаться на поверхности сферы, сплющенной в двух измерениях.

<a id="entry-35a2cabd5f4854"></a>

### `EMISSION_SHAPE_RECTANGLE`

Значение `3` · Перечисление `EmissionShape`

Частицы будут испускаться в области прямоугольника.

<a id="entry-3d9abba42f5d49"></a>

### `EMISSION_SHAPE_POINTS`

Значение `4` · Перечисление `EmissionShape`

Частицы будут испускаться в точке, выбранной случайным образом среди `emission_points`. Цвет частиц будет модулироваться `emission_colors`.

<a id="entry-5409e66b466394"></a>

### `EMISSION_SHAPE_DIRECTED_POINTS`

Значение `5` · Перечисление `EmissionShape`

Частицы будут испускаться в позиции, выбранной случайным образом среди `emission_points`. Скорость и вращение частиц будут установлены на основе `emission_normals`. Цвет частиц будет модулироваться `emission_colors`.

<a id="entry-3df61876c25c51"></a>

### `EMISSION_SHAPE_RING`

Значение `6` · Перечисление `EmissionShape`

Частицы будут испускаться в области кольца, параметризованной его внешним и внутренним радиусом.

<a id="entry-b9d2c322590c80"></a>

### `EMISSION_SHAPE_MAX`

Значение `7` · Перечисление `EmissionShape`

Представляет размер перечисления `EmissionShape`.

## Дополнительные методы в дампе Windows

<a id="entry-24e321066e6eff"></a>

### `set_emitting(emitting: bool) → void`

[cpu_particles_2d.cpp, строка 48](../source/scene/b156f3a92330a8.html#f0)

Записывает значение свойства `emitting`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-3deeb580ccdc6b"></a>

### `set_amount(amount: int) → void`

[cpu_particles_2d.cpp, строка 72](../source/scene/b156f3a92330a8.html#f2)

Записывает значение свойства `amount`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-9cc6ed176e1b3c"></a>

### `set_lifetime(secs: float) → void`

[cpu_particles_2d.cpp, строка 90](../source/scene/b156f3a92330a8.html#f3)

Записывает значение свойства `lifetime`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-baa16054201a25"></a>

### `set_one_shot(enable: bool) → void`

[cpu_particles_2d.cpp, строка 95](../source/scene/b156f3a92330a8.html#f4)

Записывает значение свойства `one_shot`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-b3508b406b6361"></a>

### `set_pre_process_time(secs: float) → void`

[cpu_particles_2d.cpp, строка 99](../source/scene/b156f3a92330a8.html#f5)

Записывает значение свойства `preprocess`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-47c969862ef1d7"></a>

### `set_explosiveness_ratio(ratio: float) → void`

[cpu_particles_2d.cpp, строка 103](../source/scene/b156f3a92330a8.html#f6)

Записывает значение свойства `explosiveness`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-fc72e98293f36d"></a>

### `set_randomness_ratio(ratio: float) → void`

[cpu_particles_2d.cpp, строка 107](../source/scene/b156f3a92330a8.html#f7)

Записывает значение свойства `randomness`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-0f4c14045ce3a8"></a>

### `set_lifetime_randomness(random: float) → void`

[cpu_particles_2d.cpp, строка 111](../source/scene/b156f3a92330a8.html#f8)

Записывает значение свойства `lifetime_randomness`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-8cf280adcc732d"></a>

### `set_use_local_coordinates(enable: bool) → void`

[cpu_particles_2d.cpp, строка 115](../source/scene/b156f3a92330a8.html#f9)

Записывает значение свойства `local_coords`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-27301cf5e65be5"></a>

### `set_fixed_fps(fps: int) → void`

[cpu_particles_2d.cpp, строка 288](../source/scene/b156f3a92330a8.html#f28)

Записывает значение свойства `fixed_fps`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-132e64b1f8411e"></a>

### `set_fractional_delta(enable: bool) → void`

[cpu_particles_2d.cpp, строка 296](../source/scene/b156f3a92330a8.html#f30)

Записывает значение свойства `fract_delta`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-abc00b26cef40e"></a>

### `set_speed_scale(scale: float) → void`

[cpu_particles_2d.cpp, строка 134](../source/scene/b156f3a92330a8.html#f10)

Записывает значение свойства `speed_scale`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-c24ba5b9b53576"></a>

### `is_emitting() → bool`

[cpu_particles_2d.cpp, строка 138](../source/scene/b156f3a92330a8.html#f11)

Возвращает значение свойства `emitting`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-8144e282092fce"></a>

### `get_amount() → int`

[cpu_particles_2d.cpp, строка 142](../source/scene/b156f3a92330a8.html#f12)

Возвращает значение свойства `amount`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-b57e37d1013303"></a>

### `get_lifetime() → float`

[cpu_particles_2d.cpp, строка 146](../source/scene/b156f3a92330a8.html#f13)

Возвращает значение свойства `lifetime`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-94323b37171e7b"></a>

### `get_one_shot() → bool`

[cpu_particles_2d.cpp, строка 150](../source/scene/b156f3a92330a8.html#f14)

Возвращает значение свойства `one_shot`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-89464699aebd98"></a>

### `get_pre_process_time() → float`

[cpu_particles_2d.cpp, строка 154](../source/scene/b156f3a92330a8.html#f15)

Возвращает значение свойства `preprocess`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-b9dfc84af6f3ec"></a>

### `get_explosiveness_ratio() → float`

[cpu_particles_2d.cpp, строка 158](../source/scene/b156f3a92330a8.html#f16)

Возвращает значение свойства `explosiveness`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-7732bddcd0e21a"></a>

### `get_randomness_ratio() → float`

[cpu_particles_2d.cpp, строка 162](../source/scene/b156f3a92330a8.html#f17)

Возвращает значение свойства `randomness`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-16f4cdb9a465e8"></a>

### `get_lifetime_randomness() → float`

[cpu_particles_2d.cpp, строка 166](../source/scene/b156f3a92330a8.html#f18)

Возвращает значение свойства `lifetime_randomness`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-904254e0bcf8f8"></a>

### `get_use_local_coordinates() → bool`

[cpu_particles_2d.cpp, строка 170](../source/scene/b156f3a92330a8.html#f19)

Возвращает значение свойства `local_coords`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-80a8bc8745d5ac"></a>

### `get_fixed_fps() → int`

[cpu_particles_2d.cpp, строка 292](../source/scene/b156f3a92330a8.html#f29)

Возвращает значение свойства `fixed_fps`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-24e121372fad76"></a>

### `get_fractional_delta() → bool`

[cpu_particles_2d.cpp, строка 300](../source/scene/b156f3a92330a8.html#f31)

Возвращает значение свойства `fract_delta`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-85cecab657a7ef"></a>

### `get_speed_scale() → float`

[cpu_particles_2d.cpp, строка 174](../source/scene/b156f3a92330a8.html#f20)

Возвращает значение свойства `speed_scale`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-53dbe34b088536"></a>

### `set_use_fixed_seed(use_fixed_seed: bool) → void`

[cpu_particles_2d.cpp, строка 605](../source/scene/b156f3a92330a8.html#f77)

Записывает значение свойства `use_fixed_seed`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-faaacbec590146"></a>

### `get_use_fixed_seed() → bool`

[cpu_particles_2d.cpp, строка 613](../source/scene/b156f3a92330a8.html#f78)

Возвращает значение свойства `use_fixed_seed`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-efe7e8eddfba90"></a>

### `set_seed(seed: int) → void`

[cpu_particles_2d.cpp, строка 617](../source/scene/b156f3a92330a8.html#f79)

Записывает значение свойства `seed`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-32aff93e1394d8"></a>

### `get_seed() → int`

[cpu_particles_2d.cpp, строка 631](../source/scene/b156f3a92330a8.html#f81)

Возвращает значение свойства `seed`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-9b019cea3f4d66"></a>

### `set_draw_order(order: enum::CPUParticles2D.DrawOrder) → void`

[cpu_particles_2d.cpp, строка 178](../source/scene/b156f3a92330a8.html#f21)

Записывает значение свойства `draw_order`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-34a1a537cd3cbb"></a>

### `get_draw_order() → enum::CPUParticles2D.DrawOrder`

[cpu_particles_2d.cpp, строка 182](../source/scene/b156f3a92330a8.html#f22)

Возвращает значение свойства `draw_order`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-da435adb1bf42e"></a>

### `set_texture(texture: Texture2D) → void`

[cpu_particles_2d.cpp, строка 237](../source/scene/b156f3a92330a8.html#f24)

Записывает значение свойства `texture`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-cd8d485624faab"></a>

### `get_texture() → Texture2D`

[cpu_particles_2d.cpp, строка 284](../source/scene/b156f3a92330a8.html#f27)

Возвращает значение свойства `texture`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-00460f7b0eee44"></a>

### `set_direction(direction: Vector2) → void`

[cpu_particles_2d.cpp, строка 341](../source/scene/b156f3a92330a8.html#f34)

Записывает значение свойства `direction`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-4b2ec24fa7449e"></a>

### `get_direction() → Vector2`

[cpu_particles_2d.cpp, строка 345](../source/scene/b156f3a92330a8.html#f35)

Возвращает значение свойства `direction`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-18e3fa852fd2cb"></a>

### `set_spread(spread: float) → void`

[cpu_particles_2d.cpp, строка 349](../source/scene/b156f3a92330a8.html#f36)

Записывает значение свойства `spread`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-3c62e6489a7a1e"></a>

### `get_spread() → float`

[cpu_particles_2d.cpp, строка 353](../source/scene/b156f3a92330a8.html#f37)

Возвращает значение свойства `spread`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-5852d14330e554"></a>

### `set_color(color: Color) → void`

[cpu_particles_2d.cpp, строка 451](../source/scene/b156f3a92330a8.html#f45)

Записывает значение свойства `color`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-465d04b33bcdb0"></a>

### `get_color() → Color`

[cpu_particles_2d.cpp, строка 455](../source/scene/b156f3a92330a8.html#f46)

Возвращает значение свойства `color`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-63495165bd49e1"></a>

### `set_color_ramp(ramp: Gradient) → void`

[cpu_particles_2d.cpp, строка 459](../source/scene/b156f3a92330a8.html#f47)

Записывает значение свойства `color_ramp`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-ea14cafc2e8f0b"></a>

### `get_color_ramp() → Gradient`

[cpu_particles_2d.cpp, строка 463](../source/scene/b156f3a92330a8.html#f48)

Возвращает значение свойства `color_ramp`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-072a68172848ce"></a>

### `set_color_initial_ramp(ramp: Gradient) → void`

[cpu_particles_2d.cpp, строка 467](../source/scene/b156f3a92330a8.html#f49)

Записывает значение свойства `color_initial_ramp`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-d1b0e0cbab3521"></a>

### `get_color_initial_ramp() → Gradient`

[cpu_particles_2d.cpp, строка 471](../source/scene/b156f3a92330a8.html#f50)

Возвращает значение свойства `color_initial_ramp`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-b5542803c728a1"></a>

### `set_emission_shape(shape: enum::CPUParticles2D.EmissionShape) → void`

[cpu_particles_2d.cpp, строка 485](../source/scene/b156f3a92330a8.html#f53)

Записывает значение свойства `emission_shape`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-c569361eb9a4e8"></a>

### `get_emission_shape() → enum::CPUParticles2D.EmissionShape`

[cpu_particles_2d.cpp, строка 568](../source/scene/b156f3a92330a8.html#f68)

Возвращает значение свойства `emission_shape`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-4cfc87612f8c62"></a>

### `set_emission_sphere_radius(radius: float) → void`

[cpu_particles_2d.cpp, строка 496](../source/scene/b156f3a92330a8.html#f54)

Записывает значение свойства `emission_sphere_radius`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-6837e5efdaf9b2"></a>

### `get_emission_sphere_radius() → float`

[cpu_particles_2d.cpp, строка 540](../source/scene/b156f3a92330a8.html#f61)

Возвращает значение свойства `emission_sphere_radius`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-84595eb7474d61"></a>

### `set_emission_rect_extents(extents: Vector2) → void`

[cpu_particles_2d.cpp, строка 508](../source/scene/b156f3a92330a8.html#f55)

Записывает значение свойства `emission_rect_extents`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-a3b5f601835afd"></a>

### `get_emission_rect_extents() → Vector2`

[cpu_particles_2d.cpp, строка 544](../source/scene/b156f3a92330a8.html#f62)

Возвращает значение свойства `emission_rect_extents`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-b96e54386f99c1"></a>

### `set_emission_points(array: PackedVector2Array) → void`

[cpu_particles_2d.cpp, строка 520](../source/scene/b156f3a92330a8.html#f56)

Записывает значение свойства `emission_points`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-89df8435c3e05f"></a>

### `get_emission_points() → PackedVector2Array`

[cpu_particles_2d.cpp, строка 548](../source/scene/b156f3a92330a8.html#f63)

Возвращает значение свойства `emission_points`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-6a3f5c2d6d86e2"></a>

### `set_emission_normals(array: PackedVector2Array) → void`

[cpu_particles_2d.cpp, строка 524](../source/scene/b156f3a92330a8.html#f57)

Записывает значение свойства `emission_normals`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-9bf35928489a5b"></a>

### `get_emission_normals() → PackedVector2Array`

[cpu_particles_2d.cpp, строка 552](../source/scene/b156f3a92330a8.html#f64)

Возвращает значение свойства `emission_normals`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-b735770b2160f2"></a>

### `set_emission_colors(array: PackedColorArray) → void`

[cpu_particles_2d.cpp, строка 528](../source/scene/b156f3a92330a8.html#f58)

Записывает значение свойства `emission_colors`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-e16e90456267a3"></a>

### `get_emission_colors() → PackedColorArray`

[cpu_particles_2d.cpp, строка 556](../source/scene/b156f3a92330a8.html#f65)

Возвращает значение свойства `emission_colors`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-f8818e151360df"></a>

### `set_emission_ring_inner_radius(inner_radius: float) → void`

[cpu_particles_2d.cpp, строка 532](../source/scene/b156f3a92330a8.html#f59)

Записывает значение свойства `emission_ring_inner_radius`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-f59329ddc467d3"></a>

### `get_emission_ring_inner_radius() → float`

[cpu_particles_2d.cpp, строка 560](../source/scene/b156f3a92330a8.html#f66)

Возвращает значение свойства `emission_ring_inner_radius`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-ec5b3ba904b2dd"></a>

### `set_emission_ring_radius(radius: float) → void`

[cpu_particles_2d.cpp, строка 536](../source/scene/b156f3a92330a8.html#f60)

Записывает значение свойства `emission_ring_radius`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-664eb1fdfba05a"></a>

### `get_emission_ring_radius() → float`

[cpu_particles_2d.cpp, строка 564](../source/scene/b156f3a92330a8.html#f67)

Возвращает значение свойства `emission_ring_radius`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-e51c2c9cbbe396"></a>

### `get_gravity() → Vector2`

[cpu_particles_2d.cpp, строка 576](../source/scene/b156f3a92330a8.html#f70)

Возвращает значение свойства `gravity`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-1e2bb15cb92ae2"></a>

### `set_gravity(accel_vec: Vector2) → void`

[cpu_particles_2d.cpp, строка 572](../source/scene/b156f3a92330a8.html#f69)

Записывает значение свойства `gravity`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-adc7fdbdc58ed6"></a>

### `get_split_scale() → bool`

[cpu_particles_2d.cpp, строка 601](../source/scene/b156f3a92330a8.html#f76)

Возвращает значение свойства `split_scale`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-e2df7d2d833a1d"></a>

### `set_split_scale(split_scale: bool) → void`

[cpu_particles_2d.cpp, строка 588](../source/scene/b156f3a92330a8.html#f73)

Записывает значение свойства `split_scale`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-c6272aeac607e5"></a>

### `get_scale_curve_x() → Curve`

[cpu_particles_2d.cpp, строка 593](../source/scene/b156f3a92330a8.html#f74)

Возвращает значение свойства `scale_curve_x`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-a2063a1ba017a2"></a>

### `set_scale_curve_x(scale_curve: Curve) → void`

[cpu_particles_2d.cpp, строка 580](../source/scene/b156f3a92330a8.html#f71)

Записывает значение свойства `scale_curve_x`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-98352e756ed038"></a>

### `get_scale_curve_y() → Curve`

[cpu_particles_2d.cpp, строка 597](../source/scene/b156f3a92330a8.html#f75)

Возвращает значение свойства `scale_curve_y`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-11ecf87d7c5ad1"></a>

### `set_scale_curve_y(scale_curve: Curve) → void`

[cpu_particles_2d.cpp, строка 584](../source/scene/b156f3a92330a8.html#f72)

Записывает значение свойства `scale_curve_y`. Ограничения и смысл значения приведены в описании свойства выше.

## Реализация в исходниках

- [scene/2d/cpu_particles_2d.compat.inc](../source/scene/ccbc8054f428a4.html)
- [scene/2d/cpu_particles_2d.cpp](../source/scene/b156f3a92330a8.html)
