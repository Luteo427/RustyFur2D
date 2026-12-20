# CPUParticles3D

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [GeometryInstance3D](type-GeometryInstance3D.md) → [VisualInstance3D](type-VisualInstance3D.md) → [Node3D](type-Node3D.md) → [Node](type-Node.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/CPUParticles3D.xml)

3D-излучатель частиц на базе процессора.

Узел 3D-частиц на базе ЦП, используемый для создания различных систем частиц и эффектов.
См. также [GPUParticles3D](type-GPUParticles3D.md), который обеспечивает ту же функциональность с аппаратным ускорением, но может не работать на старых устройствах.

core · Создание экземпляра через ClassDB доступно

## Руководства

- [Particle systems (3D)](../manual/tutorials/3d/particles/index.html)

## Методы

<a id="entry-79ff0ff4f699ef"></a>

### `capture_aabb() → AABB`

[cpu_particles_3d.cpp, строка 565](../source/scene/778bdd2be9e698.html#f87)

Модификаторы `const`

Возвращает выровненный по осям ограничивающий прямоугольник, содержащий все частицы, активные в текущем кадре.

<a id="entry-f431b31387dfa8"></a>

### `convert_from_particles(particles: Node) → void`

[cpu_particles_3d.cpp, строка 1460](../source/scene/778bdd2be9e698.html#f102)

Устанавливает свойства этого узла для соответствия заданному узлу [GPUParticles3D](type-GPUParticles3D.md) с назначенным [ParticleProcessMaterial](type-ParticleProcessMaterial.md).

<a id="entry-19759984fd93e9"></a>

### `get_param_curve(param: int) → Curve`

[cpu_particles_3d.cpp, строка 384](../source/scene/778bdd2be9e698.html#f46)

Модификаторы `const`

Аргумент `param` · Перечисление `CPUParticles3D.Parameter`

Возвращает [Curve](type-Curve.md) параметра, указанного в `Parameter`.

<a id="entry-6ff25dd0d8b87b"></a>

### `get_param_max(param: int) → float`

[cpu_particles_3d.cpp, строка 322](../source/scene/778bdd2be9e698.html#f43)

Модификаторы `const`

Аргумент `param` · Перечисление `CPUParticles3D.Parameter`

Возвращает максимальный диапазон значений для заданного параметра.

<a id="entry-1052df004cce9a"></a>

### `get_param_min(param: int) → float`

[cpu_particles_3d.cpp, строка 305](../source/scene/778bdd2be9e698.html#f41)

Модификаторы `const`

Аргумент `param` · Перечисление `CPUParticles3D.Parameter`

Возвращает минимальный диапазон значений для заданного параметра.

<a id="entry-3762215e960c7f"></a>

### `get_particle_flag(particle_flag: int) → bool`

[cpu_particles_3d.cpp, строка 422](../source/scene/778bdd2be9e698.html#f54)

Модификаторы `const`

Аргумент `particle_flag` · Перечисление `CPUParticles3D.ParticleFlags`

Возвращает включенное состояние заданного флага частицы.

<a id="entry-711890e9cdde46"></a>

### `request_particles_process(process_time: float, process_time_residual: float = 0.0) → void`

[cpu_particles_3d.cpp, строка 590](../source/scene/778bdd2be9e698.html#f92)

Запрашивает у частиц дополнительное время обработки в течение одного кадра.
`process_time` определяет время обработки частиц при включенном излучении. `process_time_residual` определяет время обработки частиц при выключенном излучении для моделирования. В сочетании с `speed_scale`, установленным на `0.0`, это полезно для возможности поиска временной шкалы системы частиц.

<a id="entry-a16f2252db841a"></a>

### `restart(keep_seed: bool = false) → void`

[cpu_particles_3d.cpp, строка 248](../source/scene/778bdd2be9e698.html#f33)

Перезапускает излучатель частиц.
Если `keep_seed` равен `true`, текущее случайное семя будет сохранено. Полезно для поиска и воспроизведения.

<a id="entry-61731c24bf204b"></a>

### `set_param_curve(param: int, curve: Curve) → void`

[cpu_particles_3d.cpp, строка 337](../source/scene/778bdd2be9e698.html#f45)

Аргумент `param` · Перечисление `CPUParticles3D.Parameter`

Устанавливает [Curve](type-Curve.md) параметра, указанного в `Parameter`. Должен быть единицей [Curve](type-Curve.md).

<a id="entry-e92ef666864051"></a>

### `set_param_max(param: int, value: float) → void`

[cpu_particles_3d.cpp, строка 311](../source/scene/778bdd2be9e698.html#f42)

Аргумент `param` · Перечисление `CPUParticles3D.Parameter`

Устанавливает максимальное значение для данного параметра.

<a id="entry-806ff1919214b5"></a>

### `set_param_min(param: int, value: float) → void`

[cpu_particles_3d.cpp, строка 294](../source/scene/778bdd2be9e698.html#f40)

Аргумент `param` · Перечисление `CPUParticles3D.Parameter`

Устанавливает минимальное значение для данного параметра.

<a id="entry-56df659198236d"></a>

### `set_particle_flag(particle_flag: int, enable: bool) → void`

[cpu_particles_3d.cpp, строка 414](../source/scene/778bdd2be9e698.html#f53)

Аргумент `particle_flag` · Перечисление `CPUParticles3D.ParticleFlags`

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

Максимальный угол.

<a id="entry-36a166af465bd6"></a>

### `angle_min`

Тип `float` · Запись `set_param_min` · Чтение `get_param_min` · По умолчанию `0.0`

Минимальный угол.

<a id="entry-459f721625b2e3"></a>

### `angular_velocity_curve`

Тип `Curve` · Запись `set_param_curve` · Чтение `get_param_curve`

Угловая скорость каждой частицы (скорость вращения) будет изменяться вдоль этой [Curve](type-Curve.md) в течение ее жизни. Должна быть единицей [Curve](type-Curve.md).

<a id="entry-86cb8f81175309"></a>

### `angular_velocity_max`

Тип `float` · Запись `set_param_max` · Чтение `get_param_max` · По умолчанию `0.0`

Максимальная начальная угловая скорость (ск. вращения), приложенная к каждой частице в *градусах* в секунду.

<a id="entry-21f992e2190164"></a>

### `angular_velocity_min`

Тип `float` · Запись `set_param_min` · Чтение `get_param_min` · По умолчанию `0.0`

Минимальная начальная угловая скорость (ск. вращения), приложенная к каждой частице в *градусах* в секунду.

<a id="entry-366f71984e595d"></a>

### `anim_offset_curve`

Тип `Curve` · Запись `set_param_curve` · Чтение `get_param_curve`

Смещение анимации каждой частицы будет меняться вдоль этой [Curve](type-Curve.md). Должно быть единицей [Curve](type-Curve.md).

<a id="entry-eb48598e36de54"></a>

### `anim_offset_max`

Тип `float` · Запись `set_param_max` · Чтение `get_param_max` · По умолчанию `0.0`

Максимальное смещение анимации.

<a id="entry-897ec4bfbd4ee1"></a>

### `anim_offset_min`

Тип `float` · Запись `set_param_min` · Чтение `get_param_min` · По умолчанию `0.0`

Минимальное смещение анимации.

<a id="entry-cd8343c42a4a95"></a>

### `anim_speed_curve`

Тип `Curve` · Запись `set_param_curve` · Чтение `get_param_curve`

Скорость анимации каждой частицы будет меняться вдоль этой [Кривой]. Должна быть единицей [Кривой].

<a id="entry-8fb61080490432"></a>

### `anim_speed_max`

Тип `float` · Запись `set_param_max` · Чтение `get_param_max` · По умолчанию `0.0`

Максимальная скорость анимации частиц.

<a id="entry-c7bf4f96e4b65c"></a>

### `anim_speed_min`

Тип `float` · Запись `set_param_min` · Чтение `get_param_min` · По умолчанию `0.0`

Минимальная скорость анимации частиц.

<a id="entry-da950eb218d3eb"></a>

### `color`

Тип `Color` · Запись `set_color` · Чтение `get_color` · По умолчанию `Color(1, 1, 1, 1)` · keywords `colour`

Начальный цвет каждой частицы.
**Примечание:** `color` умножает цвета вершин сетки частиц. Чтобы иметь видимый эффект на [BaseMaterial3D](type-BaseMaterial3D.md), `BaseMaterial3D.vertex_color_use_as_albedo` *должен* быть `true`. Для [ShaderMaterial](type-ShaderMaterial.md) `ALBEDO *= COLOR.rgb;` должен быть вставлен в функцию шейдера `fragment()`. В противном случае `color` не будет иметь видимого эффекта.

<a id="entry-ac227eb7ccf544"></a>

### `color_initial_ramp`

Тип `Gradient` · Запись `set_color_initial_ramp` · Чтение `get_color_initial_ramp`

Начальный цвет каждой частицы будет меняться вдоль этого [Gradient](type-Gradient.md) (умноженного на `color`).
**Примечание:** `color_initial_ramp` умножает цвета вершин сетки частиц. Чтобы иметь видимый эффект на [BaseMaterial3D](type-BaseMaterial3D.md), `BaseMaterial3D.vertex_color_use_as_albedo` *должен* быть `true`. Для [ShaderMaterial](type-ShaderMaterial.md) `ALBEDO *= COLOR.rgb;` должен быть вставлен в функцию шейдера `fragment()`. В противном случае `color_initial_ramp` не будет иметь видимого эффекта.

<a id="entry-0fd212282a394e"></a>

### `color_ramp`

Тип `Gradient` · Запись `set_color_ramp` · Чтение `get_color_ramp`

Цвет каждой частицы будет меняться по этому [Gradient](type-Gradient.md) в течение ее жизни (умножается на `color`).
**Примечание:** `color_ramp` умножает цвета вершин сетки частицы. Чтобы иметь видимый эффект на [BaseMaterial3D](type-BaseMaterial3D.md), `BaseMaterial3D.vertex_color_use_as_albedo` *должен* быть `true`. Для [ShaderMaterial](type-ShaderMaterial.md) `ALBEDO *= COLOR.rgb;` должен быть вставлен в функцию шейдера `fragment()`. В противном случае `color_ramp` не будет иметь видимого эффекта.

<a id="entry-028bb5816c3af4"></a>

### `damping_curve`

Тип `Curve` · Запись `set_param_curve` · Чтение `get_param_curve`

Затухание будет меняться вдоль этой [Curve](type-Curve.md). Должно быть единицей [Curve](type-Curve.md).

<a id="entry-77bc2e2a08f585"></a>

### `damping_max`

Тип `float` · Запись `set_param_max` · Чтение `get_param_max` · По умолчанию `0.0`

Максимальное демпфирование.

<a id="entry-f28ee9b12f5176"></a>

### `damping_min`

Тип `float` · Запись `set_param_min` · Чтение `get_param_min` · По умолчанию `0.0`

Минимальное затухание.

<a id="entry-f77d472db447e9"></a>

### `direction`

Тип `Vector3` · Запись `set_direction` · Чтение `get_direction` · По умолчанию `Vector3(1, 0, 0)`

Единичный вектор, задающий направление испускания частиц.

<a id="entry-8c9bd0680afcc1"></a>

### `draw_order`

Тип `int` · Запись `set_draw_order` · Чтение `get_draw_order` · Перечисление `CPUParticles3D.DrawOrder` · По умолчанию `0`

Порядок отрисовки частиц.

<a id="entry-39f5becb403d38"></a>

### `emission_box_extents`

Тип `Vector3` · Запись `set_emission_box_extents` · Чтение `get_emission_box_extents`

Размеры прямоугольника, если `emission_shape` установлен в `EMISSION_SHAPE_BOX`.

<a id="entry-7999be01426282"></a>

### `emission_colors`

Тип `PackedColorArray` · Запись `set_emission_colors` · Чтение `get_emission_colors` · По умолчанию `PackedColorArray()`

Устанавливает [Цвет]-а для модуляции частиц при использовании `EMISSION_SHAPE_POINTS` или `EMISSION_SHAPE_DIRECTED_POINTS`.
**Примечание:** `emission_colors` умножает цвета вершин сетки частиц. Чтобы иметь видимый эффект на [BaseMaterial3D](type-BaseMaterial3D.md), `BaseMaterial3D.vertex_color_use_as_albedo` *должен* быть `true`. Для [ShaderMaterial](type-ShaderMaterial.md) `ALBEDO *= COLOR.rgb;` должен быть вставлен в функцию шейдера `fragment()`. В противном случае `emission_colors` не будет иметь видимого эффекта.

<a id="entry-be5fbe107084bb"></a>

### `emission_normals`

Тип `PackedVector3Array` · Запись `set_emission_normals` · Чтение `get_emission_normals`

Задает направление, в котором будут испускаться частицы при использовании `EMISSION_SHAPE_DIRECTED_POINTS`.

<a id="entry-dc28db44a7d8fe"></a>

### `emission_points`

Тип `PackedVector3Array` · Запись `set_emission_points` · Чтение `get_emission_points`

Устанавливает начальные позиции для создания частиц при использовании `EMISSION_SHAPE_POINTS` или `EMISSION_SHAPE_DIRECTED_POINTS`.

<a id="entry-c212d9bebb37ad"></a>

### `emission_ring_axis`

Тип `Vector3` · Запись `set_emission_ring_axis` · Чтение `get_emission_ring_axis`

Ось кольца при использовании излучателя `EMISSION_SHAPE_RING`.

<a id="entry-58f661bb412431"></a>

### `emission_ring_cone_angle`

Тип `float` · Запись `set_emission_ring_cone_angle` · Чтение `get_emission_ring_cone_angle`

Угол конуса при использовании эмиттера `EMISSION_SHAPE_RING`. Угол по умолчанию 90 градусов приводит к кольцу, а угол 0 градусов приводит к конусу. Промежуточные значения приведут к кольцу, где один конец больше другого.
**Примечание:** В зависимости от `emission_ring_height` угол может быть зафиксирован, если конец кольца достигнут, чтобы сформировать идеальный конус.

<a id="entry-4e784d8c1a844a"></a>

### `emission_ring_height`

Тип `float` · Запись `set_emission_ring_height` · Чтение `get_emission_ring_height`

Высота кольца при использовании излучателя `EMISSION_SHAPE_RING`.

<a id="entry-f52b7d3ee27467"></a>

### `emission_ring_inner_radius`

Тип `float` · Запись `set_emission_ring_inner_radius` · Чтение `get_emission_ring_inner_radius`

Внутренний радиус кольца при использовании излучателя `EMISSION_SHAPE_RING`.

<a id="entry-5fcf82090da8b5"></a>

### `emission_ring_radius`

Тип `float` · Запись `set_emission_ring_radius` · Чтение `get_emission_ring_radius`

Радиус кольца при использовании излучателя `EMISSION_SHAPE_RING`.

<a id="entry-3373dca91ab48a"></a>

### `emission_shape`

Тип `int` · Запись `set_emission_shape` · Чтение `get_emission_shape` · Перечисление `CPUParticles3D.EmissionShape` · По умолчанию `0`

Внутри этой области будут испускаться частицы.

<a id="entry-953ae9d9a6e6e6"></a>

### `emission_sphere_radius`

Тип `float` · Запись `set_emission_sphere_radius` · Чтение `get_emission_sphere_radius`

Радиус сферы, если `EmissionShape` установлен на `EMISSION_SHAPE_SPHERE`.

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

Частота кадров системы частиц зафиксирована на значении. Например, изменение значения на 2 заставит частицы рендериться со скоростью 2 кадра в секунду. Обратите внимание, что это не замедляет саму систему частиц.

<a id="entry-7746f507f128be"></a>

### `flatness`

Тип `float` · Запись `set_flatness` · Чтение `get_flatness` · По умолчанию `0.0`

Величина `spread` в плоскости Y/Z. Значение `1` ограничивает частицы плоскостью X/Z.

<a id="entry-d5d286ac7dc927"></a>

### `fract_delta`

Тип `bool` · Запись `set_fractional_delta` · Чтение `get_fractional_delta` · По умолчанию `true`

Если `true`, то выполняется дробный расчет дельты, который обеспечивает более плавный эффект отображения частиц.

<a id="entry-7827a522f9fe40"></a>

### `gravity`

Тип `Vector3` · Запись `set_gravity` · Чтение `get_gravity` · По умолчанию `Vector3(0, -9.8, 0)`

Гравитация действует на каждую частицу.

<a id="entry-19eb781bde31c3"></a>

### `hue_variation_curve`

Тип `Curve` · Запись `set_param_curve` · Чтение `get_param_curve`

Оттенок каждой частицы будет меняться вдоль этой [Curve](type-Curve.md). Должна быть единица [Curve](type-Curve.md).

<a id="entry-654db892d6e3b6"></a>

### `hue_variation_max`

Тип `float` · Запись `set_param_max` · Чтение `get_param_max` · По умолчанию `0.0`

Макс. вариативность оттенков.

<a id="entry-94790556ebb3a1"></a>

### `hue_variation_min`

Тип `float` · Запись `set_param_min` · Чтение `get_param_min` · По умолчанию `0.0`

Мин. вариативность оттенков.

<a id="entry-3f75310989e022"></a>

### `initial_velocity_max`

Тип `float` · Запись `set_param_max` · Чтение `get_param_max` · По умолчанию `0.0`

Максимальное значение начальной скорости.

<a id="entry-e688e4a1cce692"></a>

### `initial_velocity_min`

Тип `float` · Запись `set_param_min` · Чтение `get_param_min` · По умолчанию `0.0`

Минимальное значение начальной скорости.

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

Макс. линейное ускорение.

<a id="entry-251cc7de144913"></a>

### `linear_accel_min`

Тип `float` · Запись `set_param_min` · Чтение `get_param_min` · По умолчанию `0.0`

Мин. линейное ускорение.

<a id="entry-dd532f570863b8"></a>

### `local_coords`

Тип `bool` · Запись `set_use_local_coordinates` · Чтение `get_use_local_coordinates` · По умолчанию `false`

Если `true`, частицы используют координатное пространство родительского узла (известное как локальные координаты). Это заставит частицы двигаться и вращаться вдоль узла [CPUParticles3D](type-CPUParticles3D.md) (и его родителей) при его перемещении или повороте. Если `false`, частицы используют глобальные координаты; они не будут двигаться или вращаться вдоль узла [CPUParticles3D](type-CPUParticles3D.md) (и его родителей) при его перемещении или повороте.

<a id="entry-426ea8fa0121bd"></a>

### `mesh`

Тип `Mesh` · Запись `set_mesh` · Чтение `get_mesh`

[Mesh](type-Mesh.md) используется для каждой частицы. Если `null`, частицы будут сферами.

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

Тип `float` · Запись `set_param_max` · Чтение `get_param_max`

Макс. орбитальная скорость.

<a id="entry-5bb5e14b353c3c"></a>

### `orbit_velocity_min`

Тип `float` · Запись `set_param_min` · Чтение `get_param_min`

Мин. орбитальная скорость.

<a id="entry-7c54b2f789fc43"></a>

### `particle_flag_align_y`

Тип `bool` · Запись `set_particle_flag` · Чтение `get_particle_flag` · По умолчанию `false`

Совместите ось Y частицы с направлением ее скорости.

<a id="entry-dfa5a702872623"></a>

### `particle_flag_disable_z`

Тип `bool` · Запись `set_particle_flag` · Чтение `get_particle_flag` · По умолчанию `false`

Если `true`, частицы не будут двигаться по оси Z.

<a id="entry-7f1d6da0cf440b"></a>

### `particle_flag_rotate_y`

Тип `bool` · Запись `set_particle_flag` · Чтение `get_particle_flag` · По умолчанию `false`

Если `true`, частицы вращаются вокруг оси Y на `angle_min`.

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

Макс. радиальное ускорение.

<a id="entry-4e124ff206a9f2"></a>

### `radial_accel_min`

Тип `float` · Запись `set_param_min` · Чтение `get_param_min` · По умолчанию `0.0`

Мин. радиальное ускорение.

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

Макс. масштаб.

<a id="entry-2a1dbcc90a1791"></a>

### `scale_amount_min`

Тип `float` · Запись `set_param_min` · Чтение `get_param_min` · По умолчанию `1.0`

Миним. масштаб.

<a id="entry-bad88bae69b171"></a>

### `scale_curve_x`

Тип `Curve` · Запись `set_scale_curve_x` · Чтение `get_scale_curve_x`

Кривая шкалы на протяжении жизни по оси x.

<a id="entry-6d7963c11d41f4"></a>

### `scale_curve_y`

Тип `Curve` · Запись `set_scale_curve_y` · Чтение `get_scale_curve_y`

Кривая шкалы на протяжении жизни по оси y.

<a id="entry-2dd1db592693c7"></a>

### `scale_curve_z`

Тип `Curve` · Запись `set_scale_curve_z` · Чтение `get_scale_curve_z`

Кривая шкалы на протяжении жизни по оси z.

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

Если задано значение `true`, можно указать три различные кривые шкалы, по одной на каждую ось шкалы.

<a id="entry-edbda2a7cec231"></a>

### `spread`

Тип `float` · Запись `set_spread` · Чтение `get_spread` · По умолчанию `45.0`

Начальный диапазон направления каждой частицы составляет от `+spread` до `-spread` градусов. Применяется к плоскостям X/Z и Y/Z.

<a id="entry-f3f4f43a97dd2b"></a>

### `tangential_accel_curve`

Тип `Curve` · Запись `set_param_curve` · Чтение `get_param_curve`

Тангенциальное ускорение каждой частицы будет меняться вдоль этой [Curve](type-Curve.md). Должно быть единицей [Curve](type-Curve.md).

<a id="entry-4b92628a729727"></a>

### `tangential_accel_max`

Тип `float` · Запись `set_param_max` · Чтение `get_param_max` · По умолчанию `0.0`

Макс. касательное ускорение.

<a id="entry-26d6d0ac7eb451"></a>

### `tangential_accel_min`

Тип `float` · Запись `set_param_min` · Чтение `get_param_min` · По умолчанию `0.0`

Мин. касательное ускорение.

<a id="entry-b4b8a1c13905d4"></a>

### `use_fixed_seed`

Тип `bool` · Запись `set_use_fixed_seed` · Чтение `get_use_fixed_seed` · По умолчанию `false`

Если `true`, частицы будут использовать одно и то же семя для каждой симуляции, используя семя, определенное в `seed`. Это полезно в ситуациях, когда визуальный результат должен быть согласованным между повторами, например, при использовании режима Movie Maker.

<a id="entry-737a41250b0fbc"></a>

### `visibility_aabb`

Тип `AABB` · Запись `set_visibility_aabb` · Чтение `get_visibility_aabb` · По умолчанию `AABB(0, 0, 0, 0, 0, 0)`

[AABB](type-AABB.md), который определяет область узла, которая должна быть видна на экране, чтобы система частиц была активной.
Увеличьте поле, если частицы внезапно появляются/исчезают, когда узел входит/выходит из экрана. [AABB](type-AABB.md) можно увеличить с помощью кода или с помощью инструмента редактора **Particles → Generate AABB[**.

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

<a id="entry-b841c0a2e01b43"></a>

### `DRAW_ORDER_VIEW_DEPTH`

Значение `2` · Перечисление `DrawOrder`

Частицы рисуются в порядке глубины.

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

Используйте с `set_particle_flag` для установки `particle_flag_rotate_y`.

<a id="entry-a752acc864f4dd"></a>

### `PARTICLE_FLAG_DISABLE_Z`

Значение `2` · Перечисление `ParticleFlags`

Используйте с `set_particle_flag` для установки `particle_flag_disable_z`.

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

Частицы будут испускаться в объеме сферы.

<a id="entry-b1c5cf1d42edc7"></a>

### `EMISSION_SHAPE_SPHERE_SURFACE`

Значение `2` · Перечисление `EmissionShape`

Частицы будут испускаться на поверхность сферы.

<a id="entry-a30b110cacc82b"></a>

### `EMISSION_SHAPE_BOX`

Значение `3` · Перечисление `EmissionShape`

Частицы будут испускаться в объеме коробки.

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

Частицы будут выбрасываться в кольцо или цилиндр.

<a id="entry-b9d2c322590c80"></a>

### `EMISSION_SHAPE_MAX`

Значение `7` · Перечисление `EmissionShape`

Представляет размер перечисления `EmissionShape`.

## Дополнительные методы в дампе Windows

<a id="entry-24e321066e6eff"></a>

### `set_emitting(emitting: bool) → void`

[cpu_particles_3d.cpp, строка 51](../source/scene/778bdd2be9e698.html#f1)

Записывает значение свойства `emitting`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-3deeb580ccdc6b"></a>

### `set_amount(amount: int) → void`

[cpu_particles_3d.cpp, строка 75](../source/scene/778bdd2be9e698.html#f3)

Записывает значение свойства `amount`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-9cc6ed176e1b3c"></a>

### `set_lifetime(secs: float) → void`

[cpu_particles_3d.cpp, строка 95](../source/scene/778bdd2be9e698.html#f4)

Записывает значение свойства `lifetime`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-baa16054201a25"></a>

### `set_one_shot(enable: bool) → void`

[cpu_particles_3d.cpp, строка 100](../source/scene/778bdd2be9e698.html#f5)

Записывает значение свойства `one_shot`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-b3508b406b6361"></a>

### `set_pre_process_time(secs: float) → void`

[cpu_particles_3d.cpp, строка 104](../source/scene/778bdd2be9e698.html#f6)

Записывает значение свойства `preprocess`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-47c969862ef1d7"></a>

### `set_explosiveness_ratio(ratio: float) → void`

[cpu_particles_3d.cpp, строка 108](../source/scene/778bdd2be9e698.html#f7)

Записывает значение свойства `explosiveness`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-fc72e98293f36d"></a>

### `set_randomness_ratio(ratio: float) → void`

[cpu_particles_3d.cpp, строка 112](../source/scene/778bdd2be9e698.html#f8)

Записывает значение свойства `randomness`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-cdb0c51fcf702b"></a>

### `set_visibility_aabb(aabb: AABB) → void`

[cpu_particles_3d.cpp, строка 116](../source/scene/778bdd2be9e698.html#f9)

Записывает значение свойства `visibility_aabb`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-0f4c14045ce3a8"></a>

### `set_lifetime_randomness(random: float) → void`

[cpu_particles_3d.cpp, строка 122](../source/scene/778bdd2be9e698.html#f10)

Записывает значение свойства `lifetime_randomness`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-8cf280adcc732d"></a>

### `set_use_local_coordinates(enable: bool) → void`

[cpu_particles_3d.cpp, строка 126](../source/scene/778bdd2be9e698.html#f11)

Записывает значение свойства `local_coords`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-27301cf5e65be5"></a>

### `set_fixed_fps(fps: int) → void`

[cpu_particles_3d.cpp, строка 202](../source/scene/778bdd2be9e698.html#f28)

Записывает значение свойства `fixed_fps`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-132e64b1f8411e"></a>

### `set_fractional_delta(enable: bool) → void`

[cpu_particles_3d.cpp, строка 210](../source/scene/778bdd2be9e698.html#f30)

Записывает значение свойства `fract_delta`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-abc00b26cef40e"></a>

### `set_speed_scale(scale: float) → void`

[cpu_particles_3d.cpp, строка 130](../source/scene/778bdd2be9e698.html#f12)

Записывает значение свойства `speed_scale`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-c24ba5b9b53576"></a>

### `is_emitting() → bool`

[cpu_particles_3d.cpp, строка 134](../source/scene/778bdd2be9e698.html#f13)

Возвращает значение свойства `emitting`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-8144e282092fce"></a>

### `get_amount() → int`

[cpu_particles_3d.cpp, строка 138](../source/scene/778bdd2be9e698.html#f14)

Возвращает значение свойства `amount`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-b57e37d1013303"></a>

### `get_lifetime() → float`

[cpu_particles_3d.cpp, строка 142](../source/scene/778bdd2be9e698.html#f15)

Возвращает значение свойства `lifetime`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-94323b37171e7b"></a>

### `get_one_shot() → bool`

[cpu_particles_3d.cpp, строка 146](../source/scene/778bdd2be9e698.html#f16)

Возвращает значение свойства `one_shot`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-89464699aebd98"></a>

### `get_pre_process_time() → float`

[cpu_particles_3d.cpp, строка 150](../source/scene/778bdd2be9e698.html#f17)

Возвращает значение свойства `preprocess`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-b9dfc84af6f3ec"></a>

### `get_explosiveness_ratio() → float`

[cpu_particles_3d.cpp, строка 154](../source/scene/778bdd2be9e698.html#f18)

Возвращает значение свойства `explosiveness`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-7732bddcd0e21a"></a>

### `get_randomness_ratio() → float`

[cpu_particles_3d.cpp, строка 158](../source/scene/778bdd2be9e698.html#f19)

Возвращает значение свойства `randomness`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-dd40125c795010"></a>

### `get_visibility_aabb() → AABB`

[cpu_particles_3d.cpp, строка 162](../source/scene/778bdd2be9e698.html#f20)

Возвращает значение свойства `visibility_aabb`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-16f4cdb9a465e8"></a>

### `get_lifetime_randomness() → float`

[cpu_particles_3d.cpp, строка 166](../source/scene/778bdd2be9e698.html#f21)

Возвращает значение свойства `lifetime_randomness`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-904254e0bcf8f8"></a>

### `get_use_local_coordinates() → bool`

[cpu_particles_3d.cpp, строка 170](../source/scene/778bdd2be9e698.html#f22)

Возвращает значение свойства `local_coords`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-80a8bc8745d5ac"></a>

### `get_fixed_fps() → int`

[cpu_particles_3d.cpp, строка 206](../source/scene/778bdd2be9e698.html#f29)

Возвращает значение свойства `fixed_fps`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-24e121372fad76"></a>

### `get_fractional_delta() → bool`

[cpu_particles_3d.cpp, строка 214](../source/scene/778bdd2be9e698.html#f31)

Возвращает значение свойства `fract_delta`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-85cecab657a7ef"></a>

### `get_speed_scale() → float`

[cpu_particles_3d.cpp, строка 174](../source/scene/778bdd2be9e698.html#f23)

Возвращает значение свойства `speed_scale`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-602ede387efba3"></a>

### `set_draw_order(order: enum::CPUParticles3D.DrawOrder) → void`

[cpu_particles_3d.cpp, строка 178](../source/scene/778bdd2be9e698.html#f24)

Записывает значение свойства `draw_order`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-762538063ce8fe"></a>

### `get_draw_order() → enum::CPUParticles3D.DrawOrder`

[cpu_particles_3d.cpp, строка 183](../source/scene/778bdd2be9e698.html#f25)

Возвращает значение свойства `draw_order`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-49f615b6512693"></a>

### `set_mesh(mesh: Mesh) → void`

[cpu_particles_3d.cpp, строка 187](../source/scene/778bdd2be9e698.html#f26)

Записывает значение свойства `mesh`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-f0865df0416333"></a>

### `get_mesh() → Mesh`

[cpu_particles_3d.cpp, строка 198](../source/scene/778bdd2be9e698.html#f27)

Возвращает значение свойства `mesh`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-53dbe34b088536"></a>

### `set_use_fixed_seed(use_fixed_seed: bool) → void`

[cpu_particles_3d.cpp, строка 570](../source/scene/778bdd2be9e698.html#f88)

Записывает значение свойства `use_fixed_seed`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-faaacbec590146"></a>

### `get_use_fixed_seed() → bool`

[cpu_particles_3d.cpp, строка 578](../source/scene/778bdd2be9e698.html#f89)

Возвращает значение свойства `use_fixed_seed`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-efe7e8eddfba90"></a>

### `set_seed(seed: int) → void`

[cpu_particles_3d.cpp, строка 582](../source/scene/778bdd2be9e698.html#f90)

Записывает значение свойства `seed`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-32aff93e1394d8"></a>

### `get_seed() → int`

[cpu_particles_3d.cpp, строка 586](../source/scene/778bdd2be9e698.html#f91)

Возвращает значение свойства `seed`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-67bfb6877d6b92"></a>

### `set_direction(direction: Vector3) → void`

[cpu_particles_3d.cpp, строка 270](../source/scene/778bdd2be9e698.html#f34)

Записывает значение свойства `direction`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-dfcf2a86bbce7e"></a>

### `get_direction() → Vector3`

[cpu_particles_3d.cpp, строка 274](../source/scene/778bdd2be9e698.html#f35)

Возвращает значение свойства `direction`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-2c4c052037e8ee"></a>

### `set_spread(degrees: float) → void`

[cpu_particles_3d.cpp, строка 278](../source/scene/778bdd2be9e698.html#f36)

Записывает значение свойства `spread`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-3c62e6489a7a1e"></a>

### `get_spread() → float`

[cpu_particles_3d.cpp, строка 282](../source/scene/778bdd2be9e698.html#f37)

Возвращает значение свойства `spread`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-58b1d3521372a9"></a>

### `set_flatness(amount: float) → void`

[cpu_particles_3d.cpp, строка 286](../source/scene/778bdd2be9e698.html#f38)

Записывает значение свойства `flatness`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-4096bc3ca9e870"></a>

### `get_flatness() → float`

[cpu_particles_3d.cpp, строка 290](../source/scene/778bdd2be9e698.html#f39)

Возвращает значение свойства `flatness`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-5852d14330e554"></a>

### `set_color(color: Color) → void`

[cpu_particles_3d.cpp, строка 390](../source/scene/778bdd2be9e698.html#f47)

Записывает значение свойства `color`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-465d04b33bcdb0"></a>

### `get_color() → Color`

[cpu_particles_3d.cpp, строка 394](../source/scene/778bdd2be9e698.html#f48)

Возвращает значение свойства `color`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-63495165bd49e1"></a>

### `set_color_ramp(ramp: Gradient) → void`

[cpu_particles_3d.cpp, строка 398](../source/scene/778bdd2be9e698.html#f49)

Записывает значение свойства `color_ramp`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-ea14cafc2e8f0b"></a>

### `get_color_ramp() → Gradient`

[cpu_particles_3d.cpp, строка 402](../source/scene/778bdd2be9e698.html#f50)

Возвращает значение свойства `color_ramp`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-072a68172848ce"></a>

### `set_color_initial_ramp(ramp: Gradient) → void`

[cpu_particles_3d.cpp, строка 406](../source/scene/778bdd2be9e698.html#f51)

Записывает значение свойства `color_initial_ramp`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-d1b0e0cbab3521"></a>

### `get_color_initial_ramp() → Gradient`

[cpu_particles_3d.cpp, строка 410](../source/scene/778bdd2be9e698.html#f52)

Возвращает значение свойства `color_initial_ramp`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-0688a83d5b8af6"></a>

### `set_emission_shape(shape: enum::CPUParticles3D.EmissionShape) → void`

[cpu_particles_3d.cpp, строка 427](../source/scene/778bdd2be9e698.html#f55)

Записывает значение свойства `emission_shape`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-900f9b6ea46d0a"></a>

### `get_emission_shape() → enum::CPUParticles3D.EmissionShape`

[cpu_particles_3d.cpp, строка 537](../source/scene/778bdd2be9e698.html#f80)

Возвращает значение свойства `emission_shape`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-4cfc87612f8c62"></a>

### `set_emission_sphere_radius(radius: float) → void`

[cpu_particles_3d.cpp, строка 433](../source/scene/778bdd2be9e698.html#f56)

Записывает значение свойства `emission_sphere_radius`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-6837e5efdaf9b2"></a>

### `get_emission_sphere_radius() → float`

[cpu_particles_3d.cpp, строка 497](../source/scene/778bdd2be9e698.html#f70)

Возвращает значение свойства `emission_sphere_radius`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-e57dc40529f5e6"></a>

### `set_emission_box_extents(extents: Vector3) → void`

[cpu_particles_3d.cpp, строка 438](../source/scene/778bdd2be9e698.html#f57)

Записывает значение свойства `emission_box_extents`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-31bae47f47aec3"></a>

### `get_emission_box_extents() → Vector3`

[cpu_particles_3d.cpp, строка 501](../source/scene/778bdd2be9e698.html#f71)

Возвращает значение свойства `emission_box_extents`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-da223c81e0ac0c"></a>

### `set_emission_points(array: PackedVector3Array) → void`

[cpu_particles_3d.cpp, строка 443](../source/scene/778bdd2be9e698.html#f58)

Записывает значение свойства `emission_points`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-7b63089badb705"></a>

### `get_emission_points() → PackedVector3Array`

[cpu_particles_3d.cpp, строка 505](../source/scene/778bdd2be9e698.html#f72)

Возвращает значение свойства `emission_points`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-11b3a69b27afcc"></a>

### `set_emission_normals(array: PackedVector3Array) → void`

[cpu_particles_3d.cpp, строка 447](../source/scene/778bdd2be9e698.html#f59)

Записывает значение свойства `emission_normals`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-6099851d250a9f"></a>

### `get_emission_normals() → PackedVector3Array`

[cpu_particles_3d.cpp, строка 509](../source/scene/778bdd2be9e698.html#f73)

Возвращает значение свойства `emission_normals`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-b735770b2160f2"></a>

### `set_emission_colors(array: PackedColorArray) → void`

[cpu_particles_3d.cpp, строка 451](../source/scene/778bdd2be9e698.html#f60)

Записывает значение свойства `emission_colors`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-e16e90456267a3"></a>

### `get_emission_colors() → PackedColorArray`

[cpu_particles_3d.cpp, строка 513](../source/scene/778bdd2be9e698.html#f74)

Возвращает значение свойства `emission_colors`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-8013db6c4117c3"></a>

### `set_emission_ring_axis(axis: Vector3) → void`

[cpu_particles_3d.cpp, строка 455](../source/scene/778bdd2be9e698.html#f61)

Записывает значение свойства `emission_ring_axis`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-1eb75bf0fba348"></a>

### `get_emission_ring_axis() → Vector3`

[cpu_particles_3d.cpp, строка 517](../source/scene/778bdd2be9e698.html#f75)

Возвращает значение свойства `emission_ring_axis`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-bd0297999c768f"></a>

### `set_emission_ring_height(height: float) → void`

[cpu_particles_3d.cpp, строка 460](../source/scene/778bdd2be9e698.html#f62)

Записывает значение свойства `emission_ring_height`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-4e747ea750f5ba"></a>

### `get_emission_ring_height() → float`

[cpu_particles_3d.cpp, строка 521](../source/scene/778bdd2be9e698.html#f76)

Возвращает значение свойства `emission_ring_height`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-ec5b3ba904b2dd"></a>

### `set_emission_ring_radius(radius: float) → void`

[cpu_particles_3d.cpp, строка 465](../source/scene/778bdd2be9e698.html#f63)

Записывает значение свойства `emission_ring_radius`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-664eb1fdfba05a"></a>

### `get_emission_ring_radius() → float`

[cpu_particles_3d.cpp, строка 525](../source/scene/778bdd2be9e698.html#f77)

Возвращает значение свойства `emission_ring_radius`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-f8818e151360df"></a>

### `set_emission_ring_inner_radius(inner_radius: float) → void`

[cpu_particles_3d.cpp, строка 470](../source/scene/778bdd2be9e698.html#f64)

Записывает значение свойства `emission_ring_inner_radius`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-f59329ddc467d3"></a>

### `get_emission_ring_inner_radius() → float`

[cpu_particles_3d.cpp, строка 529](../source/scene/778bdd2be9e698.html#f78)

Возвращает значение свойства `emission_ring_inner_radius`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-e1804412433c15"></a>

### `set_emission_ring_cone_angle(cone_angle: float) → void`

[cpu_particles_3d.cpp, строка 475](../source/scene/778bdd2be9e698.html#f65)

Записывает значение свойства `emission_ring_cone_angle`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-049ab32e4aa20c"></a>

### `get_emission_ring_cone_angle() → float`

[cpu_particles_3d.cpp, строка 533](../source/scene/778bdd2be9e698.html#f79)

Возвращает значение свойства `emission_ring_cone_angle`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-a793c60c8d7c2c"></a>

### `get_gravity() → Vector3`

[cpu_particles_3d.cpp, строка 545](../source/scene/778bdd2be9e698.html#f82)

Возвращает значение свойства `gravity`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-4b60dc9516075c"></a>

### `set_gravity(accel_vec: Vector3) → void`

[cpu_particles_3d.cpp, строка 541](../source/scene/778bdd2be9e698.html#f81)

Записывает значение свойства `gravity`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-adc7fdbdc58ed6"></a>

### `get_split_scale() → bool`

[cpu_particles_3d.cpp, строка 561](../source/scene/778bdd2be9e698.html#f86)

Возвращает значение свойства `split_scale`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-e2df7d2d833a1d"></a>

### `set_split_scale(split_scale: bool) → void`

[cpu_particles_3d.cpp, строка 492](../source/scene/778bdd2be9e698.html#f69)

Записывает значение свойства `split_scale`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-c6272aeac607e5"></a>

### `get_scale_curve_x() → Curve`

[cpu_particles_3d.cpp, строка 549](../source/scene/778bdd2be9e698.html#f83)

Возвращает значение свойства `scale_curve_x`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-a2063a1ba017a2"></a>

### `set_scale_curve_x(scale_curve: Curve) → void`

[cpu_particles_3d.cpp, строка 480](../source/scene/778bdd2be9e698.html#f66)

Записывает значение свойства `scale_curve_x`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-98352e756ed038"></a>

### `get_scale_curve_y() → Curve`

[cpu_particles_3d.cpp, строка 553](../source/scene/778bdd2be9e698.html#f84)

Возвращает значение свойства `scale_curve_y`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-11ecf87d7c5ad1"></a>

### `set_scale_curve_y(scale_curve: Curve) → void`

[cpu_particles_3d.cpp, строка 484](../source/scene/778bdd2be9e698.html#f67)

Записывает значение свойства `scale_curve_y`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-1e171f4dc565e6"></a>

### `get_scale_curve_z() → Curve`

[cpu_particles_3d.cpp, строка 557](../source/scene/778bdd2be9e698.html#f85)

Возвращает значение свойства `scale_curve_z`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-bbf52dc86dc276"></a>

### `set_scale_curve_z(scale_curve: Curve) → void`

[cpu_particles_3d.cpp, строка 488](../source/scene/778bdd2be9e698.html#f68)

Записывает значение свойства `scale_curve_z`. Ограничения и смысл значения приведены в описании свойства выше.

## Реализация в исходниках

- [scene/3d/cpu_particles_3d.compat.inc](../source/scene/79efdc4b335f76.html)
- [scene/3d/cpu_particles_3d.cpp](../source/scene/778bdd2be9e698.html)
