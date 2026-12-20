# ParticleProcessMaterial

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Material](type-Material.md) → [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/ParticleProcessMaterial.xml)

Содержит конфигурацию частиц для узлов [GPUParticles2D](type-GPUParticles2D.md) или [GPUParticles3D](type-GPUParticles3D.md).

[ParticleProcessMaterial](type-ParticleProcessMaterial.md) определяет свойства и поведение частиц. Он используется в `process_material` узлов [GPUParticles2D](type-GPUParticles2D.md) и [GPUParticles3D](type-GPUParticles3D.md). Некоторые из свойств этого материала применяются к каждой частице при испускании, в то время как другие могут иметь [CurveTexture](type-CurveTexture.md) или [GradientTexture1D](type-GradientTexture1D.md), применяемые для изменения числовых или цветовых значений в течение жизненного цикла частицы.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Методы

<a id="entry-025f6de2c048b2"></a>

### `get_param(param: int) → Vector2`

[particle_process_material.cpp, строка 1444](../source/scene/cd7d117372baf4.html#f15)

Модификаторы `const`

Аргумент `param` · Перечисление `ParticleProcessMaterial.Parameter`

Возвращает минимальное и максимальное значения указанного `param` в виде вектора. 
Компонент `x` возвращаемого вектора соответствует минимуму, а компонент `y` соответствует максимуму.

<a id="entry-6ff25dd0d8b87b"></a>

### `get_param_max(param: int) → float`

[particle_process_material.cpp, строка 1590](../source/scene/cd7d117372baf4.html#f19)

Модификаторы `const`

Аргумент `param` · Перечисление `ParticleProcessMaterial.Parameter`

Возвращает максимальный диапазон значений для заданного параметра.

<a id="entry-1052df004cce9a"></a>

### `get_param_min(param: int) → float`

[particle_process_material.cpp, строка 1516](../source/scene/cd7d117372baf4.html#f17)

Модификаторы `const`

Аргумент `param` · Перечисление `ParticleProcessMaterial.Parameter`

Возвращает минимальный диапазон значений для заданного параметра.

<a id="entry-017d529ee518f4"></a>

### `get_param_texture(param: int) → Texture2D`

[particle_process_material.cpp, строка 1693](../source/scene/cd7d117372baf4.html#f22)

Модификаторы `const`

Аргумент `param` · Перечисление `ParticleProcessMaterial.Parameter`

Возвращает [Texture2D](type-Texture2D.md), используемую указанным параметром.

<a id="entry-3762215e960c7f"></a>

### `get_particle_flag(particle_flag: int) → bool`

[particle_process_material.cpp, строка 1777](../source/scene/cd7d117372baf4.html#f36)

Модификаторы `const`

Аргумент `particle_flag` · Перечисление `ParticleProcessMaterial.ParticleFlags`

Возвращает `true`, если указанный флаг частицы включен.

<a id="entry-cbc2cf357c174a"></a>

### `set_param(param: int, value: Vector2) → void`

[particle_process_material.cpp, строка 1439](../source/scene/cd7d117372baf4.html#f14)

Аргумент `param` · Перечисление `ParticleProcessMaterial.Parameter`

Устанавливает минимальное и максимальное значения указанного `param`. 
Компонент `x` вектора аргумента соответствует минимуму, а компонент `y` соответствует максимуму.

<a id="entry-e92ef666864051"></a>

### `set_param_max(param: int, value: float) → void`

[particle_process_material.cpp, строка 1522](../source/scene/cd7d117372baf4.html#f18)

Аргумент `param` · Перечисление `ParticleProcessMaterial.Parameter`

Устанавливает максимальный диапазон значений для данного параметра.

<a id="entry-806ff1919214b5"></a>

### `set_param_min(param: int, value: float) → void`

[particle_process_material.cpp, строка 1448](../source/scene/cd7d117372baf4.html#f16)

Аргумент `param` · Перечисление `ParticleProcessMaterial.Parameter`

Устанавливает минимальный диапазон значений для данного параметра.

<a id="entry-6cb7905674df4c"></a>

### `set_param_texture(param: int, texture: Texture2D) → void`

[particle_process_material.cpp, строка 1609](../source/scene/cd7d117372baf4.html#f21)

Аргумент `param` · Перечисление `ParticleProcessMaterial.Parameter`

Устанавливает [Texture2D](type-Texture2D.md) для указанного `Parameter`.

<a id="entry-56df659198236d"></a>

### `set_particle_flag(particle_flag: int, enable: bool) → void`

[particle_process_material.cpp, строка 1732](../source/scene/cd7d117372baf4.html#f29)

Аргумент `particle_flag` · Перечисление `ParticleProcessMaterial.ParticleFlags`

Устанавливает `particle_flag` в значение `enable`.

## Свойства

<a id="entry-8030dd8230e1e5"></a>

### `alpha_curve`

Тип `Texture2D` · Запись `set_alpha_curve` · Чтение `get_alpha_curve`

Значение альфа-канала каждого цвета частицы будет умножаться на этот [CurveTexture](type-CurveTexture.md) на протяжении всего времени её существования.
**Примечание:** `alpha_curve` умножает цвета вершин сетки частиц. Чтобы это оказало видимое воздействие на [BaseMaterial3D](type-BaseMaterial3D.md), `BaseMaterial3D.vertex_color_use_as_albedo` *должен* быть `true`. Для [ShaderMaterial](type-ShaderMaterial.md) в функцию `fragment()` шейдера необходимо вставить `ALPHA *= COLOR.a;`. В противном случае `alpha_curve` не окажет видимого эффекта.

<a id="entry-40bccb512229bc"></a>

### `angle_curve`

Тип `Texture2D` · Запись `set_param_texture` · Чтение `get_param_texture`

Вращение каждой частицы будет анимировано вдоль этой [CurveTexture](type-CurveTexture.md).

<a id="entry-a700cb6ebddb97"></a>

### `angle_max`

Тип `float` · Запись `set_param_max` · Чтение `get_param_max` · По умолчанию `0.0`

Максимальное начальное вращение, применяемое к каждой частице, в градусах.
Применяется только тогда, когда `partial_flag_disable_z` или `partial_flag_rotate_y` равны `true` или [BaseMaterial3D](type-BaseMaterial3D.md), используемый для рисования частицы, использует `BaseMaterial3D.BILLBOARD_PARTICLES`.

<a id="entry-36a166af465bd6"></a>

### `angle_min`

Тип `float` · Запись `set_param_min` · Чтение `get_param_min` · По умолчанию `0.0`

Минимальный эквивалент `angle_max`.

<a id="entry-459f721625b2e3"></a>

### `angular_velocity_curve`

Тип `Texture2D` · Запись `set_param_texture` · Чтение `get_param_texture`

Угловая скорость каждой частицы (скорость вращения) будет изменяться вдоль этой [CurveTexture](type-CurveTexture.md) в течение ее жизни.

<a id="entry-86cb8f81175309"></a>

### `angular_velocity_max`

Тип `float` · Запись `set_param_max` · Чтение `get_param_max` · По умолчанию `0.0`

Максимальная начальная угловая скорость (ск. вращения), применяемая к каждой частице в *градусах* в секунду.
Применяется только тогда, когда `partial_flag_disable_z` или `partial_flag_rotate_y` имеют значение `true` или [BaseMaterial3D](type-BaseMaterial3D.md), используемый для рисования частицы, использует `BaseMaterial3D.BILLBOARD_PARTICLES`.

<a id="entry-21f992e2190164"></a>

### `angular_velocity_min`

Тип `float` · Запись `set_param_min` · Чтение `get_param_min` · По умолчанию `0.0`

Минимальный эквивалент `angular_velocity_max`.

<a id="entry-366f71984e595d"></a>

### `anim_offset_curve`

Тип `Texture2D` · Запись `set_param_texture` · Чтение `get_param_texture`

Смещение анимации каждой частицы будет меняться в зависимости от [CurveTexture](type-CurveTexture.md).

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

Тип `Texture2D` · Запись `set_param_texture` · Чтение `get_param_texture`

Скорость анимации каждой частицы будет меняться в зависимости от [CurveTexture](type-CurveTexture.md).

<a id="entry-8fb61080490432"></a>

### `anim_speed_max`

Тип `float` · Запись `set_param_max` · Чтение `get_param_max` · По умолчанию `0.0`

Максимальная скорость анимации частиц. Скорость анимации `1` означает, что частицы будут делать полный цикл смещения от `0` до `1` в течение жизни, `2` означает `2` циклов и т. д. 
При скорости анимации больше `1` не забудьте включить свойство `CanvasItemMaterial.particles_anim_loop`, если вы хотите, чтобы анимация повторялась.

<a id="entry-c7bf4f96e4b65c"></a>

### `anim_speed_min`

Тип `float` · Запись `set_param_min` · Чтение `get_param_min` · По умолчанию `0.0`

Минимальный эквивалент `anim_speed_max`.

<a id="entry-cd8c4271c55095"></a>

### `attractor_interaction_enabled`

Тип `bool` · Запись `set_attractor_interaction_enabled` · Чтение `is_attractor_interaction_enabled` · По умолчанию `true`

Если `true`, взаимодействие с аттракторами частиц включено. В 3D притяжение происходит только в области, определяемой `GPUParticles3D.visibility_aabb` узла [GPUParticles3D](type-GPUParticles3D.md).

<a id="entry-d55c0c4eae11bf"></a>

### `collision_bounce`

Тип `float` · Запись `set_collision_bounce` · Чтение `get_collision_bounce`

Отскок частиц. Значения варьируются от `0` (без отскока) до `1` (полная упругость). Действует только если `collision_mode` равен `COLLISION_RIGID`.

<a id="entry-3892c66be30e36"></a>

### `collision_friction`

Тип `float` · Запись `set_collision_friction` · Чтение `get_collision_friction`

Трение частиц. Значения варьируются от `0` (без трения) до `1` (максимальное трение). Действует только если `collision_mode` равен `COLLISION_RIGID`.

<a id="entry-9f2a307195abdf"></a>

### `collision_mode`

Тип `int` · Запись `set_collision_mode` · Чтение `get_collision_mode` · Перечисление `ParticleProcessMaterial.CollisionMode` · По умолчанию `0`

Режим столкновения частиц.
**Примечание:** 3D-частицы могут сталкиваться только с узлами [GPUParticlesCollision3D](type-GPUParticlesCollision3D.md), а не с узлами [PhysicsBody3D](type-PhysicsBody3D.md). Чтобы частицы сталкивались с различными объектами, можно добавить узлы [GPUParticlesCollision3D](type-GPUParticlesCollision3D.md) в качестве дочерних узлов [PhysicsBody3D](type-PhysicsBody3D.md). В 3D-среде столкновения происходят только в области, определяемой `GPUParticles3D.visibility_aabb` узла [GPUParticles3D](type-GPUParticles3D.md).
**Примечание:** 2D-частицы могут сталкиваться только с узлами [LightOccluder2D](type-LightOccluder2D.md), а не с узлами [PhysicsBody2D](type-PhysicsBody2D.md).

<a id="entry-e8fe52d7d0bfe9"></a>

### `collision_use_scale`

Тип `bool` · Запись `set_collision_use_scale` · Чтение `is_collision_using_scale` · По умолчанию `false`

Если `true`, `GPUParticles3D.collision_base_size` умножается на эффективный масштаб частицы (см. `scale_min`, `scale_max`, `scale_curve` и `scale_over_velocity_curve`).

<a id="entry-da950eb218d3eb"></a>

### `color`

Тип `Color` · Запись `set_color` · Чтение `get_color` · По умолчанию `Color(1, 1, 1, 1)` · keywords `colour`

Начальный цвет каждой частицы. Если `текстуры` [GPUParticles2D](type-GPUParticles2D.md) определен, он будет умножен на этот цвет.
**Примечание:** `color` умножает цвета вершин сетки частиц. Чтобы иметь видимый эффект на [BaseMaterial3D](type-BaseMaterial3D.md), `BaseMaterial3D.vertex_color_use_as_albedo` *должен* быть `истинным`. Для [ShaderMaterial](type-ShaderMaterial.md) `ALBEDO *= COLOR.rgb;` должен быть вставлен в функцию `fragment()` шейдера. В противном случае `color` не будет иметь видимого эффекта.

<a id="entry-ac227eb7ccf544"></a>

### `color_initial_ramp`

Тип `Texture2D` · Запись `set_color_initial_ramp` · Чтение `get_color_initial_ramp`

Начальный цвет каждой частицы будет меняться вдоль этого [GradientTexture1D](type-GradientTexture1D.md) (умножается на `color`).
**Примечание:** `color_initial_ramp` умножает цвета вершин сетки частиц. Чтобы иметь видимый эффект на [BaseMaterial3D](type-BaseMaterial3D.md), `BaseMaterial3D.vertex_color_use_as_albedo` *должен* быть `true`. Для [ShaderMaterial](type-ShaderMaterial.md) `ALBEDO *= COLOR.rgb;` должен быть вставлен в функцию шейдера `fragment()`. В противном случае `color_initial_ramp` не будет иметь видимого эффекта.

<a id="entry-0fd212282a394e"></a>

### `color_ramp`

Тип `Texture2D` · Запись `set_color_ramp` · Чтение `get_color_ramp`

Цвет каждой частицы будет меняться вдоль этого [GradientTexture1D](type-GradientTexture1D.md) в течение ее жизненного цикла (умножается на `color`).
**Примечание:** `color_ramp` умножает цвета вершин сетки частиц. Чтобы иметь видимый эффект на [BaseMaterial3D](type-BaseMaterial3D.md), `BaseMaterial3D.vertex_color_use_as_albedo` *должен* быть `true`. Для [ShaderMaterial](type-ShaderMaterial.md) `ALBEDO *= COLOR.rgb;` должен быть вставлен в функцию шейдера `fragment()`. В противном случае `color_ramp` не будет иметь видимого эффекта.

<a id="entry-028bb5816c3af4"></a>

### `damping_curve`

Тип `Texture2D` · Запись `set_param_texture` · Чтение `get_param_texture`

Затухание будет меняться вдоль [CurveTexture](type-CurveTexture.md).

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

Тип `Vector3` · Запись `set_direction` · Чтение `get_direction` · По умолчанию `Vector3(1, 0, 0)`

Единичный вектор, задающий направление испускания частиц.

<a id="entry-4adc9ae29e2e7a"></a>

### `directional_velocity_curve`

Тип `Texture2D` · Запись `set_param_texture` · Чтение `get_param_texture`

Кривая, которая определяет скорость вдоль каждой из осей системы частиц на протяжении ее жизненного цикла.
**Примечание:** Анимированные скорости не будут подвержены затуханию, вместо этого используйте `velocity_limit_curve`.

<a id="entry-79314c84c3d54b"></a>

### `directional_velocity_max`

Тип `float` · Запись `set_param_max` · Чтение `get_param_max`

Максимальное значение направленной скорости, умноженное на `directional_velocity_curve`.
**Примечание:** Анимированные скорости не будут подвержены демпфированию, вместо этого используйте `velocity_limit_curve`.

<a id="entry-8fab0d0f4d54c6"></a>

### `directional_velocity_min`

Тип `float` · Запись `set_param_min` · Чтение `get_param_min`

Минимальное значение направленной скорости, умноженное на `directional_velocity_curve`.
**Примечание:** Анимированные скорости не будут подвержены демпфированию, вместо этого используйте `velocity_limit_curve`.

<a id="entry-39f5becb403d38"></a>

### `emission_box_extents`

Тип `Vector3` · Запись `set_emission_box_extents` · Чтение `get_emission_box_extents`

Размеры коробки, если `emission_shape` установлен на `EMISSION_SHAPE_BOX`.
**Примечание:** `emission_box_extents` начинается с центральной точки и применяет значения X, Y и Z в обоих направлениях. Размер в два раза больше площади размеров.

<a id="entry-61bd9f0c9328c1"></a>

### `emission_color_texture`

Тип `Texture2D` · Запись `set_emission_color_texture` · Чтение `get_emission_color_texture`

Цвет частицы будет модулироваться цветом, определенным путем выборки этой текстуры в той же точке, что и `emission_point_texture`.
**Примечание:** `emission_color_texture` умножает цвета вершин сетки частицы. Чтобы иметь видимый эффект на [BaseMaterial3D](type-BaseMaterial3D.md), `BaseMaterial3D.vertex_color_use_as_albedo` *должен* быть `true`. Для [ShaderMaterial](type-ShaderMaterial.md) `ALBEDO *= COLOR.rgb;` должен быть вставлен в функцию шейдера `fragment()`. В противном случае `emission_color_texture` не будет иметь видимого эффекта.

<a id="entry-79d21d68448549"></a>

### `emission_curve`

Тип `Texture2D` · Запись `set_emission_curve` · Чтение `get_emission_curve`

Цвет каждой частицы будет умножен на эту [CurveTexture](type-CurveTexture.md) в течение ее жизненного цикла.
**Примечание:** `emission_curve` умножает цвета вершин сетки частицы. Чтобы иметь видимый эффект на [BaseMaterial3D](type-BaseMaterial3D.md), `BaseMaterial3D.vertex_color_use_as_albedo` *должен* быть `true`. Для [ShaderMaterial](type-ShaderMaterial.md) `ALBEDO *= COLOR.rgb;` должен быть вставлен в функцию шейдера `fragment()`. В противном случае `emission_curve` не будет иметь видимого эффекта.

<a id="entry-b33c9ea272cf43"></a>

### `emission_normal_texture`

Тип `Texture2D` · Запись `set_emission_normal_texture` · Чтение `get_emission_normal_texture`

Скорость и вращение частиц будут установлены путем выборки этой текстуры в той же точке, что и `emission_point_texture`. Используется только в `EMISSION_SHAPE_DIRECTED_POINTS`. Может быть создан автоматически из сетки или узла путем выбора «Создать точки излучения из сетки/узла» под инструментом «Частицы» на панели инструментов.

<a id="entry-2bc64f453a865c"></a>

### `emission_point_count`

Тип `int` · Запись `set_emission_point_count` · Чтение `get_emission_point_count`

Количество точек эмиссии, если `emission_shape` установлен на `EMISSION_SHAPE_POINTS` или `EMISSION_SHAPE_DIRECTED_POINTS`.

<a id="entry-51d95ef9272a1a"></a>

### `emission_point_texture`

Тип `Texture2D` · Запись `set_emission_point_texture` · Чтение `get_emission_point_texture`

Частицы будут испускаться в позициях, определяемых путем выборки этой текстуры в случайной позиции. Используется с `EMISSION_SHAPE_POINTS` и `EMISSION_SHAPE_DIRECTED_POINTS`. Может быть создан автоматически из сетки или узла путем выбора «Создать точки излучения из сетки/узла» под инструментом «Частицы» на панели инструментов.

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

Тип `int` · Запись `set_emission_shape` · Чтение `get_emission_shape` · Перечисление `ParticleProcessMaterial.EmissionShape` · По умолчанию `0`

Внутри этой области будут испускаться частицы.

<a id="entry-a05eea3825ae62"></a>

### `emission_shape_offset`

Тип `Vector3` · Запись `set_emission_shape_offset` · Чтение `get_emission_shape_offset` · По умолчанию `Vector3(0, 0, 0)`

Смещение для `emission_shape` в локальном пространстве.

<a id="entry-cd602ea0ea88dd"></a>

### `emission_shape_scale`

Тип `Vector3` · Запись `set_emission_shape_scale` · Чтение `get_emission_shape_scale` · По умолчанию `Vector3(1, 1, 1)`

Масштаб `emission_shape` в локальном пространстве.

<a id="entry-953ae9d9a6e6e6"></a>

### `emission_sphere_radius`

Тип `float` · Запись `set_emission_sphere_radius` · Чтение `get_emission_sphere_radius`

Радиус сферы, если `emission_shape` установлен в `EMISSION_SHAPE_SPHERE`.

<a id="entry-7746f507f128be"></a>

### `flatness`

Тип `float` · Запись `set_flatness` · Чтение `get_flatness` · По умолчанию `0.0`

Величина `spread` по оси Y.

<a id="entry-7827a522f9fe40"></a>

### `gravity`

Тип `Vector3` · Запись `set_gravity` · Чтение `get_gravity` · По умолчанию `Vector3(0, -9.8, 0)`

Гравитация действует на каждую частицу.

<a id="entry-19eb781bde31c3"></a>

### `hue_variation_curve`

Тип `Texture2D` · Запись `set_param_texture` · Чтение `get_param_texture`

Оттенок каждой частицы будет меняться в зависимости от [CurveTexture](type-CurveTexture.md).

<a id="entry-654db892d6e3b6"></a>

### `hue_variation_max`

Тип `float` · Запись `set_param_max` · Чтение `get_param_max` · По умолчанию `0.0`

Максимальное начальное изменение оттенка, применяемое к каждой частице. Это изменит оттенок цвета частицы.

<a id="entry-94790556ebb3a1"></a>

### `hue_variation_min`

Тип `float` · Запись `set_param_min` · Чтение `get_param_min` · По умолчанию `0.0`

Минимальный эквивалент `hue_variation_max`.

<a id="entry-fe8f71d1fe3af0"></a>

### `inherit_velocity_ratio`

Тип `float` · Запись `set_inherit_velocity_ratio` · Чтение `get_inherit_velocity_ratio` · По умолчанию `0.0`

Процент скорости соответствующих [GPUParticles2D](type-GPUParticles2D.md) или [GPUParticles3D](type-GPUParticles3D.md), унаследованный каждой частицей при создании.

<a id="entry-3f75310989e022"></a>

### `initial_velocity_max`

Тип `float` · Запись `set_param_max` · Чтение `get_param_max` · По умолчанию `0.0`

Максимальная начальная величина скорости для каждой частицы. Направление определяется из `direction` и `spread`.

<a id="entry-e688e4a1cce692"></a>

### `initial_velocity_min`

Тип `float` · Запись `set_param_min` · Чтение `get_param_min` · По умолчанию `0.0`

Минимальный эквивалент `initial_velocity_max`.

<a id="entry-31aebfe63ed740"></a>

### `lifetime_randomness`

Тип `float` · Запись `set_lifetime_randomness` · Чтение `get_lifetime_randomness` · По умолчанию `0.0`

Коэффициент случайности времени жизни частицы. Уравнение для времени жизни частицы: `lifetime * (1.0 - randf() * life_randomness)`. Например, `lifetime_randomness` из `0.4` масштабирует время жизни между `0.6` и `1.0` от его исходного значения.

<a id="entry-bfb66fbad758aa"></a>

### `linear_accel_curve`

Тип `Texture2D` · Запись `set_param_texture` · Чтение `get_param_texture`

Линейное ускорение каждой частицы будет меняться вдоль этой [CurveTexture](type-CurveTexture.md).

<a id="entry-cef27c45a1893d"></a>

### `linear_accel_max`

Тип `float` · Запись `set_param_max` · Чтение `get_param_max` · По умолчанию `0.0`

Максимальное линейное ускорение, приложенное к каждой частице в направлении движения.

<a id="entry-251cc7de144913"></a>

### `linear_accel_min`

Тип `float` · Запись `set_param_min` · Чтение `get_param_min` · По умолчанию `0.0`

Минимальный эквивалент `linear_accel_max`.

<a id="entry-f503b224a3fa2c"></a>

### `orbit_velocity_curve`

Тип `Texture2D` · Запись `set_param_texture` · Чтение `get_param_texture`

Орбитальная скорость каждой частицы будет меняться вдоль этой [CurveTexture](type-CurveTexture.md).
**Примечание:** Для 3D-орбитальной скорости используйте [CurveXYZTexture](type-CurveXYZTexture.md).
**Примечание:** Анимированные скорости не будут подвержены затуханию, вместо этого используйте `velocity_limit_curve`.

<a id="entry-8e03875f7381de"></a>

### `orbit_velocity_max`

Тип `float` · Запись `set_param_max` · Чтение `get_param_max` · По умолчанию `0.0`

Максимальная орбитальная скорость, применяемая к каждой частице. Заставляет частицы вращаться вокруг начала координат. Указывается в количестве полных оборотов вокруг начала координат в секунду.
**Примечание:** Анимированные скорости не будут затронуты затуханием, вместо этого используйте `velocity_limit_curve`.

<a id="entry-5bb5e14b353c3c"></a>

### `orbit_velocity_min`

Тип `float` · Запись `set_param_min` · Чтение `get_param_min` · По умолчанию `0.0`

Минимальный эквивалент `orbit_velocity_max`.
**Примечание:** Анимированные скорости не будут подвержены демпфированию, вместо этого используйте `velocity_limit_curve`.

<a id="entry-7c54b2f789fc43"></a>

### `particle_flag_align_y`

Тип `bool` · Запись `set_particle_flag` · Чтение `get_particle_flag` · По умолчанию `false`

Совместите ось Y частицы с направлением ее скорости.

<a id="entry-4cd3364a60d5ab"></a>

### `particle_flag_damping_as_friction`

Тип `bool` · Запись `set_particle_flag` · Чтение `get_particle_flag` · По умолчанию `false`

Изменяет поведение свойств демпфирования с линейного замедления на замедление на основе процента скорости.

<a id="entry-dfa5a702872623"></a>

### `particle_flag_disable_z`

Тип `bool` · Запись `set_particle_flag` · Чтение `get_particle_flag` · По умолчанию `false`

Если `true`, частицы не будут двигаться по оси z.

<a id="entry-3622e339436ddb"></a>

### `particle_flag_inherit_emitter_scale`

Тип `bool` · Запись `set_particle_flag` · Чтение `get_particle_flag` · По умолчанию `false`

Если `true`, частицы унаследуют масштаб излучателя.
**Примечание:** Это не имеет эффекта, если `GPUParticles3D.local_coords` имеет значение `true`, поскольку частицы в локальном пространстве уже подвержены влиянию масштаба излучателя.

<a id="entry-7f1d6da0cf440b"></a>

### `particle_flag_rotate_y`

Тип `bool` · Запись `set_particle_flag` · Чтение `get_particle_flag` · По умолчанию `false`

Если `true`, частицы вращаются вокруг оси Y на `angle_min`.

<a id="entry-a7b61681c4a511"></a>

### `radial_accel_curve`

Тип `Texture2D` · Запись `set_param_texture` · Чтение `get_param_texture`

Радиальное ускорение каждой частицы будет меняться вдоль [CurveTexture](type-CurveTexture.md).

<a id="entry-d1f994a33c6e47"></a>

### `radial_accel_max`

Тип `float` · Запись `set_param_max` · Чтение `get_param_max` · По умолчанию `0.0`

Максимальное радиальное ускорение, применяемое к каждой частице. Заставляет частицу ускоряться от начала координат или к нему, если отрицательно.

<a id="entry-4e124ff206a9f2"></a>

### `radial_accel_min`

Тип `float` · Запись `set_param_min` · Чтение `get_param_min` · По умолчанию `0.0`

Минимальный эквивалент `radial_accel_max`.

<a id="entry-37037c84895bce"></a>

### `radial_velocity_curve`

Тип `Texture2D` · Запись `set_param_texture` · Чтение `get_param_texture`

[CurveTexture](type-CurveTexture.md), которая определяет скорость в течение жизни частицы от (или к) `velocity_pivot`.
**Примечание:** Анимированные скорости не будут затронуты затуханием, вместо этого используйте `velocity_limit_curve`.

<a id="entry-cb12f8571b341f"></a>

### `radial_velocity_max`

Тип `float` · Запись `set_param_max` · Чтение `get_param_max` · По умолчанию `0.0`

Максимальная радиальная скорость, применяемая к каждой частице. Заставляет частицы двигаться от `velocity_pivot` или к нему, если отрицательно.
**Примечание:** Анимированные скорости не будут затронуты затуханием, вместо этого используйте `velocity_limit_curve`.

<a id="entry-84aab1b2e505fa"></a>

### `radial_velocity_min`

Тип `float` · Запись `set_param_min` · Чтение `get_param_min` · По умолчанию `0.0`

Минимальная радиальная скорость, применяемая к каждой частице. Заставляет частицы двигаться от `velocity_pivot` или к нему, если отрицательно.
**Примечание:** Анимированные скорости не будут затронуты затуханием, вместо этого используйте `velocity_limit_curve`.

<a id="entry-a26fb453a35b34"></a>

### `rotation_3d_max`

Тип `Vector3` · Запись `set_rotation_3d_max` · Чтение `get_rotation_3d_max`

Максимальная 3D-ориентация в градусах. Работает только в 3D и при включенной опции `use_rotation_3d`.

<a id="entry-c97cc29496df7f"></a>

### `rotation_3d_min`

Тип `Vector3` · Запись `set_rotation_3d_min` · Чтение `get_rotation_3d_min`

Минимальная 3D-ориентация в градусах. Работает только в 3D и при включенной опции `use_rotation_3d`.

<a id="entry-9a7131f65aad10"></a>

### `rotation_velocity_3d_curve`

Тип `Texture2D` · Запись `set_rotation_velocity_3d_curve` · Чтение `get_rotation_velocity_3d_curve`

Кривая скорости вращения за весь период жизни, по каждой оси. Включите `use_rotation_velocity_3d`, чтобы использовать её.

<a id="entry-a97071d4241c26"></a>

### `rotation_velocity_3d_max`

Тип `Vector3` · Запись `set_rotation_velocity_3d_max` · Чтение `get_rotation_velocity_3d_max`

Максимальная скорость 3D-вращения вокруг локальной оси частицы. Для использования этой функции включите параметр `use_rotation_velocity_3d`.

<a id="entry-c859bd5a129678"></a>

### `rotation_velocity_3d_min`

Тип `Vector3` · Запись `set_rotation_velocity_3d_min` · Чтение `get_rotation_velocity_3d_min`

Минимальная скорость 3D-вращения вокруг локальной оси частицы. Включите параметр `use_rotation_velocity_3d`, чтобы использовать это значение.

<a id="entry-ddbcf8560f95a5"></a>

### `scale_3d_max`

Тип `Vector3` · Запись `set_scale_3d_max` · Чтение `get_scale_3d_max`

Максимальное значение вектора случайного масштаба для каждой частицы.
Работает только при включенной опции `use_scale_3d`.

<a id="entry-9fbd4327edb415"></a>

### `scale_3d_min`

Тип `Vector3` · Запись `set_scale_3d_min` · Чтение `get_scale_3d_min`

Минимальное значение вектора случайного масштаба для каждой частицы.
Работает только при включенной опции `use_scale_3d`.

<a id="entry-93664273d220df"></a>

### `scale_curve`

Тип `Texture2D` · Запись `set_param_texture` · Чтение `get_param_texture`

Масштаб каждой частицы будет меняться вдоль этой [CurveTexture](type-CurveTexture.md) в течение ее жизни. Если вместо этого предоставлено [CurveXYZTexture](type-CurveXYZTexture.md), масштаб будет разделен по осям.

<a id="entry-ce5711e3b733f1"></a>

### `scale_max`

Тип `float` · Запись `set_param_max` · Чтение `get_param_max` · По умолчанию `1.0`

Максимальный начальный масштаб, применяемый к каждой частице.

<a id="entry-7f95b9f069ad53"></a>

### `scale_min`

Тип `float` · Запись `set_param_min` · Чтение `get_param_min` · По умолчанию `1.0`

Минимальный эквивалент `scale_max`.

<a id="entry-6ff724bc397b7c"></a>

### `scale_over_velocity_curve`

Тип `Texture2D` · Запись `set_param_texture` · Чтение `get_param_texture`

Либо [CurveTexture](type-CurveTexture.md), либо [CurveXYZTexture](type-CurveXYZTexture.md), которые масштабируют каждую частицу на основе ее скорости.

<a id="entry-f66975a1031e73"></a>

### `scale_over_velocity_max`

Тип `float` · Запись `set_param_max` · Чтение `get_param_max` · По умолчанию `0.0`

Максимальное опорное значение скорости для `scale_over_velocity_curve`.
`scale_over_velocity_curve` будет интерполировано между `scale_over_velocity_min` и `scale_over_velocity_max`.

<a id="entry-3f843e0edc6f66"></a>

### `scale_over_velocity_min`

Тип `float` · Запись `set_param_min` · Чтение `get_param_min` · По умолчанию `0.0`

Минимальное значение скорости для `scale_over_velocity_curve`.
`scale_over_velocity_curve` будет интерполировано между `scale_over_velocity_min` и `scale_over_velocity_max`.

<a id="entry-edbda2a7cec231"></a>

### `spread`

Тип `float` · Запись `set_spread` · Чтение `get_spread` · По умолчанию `45.0`

Начальное направление каждой частицы варьируется от `+распространение` до `-распространение` градусов.

<a id="entry-ce6cbd8a983762"></a>

### `sub_emitter_amount_at_collision`

Тип `int` · Запись `set_sub_emitter_amount_at_collision` · Чтение `get_sub_emitter_amount_at_collision`

Количество частиц, которые будут созданы из узла субэмиттера при столкновении. В сочетании с `COLLISION_HIDE_ON_CONTACT` на основном материале частиц это может быть использовано для достижения таких эффектов, как капли дождя, падающие на землю.
**Примечание:** Это значение не должно превышать `GPUParticles2D.amount` или `GPUParticles3D.amount`, определенных в *узле субэмиттера* (не главном узле), относительно времени жизни частиц субэмиттера. Если количество частиц превышено, новые частицы не будут созданы из субэмиттера, пока не истечет достаточное количество частиц.

<a id="entry-2577a5b7e1b09d"></a>

### `sub_emitter_amount_at_end`

Тип `int` · Запись `set_sub_emitter_amount_at_end` · Чтение `get_sub_emitter_amount_at_end`

Количество частиц, которые будут созданы из узла субэмиттера (subemitter), когда частица истекает.
**Примечание:** Это значение не должно превышать `GPUParticles2D.amount` или `GPUParticles3D.amount`, определенных на *узле субэмиттера* (не главном узле), относительно времени жизни частиц субэмиттера. Если количество частиц превышено, новые частицы не будут созданы из субэмиттера, пока не истекло достаточное количество частиц.

<a id="entry-962e5ef349f8fb"></a>

### `sub_emitter_amount_at_start`

Тип `int` · Запись `set_sub_emitter_amount_at_start` · Чтение `get_sub_emitter_amount_at_start`

Количество частиц, которые будут созданы из узла субэмиттера при создании частицы.
**Примечание:** Это значение не должно превышать `GPUParticles2D.amount` или `GPUParticles3D.amount`, определенных на *узле субэмиттера* (не главном узле), относительно времени жизни частиц субэмиттера. Если количество частиц превышено, новые частицы не будут созданы из субэмиттера, пока не истечет достаточное количество частиц.

<a id="entry-675fcd8666115c"></a>

### `sub_emitter_frequency`

Тип `float` · Запись `set_sub_emitter_frequency` · Чтение `get_sub_emitter_frequency`

Частота, с которой частицы должны испускаться из узла субэмиттера. Одна частица будет порождаться каждые `sub_emitter_frequency` секунд.
**Примечание:** Это значение не должно превышать `GPUParticles2D.amount` или `GPUParticles3D.amount`, определенные на *узле субэмиттера* (не главном узле), относительно времени жизни частиц субэмиттера. Если количество частиц превышено, новые частицы не будут порождаться из субэмиттера, пока не истечет достаточное количество частиц.

<a id="entry-bb479ccfdf973e"></a>

### `sub_emitter_keep_velocity`

Тип `bool` · Запись `set_sub_emitter_keep_velocity` · Чтение `get_sub_emitter_keep_velocity` · По умолчанию `false`

Если `true`, субэмиттер наследует скорость родительской частицы при появлении.

<a id="entry-8bcac4fa5225de"></a>

### `sub_emitter_mode`

Тип `int` · Запись `set_sub_emitter_mode` · Чтение `get_sub_emitter_mode` · Перечисление `ParticleProcessMaterial.SubEmitterMode` · По умолчанию `0`

Режим субэмиттера частиц (см. `GPUParticles2D.sub_emitter` и `GPUParticles3D.sub_emitter`).

<a id="entry-f3f4f43a97dd2b"></a>

### `tangential_accel_curve`

Тип `Texture2D` · Запись `set_param_texture` · Чтение `get_param_texture`

Тангенциальное ускорение каждой частицы будет меняться вдоль этой [CurveTexture](type-CurveTexture.md).

<a id="entry-4b92628a729727"></a>

### `tangential_accel_max`

Тип `float` · Запись `set_param_max` · Чтение `get_param_max` · По умолчанию `0.0`

Максимальное тангенциальное ускорение, приложенное к каждой частице. Тангенциальное ускорение перпендикулярно скорости частицы, что придает частицам вихревое движение.

<a id="entry-26d6d0ac7eb451"></a>

### `tangential_accel_min`

Тип `float` · Запись `set_param_min` · Чтение `get_param_min` · По умолчанию `0.0`

Минимальный эквивалент `tangential_accel_max`.

<a id="entry-26d0d20d7cb4df"></a>

### `turbulence_enabled`

Тип `bool` · Запись `set_turbulence_enabled` · Чтение `get_turbulence_enabled` · По умолчанию `false`

Если `true`, включает турбулентность для системы частиц. Турбулентность может использоваться для изменения движения частиц в зависимости от их положения (на основе шаблона 3D-шума). В 3D [GPUParticlesAttractorVectorField3D](type-GPUParticlesAttractorVectorField3D.md) с [NoiseTexture3D](type-NoiseTexture3D.md) можно использовать в качестве альтернативы турбулентности, которая работает в мировом пространстве и с несколькими системами частиц, реагирующими одинаково.
**Примечание:** Включение турбулентности имеет высокие затраты производительности на GPU. Включайте турбулентность только на нескольких системах частиц одновременно и рассмотрите возможность ее отключения при ориентации на мобильные/веб-платформы.

<a id="entry-ceb568e87fb974"></a>

### `turbulence_influence_max`

Тип `float` · Запись `set_param_max` · Чтение `get_param_max` · По умолчанию `0.1`

Максимальное влияние турбулентности на каждую частицу.
Фактическое количество влияния турбулентности на каждую частицу рассчитывается как случайное значение между `turbulence_influence_min` и `turbulence_influence_max` и умножается на количество влияния турбулентности из `turbulence_influence_over_life`.

<a id="entry-a22dd4dcdc9973"></a>

### `turbulence_influence_min`

Тип `float` · Запись `set_param_min` · Чтение `get_param_min` · По умолчанию `0.1`

Минимальное влияние турбулентности на каждую частицу.
Фактическое количество влияния турбулентности на каждую частицу рассчитывается как случайное значение между `turbulence_influence_min` и `turbulence_influence_max` и умножается на количество влияния турбулентности из `turbulence_influence_over_life`.

<a id="entry-a72eeeb2e6a135"></a>

### `turbulence_influence_over_life`

Тип `Texture2D` · Запись `set_param_texture` · Чтение `get_param_texture`

Степень турбулентности каждой частицы будет зависеть от [CurveTexture](type-CurveTexture.md) в течение ее жизненного цикла.

<a id="entry-a599f06c596c17"></a>

### `turbulence_initial_displacement_max`

Тип `float` · Запись `set_param_max` · Чтение `get_param_max` · По умолчанию `0.0`

Максимальное смещение положения появления каждой частицы турбулентностью.
Фактическая величина смещения будет коэффициентом базовой турбулентности, умноженным на случайное значение между `turbulence_initial_displacement_min` и `turbulence_initial_displacement_max`.

<a id="entry-d730cb0c64a994"></a>

### `turbulence_initial_displacement_min`

Тип `float` · Запись `set_param_min` · Чтение `get_param_min` · По умолчанию `0.0`

Минимальное смещение положения появления каждой частицы турбулентностью.
Фактическая величина смещения будет коэффициентом базовой турбулентности, умноженным на случайное значение между `turbulence_initial_displacement_min` и `turbulence_initial_displacement_max`.

<a id="entry-a27bfe17f213d0"></a>

### `turbulence_noise_scale`

Тип `float` · Запись `set_turbulence_noise_scale` · Чтение `get_turbulence_noise_scale` · По умолчанию `9.0`

Это значение контролирует общий масштаб/частоту картины шума турбулентности.
Малый масштаб приведет к более мелким деталям с большей детализацией, тогда как большой масштаб приведет к более плавному шуму с более крупными деталями.

<a id="entry-00923b87424e30"></a>

### `turbulence_noise_speed`

Тип `Vector3` · Запись `set_turbulence_noise_speed` · Чтение `get_turbulence_noise_speed` · По умолчанию `Vector3(0, 0, 0)`

Скорость прокрутки для поля турбулентности. Это задает направленный тренд для движения узора со временем.
Значение по умолчанию `Vector3(0, 0, 0)` отключает прокрутку.

<a id="entry-87eb4094b13dfd"></a>

### `turbulence_noise_speed_random`

Тип `float` · Запись `set_turbulence_noise_speed_random` · Чтение `get_turbulence_noise_speed_random` · По умолчанию `0.2`

Скорость изменения поля турбулентности на месте. Это определяет, насколько быстро меняется картина шума со временем.
Значение 0,0 приведет к фиксированной картине.

<a id="entry-a307c67436dc64"></a>

### `turbulence_noise_strength`

Тип `float` · Запись `set_turbulence_noise_strength` · Чтение `get_turbulence_noise_strength` · По умолчанию `1.0`

Сила шума турбулентности. Увеличение этого параметра приведет к более сильной, контрастной картине потока.

<a id="entry-e6b80477d8b019"></a>

### `use_rotation_3d`

Тип `bool` · Запись `set_use_rotation_3d` · Чтение `is_using_rotation_3d` · По умолчанию `false`

Включает использование параметров `rotation_3d_min` и `rotation_3d_max`.

<a id="entry-746349c2ecd13f"></a>

### `use_rotation_velocity_3d`

Тип `bool` · Запись `set_using_rotation_velocity_3d` · Чтение `is_using_rotation_velocity_3d` · По умолчанию `false`

Включить скорость вращения в 3D-пространстве.

<a id="entry-0d86d17ec36f12"></a>

### `use_scale_3d`

Тип `bool` · Запись `set_use_scale_3d` · Чтение `is_using_scale_3d` · По умолчанию `false`

Включить использование `scale_3d_min` и `scale_3d_max`.

<a id="entry-faace5a9ea987f"></a>

### `velocity_limit_curve`

Тип `Texture2D` · Запись `set_velocity_limit_curve` · Чтение `get_velocity_limit_curve`

[CurveTexture](type-CurveTexture.md), определяющий максимальную скорость частицы за время ее жизни.

<a id="entry-b0820b309952d9"></a>

### `velocity_pivot`

Тип `Vector3` · Запись `set_velocity_pivot` · Чтение `get_velocity_pivot` · По умолчанию `Vector3(0, 0, 0)`

Точка опоры, используемая для расчета радиальной и орбитальной скорости частиц.

## Сигналы

<a id="entry-041bbb93f89338"></a>

### `emission_shape_changed()`

Выпускается, когда форма излучения этого материала каким-либо образом изменяется. Это включает изменения `emission_shape`, `emission_shape_scale` или `emission_sphere_radius`, а также любые другие свойства, которые влияют на смещение, размер, масштаб или ориентацию формы излучения.
**Примечание:** Этот сигнал выдается только внутри редактора по соображениям производительности.

## Константы и перечисления

<a id="entry-8eb09688bd4387"></a>

### `PARAM_INITIAL_LINEAR_VELOCITY`

Значение `0` · Перечисление `Parameter`

Используйте с `set_param_min`, `set_param_max` и `set_param_texture` для установки начальных свойств скорости.

<a id="entry-41ab863c234568"></a>

### `PARAM_ANGULAR_VELOCITY`

Значение `1` · Перечисление `Parameter`

Используйте с `set_param_min`, `set_param_max` и `set_param_texture` для установки свойств угловой скорости.

<a id="entry-cb945e80913cdd"></a>

### `PARAM_ORBIT_VELOCITY`

Значение `2` · Перечисление `Parameter`

Используйте с `set_param_min`, `set_param_max` и `set_param_texture` для установки свойств орбитальной скорости.

<a id="entry-30872099215edd"></a>

### `PARAM_LINEAR_ACCEL`

Значение `3` · Перечисление `Parameter`

Используйте с `set_param_min`, `set_param_max` и `set_param_texture` для установки свойств линейного ускорения.

<a id="entry-8f31d32a11b3d1"></a>

### `PARAM_RADIAL_ACCEL`

Значение `4` · Перечисление `Parameter`

Используйте с `set_param_min`, `set_param_max` и `set_param_texture` для установки свойств радиального ускорения.

<a id="entry-a5c306efd1f6d7"></a>

### `PARAM_TANGENTIAL_ACCEL`

Значение `5` · Перечисление `Parameter`

Используйте с `set_param_min`, `set_param_max` и `set_param_texture` для установки свойств тангенциального ускорения.

<a id="entry-131b8402d268c8"></a>

### `PARAM_DAMPING`

Значение `6` · Перечисление `Parameter`

Используйте с `set_param_min`, `set_param_max` и `set_param_texture` для установки свойств затухания.

<a id="entry-52870b0362842a"></a>

### `PARAM_ANGLE`

Значение `7` · Перечисление `Parameter`

Используйте с `set_param_min`, `set_param_max` и `set_param_texture` для установки свойств угла.

<a id="entry-8fcffc6333b0f8"></a>

### `PARAM_SCALE`

Значение `8` · Перечисление `Parameter`

Используйте с `set_param_min`, `set_param_max` и `set_param_texture` для установки свойств масштаба.

<a id="entry-06bba4929a7807"></a>

### `PARAM_HUE_VARIATION`

Значение `9` · Перечисление `Parameter`

Используйте с `set_param_min`, `set_param_max` и `set_param_texture` для установки свойств изменения оттенка.

<a id="entry-9961fdf6a7e141"></a>

### `PARAM_ANIM_SPEED`

Значение `10` · Перечисление `Parameter`

Используйте с `set_param_min`, `set_param_max` и `set_param_texture` для установки свойств скорости анимации.

<a id="entry-3b6e4e9831f87d"></a>

### `PARAM_ANIM_OFFSET`

Значение `11` · Перечисление `Parameter`

Используйте с `set_param_min`, `set_param_max` и `set_param_texture` для установки свойств смещения анимации.

<a id="entry-5be3ab66775bae"></a>

### `PARAM_RADIAL_VELOCITY`

Значение `15` · Перечисление `Parameter`

Используйте с `set_param_min`, `set_param_max` и `set_param_texture` для установки свойств радиальной скорости.

<a id="entry-8631bfc8c5200c"></a>

### `PARAM_DIRECTIONAL_VELOCITY`

Значение `16` · Перечисление `Parameter`

Используйте с `set_param_min`, `set_param_max` и `set_param_texture` для установки свойств направленной скорости.

<a id="entry-d7e3c2b6acf837"></a>

### `PARAM_SCALE_OVER_VELOCITY`

Значение `17` · Перечисление `Parameter`

Используйте с `set_param_min`, `set_param_max` и `set_param_texture` для установки масштаба по свойствам скорости.

<a id="entry-ce22d4a8c6f733"></a>

### `PARAM_MAX`

Значение `18` · Перечисление `Parameter`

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

<a id="entry-2d4f24bd69cfcd"></a>

### `PARTICLE_FLAG_DAMPING_AS_FRICTION`

Значение `3` · Перечисление `ParticleFlags`

Выбирает применение затухания частиц как трения.

<a id="entry-367e8523c2af63"></a>

### `PARTICLE_FLAG_INHERIT_EMITTER_SCALE`

Значение `4` · Перечисление `ParticleFlags`

Включает наследование масштаба эмиттера частицами.

<a id="entry-c26b21052e190b"></a>

### `PARTICLE_FLAG_MAX`

Значение `5` · Перечисление `ParticleFlags`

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

Частицы будут испускаться в позиции, определяемой путем выборки случайной точки на `emission_point_texture`. Цвет частиц будет модулироваться `emission_color_texture`.

<a id="entry-5409e66b466394"></a>

### `EMISSION_SHAPE_DIRECTED_POINTS`

Значение `5` · Перечисление `EmissionShape`

Частицы будут испускаться в позиции, определяемой путем выборки случайной точки на `emission_point_texture`. Скорость и вращение частиц будут установлены на основе `emission_normal_texture`. Цвет частиц будет модулироваться `emission_color_texture`.

<a id="entry-3df61876c25c51"></a>

### `EMISSION_SHAPE_RING`

Значение `6` · Перечисление `EmissionShape`

Частицы будут выбрасываться в кольцо или цилиндр.

<a id="entry-b9d2c322590c80"></a>

### `EMISSION_SHAPE_MAX`

Значение `7` · Перечисление `EmissionShape`

Представляет размер перечисления `EmissionShape`.

<a id="entry-0a1b3707ff76e0"></a>

### `PARAM_TURB_VEL_INFLUENCE`

Значение `13` · Перечисление `Parameter`

Используйте с `set_param_min` и `set_param_max` для установки минимального и максимального влияния турбулентности на скорость каждой частицы.

<a id="entry-7fcb867b1fef1c"></a>

### `PARAM_TURB_INIT_DISPLACEMENT`

Значение `14` · Перечисление `Parameter`

Используйте с `set_param_min` и `set_param_max` для установки минимального и максимального смещения турбулентности положения появления частиц.

<a id="entry-78138acd73b8ec"></a>

### `PARAM_TURB_INFLUENCE_OVER_LIFE`

Значение `12` · Перечисление `Parameter`

Используйте с `set_param_texture` для установки влияния турбулентности на время жизни частиц.

<a id="entry-dd643431adf84c"></a>

### `SUB_EMITTER_DISABLED`

Значение `0` · Перечисление `SubEmitterMode`

Дополнительный субэмиттер отключен.

<a id="entry-9c72ad02ae4a5d"></a>

### `SUB_EMITTER_CONSTANT`

Значение `1` · Перечисление `SubEmitterMode`

Субизлучатель генерирует данные с постоянным интервалом, определяемым параметром `sub_emitter_frequency`.

<a id="entry-56f8b9e6095e94"></a>

### `SUB_EMITTER_AT_END`

Значение `2` · Перечисление `SubEmitterMode`

Субизлучатель испускается в конце времени жизни частицы.

<a id="entry-3ef9cf6ffb0f20"></a>

### `SUB_EMITTER_AT_COLLISION`

Значение `3` · Перечисление `SubEmitterMode`

Субизлучатель испускается при столкновении частиц.

<a id="entry-c3f4da381dd051"></a>

### `SUB_EMITTER_AT_START`

Значение `4` · Перечисление `SubEmitterMode`

Субизлучатель испускается при появлении частицы.

<a id="entry-5a09d0872aaa1b"></a>

### `SUB_EMITTER_MAX`

Значение `5` · Перечисление `SubEmitterMode`

Представляет размер перечисления `SubEmitterMode`.

<a id="entry-4b269de26a5367"></a>

### `COLLISION_DISABLED`

Значение `0` · Перечисление `CollisionMode`

Никаких столкновений для частиц. Частицы будут проходить через узлы [GPUParticlesCollision3D](type-GPUParticlesCollision3D.md).

<a id="entry-bdddf38a0d15ec"></a>

### `COLLISION_RIGID`

Значение `1` · Перечисление `CollisionMode`

Столкновение в стиле [RigidBody3D](type-RigidBody3D.md) для частиц с использованием узлов [GPUParticlesCollision3D](type-GPUParticlesCollision3D.md).

<a id="entry-56e45f507b59f6"></a>

### `COLLISION_HIDE_ON_CONTACT`

Значение `2` · Перечисление `CollisionMode`

Скрыть частицы мгновенно при столкновении с узлом [GPUParticlesCollision3D](type-GPUParticlesCollision3D.md). Это можно объединить с субэмиттером, который использует режим столкновения `COLLISION_RIGID` для «замены» родительской частицы субэмиттером при столкновении.

<a id="entry-f2bdaa10a79dfe"></a>

### `COLLISION_MAX`

Значение `3` · Перечисление `CollisionMode`

Представляет размер перечисления `CollisionMode`.

## Дополнительные методы в дампе Windows

<a id="entry-717bab96b9a677"></a>

### `set_direction(degrees: Vector3) → void`

[particle_process_material.cpp, строка 1403](../source/scene/cd7d117372baf4.html#f6)

Записывает значение свойства `direction`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-dfcf2a86bbce7e"></a>

### `get_direction() → Vector3`

[particle_process_material.cpp, строка 1408](../source/scene/cd7d117372baf4.html#f7)

Возвращает значение свойства `direction`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-fc50f7b0ef2093"></a>

### `set_inherit_velocity_ratio(ratio: float) → void`

[particle_process_material.cpp, строка 1872](../source/scene/cd7d117372baf4.html#f49)

Записывает значение свойства `inherit_velocity_ratio`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-ff9c1fb2d1705f"></a>

### `get_inherit_velocity_ratio() → float`

[particle_process_material.cpp, строка 1949](../source/scene/cd7d117372baf4.html#f66)

Возвращает значение свойства `inherit_velocity_ratio`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-2c4c052037e8ee"></a>

### `set_spread(degrees: float) → void`

[particle_process_material.cpp, строка 1412](../source/scene/cd7d117372baf4.html#f8)

Записывает значение свойства `spread`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-3c62e6489a7a1e"></a>

### `get_spread() → float`

[particle_process_material.cpp, строка 1417](../source/scene/cd7d117372baf4.html#f9)

Возвращает значение свойства `spread`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-58b1d3521372a9"></a>

### `set_flatness(amount: float) → void`

[particle_process_material.cpp, строка 1421](../source/scene/cd7d117372baf4.html#f10)

Записывает значение свойства `flatness`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-4096bc3ca9e870"></a>

### `get_flatness() → float`

[particle_process_material.cpp, строка 1426](../source/scene/cd7d117372baf4.html#f11)

Возвращает значение свойства `flatness`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-5852d14330e554"></a>

### `set_color(color: Color) → void`

[particle_process_material.cpp, строка 1699](../source/scene/cd7d117372baf4.html#f23)

Записывает значение свойства `color`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-465d04b33bcdb0"></a>

### `get_color() → Color`

[particle_process_material.cpp, строка 1704](../source/scene/cd7d117372baf4.html#f24)

Возвращает значение свойства `color`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-754e991ecfe02b"></a>

### `set_use_scale_3d(using_scale_3d: bool) → void`

[particle_process_material.cpp, строка 1953](../source/scene/cd7d117372baf4.html#f67)

Записывает значение свойства `use_scale_3d`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-5926699a3d9e76"></a>

### `is_using_scale_3d() → bool`

[particle_process_material.cpp, строка 1961](../source/scene/cd7d117372baf4.html#f68)

Возвращает значение свойства `use_scale_3d`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-d135a762d386dc"></a>

### `set_scale_3d_min(scale_3d_min: Vector3) → void`

[particle_process_material.cpp, строка 1969](../source/scene/cd7d117372baf4.html#f70)

Записывает значение свойства `scale_3d_min`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-40ff6b882d383b"></a>

### `get_scale_3d_min() → Vector3`

[particle_process_material.cpp, строка 1965](../source/scene/cd7d117372baf4.html#f69)

Возвращает значение свойства `scale_3d_min`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-643c88769e79e4"></a>

### `set_scale_3d_max(scale_3d_max: Vector3) → void`

[particle_process_material.cpp, строка 1981](../source/scene/cd7d117372baf4.html#f72)

Записывает значение свойства `scale_3d_max`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-4eeaad7fb88af2"></a>

### `get_scale_3d_max() → Vector3`

[particle_process_material.cpp, строка 1977](../source/scene/cd7d117372baf4.html#f71)

Возвращает значение свойства `scale_3d_max`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-65d4809b91fa0a"></a>

### `set_use_rotation_3d(using_rotation_3d: bool) → void`

[particle_process_material.cpp, строка 1989](../source/scene/cd7d117372baf4.html#f73)

Записывает значение свойства `use_rotation_3d`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-c7383c001f0247"></a>

### `is_using_rotation_3d() → bool`

[particle_process_material.cpp, строка 1996](../source/scene/cd7d117372baf4.html#f74)

Возвращает значение свойства `use_rotation_3d`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-0f1302c2009733"></a>

### `set_rotation_3d_min(rotation_3d_min: Vector3) → void`

[particle_process_material.cpp, строка 2004](../source/scene/cd7d117372baf4.html#f76)

Записывает значение свойства `rotation_3d_min`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-0a94077d9abd0b"></a>

### `get_rotation_3d_min() → Vector3`

[particle_process_material.cpp, строка 2000](../source/scene/cd7d117372baf4.html#f75)

Возвращает значение свойства `rotation_3d_min`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-a26e80f9b7c98b"></a>

### `set_rotation_3d_max(rotation_3d_max: Vector3) → void`

[particle_process_material.cpp, строка 2016](../source/scene/cd7d117372baf4.html#f78)

Записывает значение свойства `rotation_3d_max`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-ce8a44389458b1"></a>

### `get_rotation_3d_max() → Vector3`

[particle_process_material.cpp, строка 2012](../source/scene/cd7d117372baf4.html#f77)

Возвращает значение свойства `rotation_3d_max`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-da1cbdaf068b57"></a>

### `set_color_ramp(ramp: Texture2D) → void`

[particle_process_material.cpp, строка 1708](../source/scene/cd7d117372baf4.html#f25)

Записывает значение свойства `color_ramp`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-757071fc8e5666"></a>

### `get_color_ramp() → Texture2D`

[particle_process_material.cpp, строка 1716](../source/scene/cd7d117372baf4.html#f26)

Возвращает значение свойства `color_ramp`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-f6b744de883948"></a>

### `set_alpha_curve(curve: Texture2D) → void`

[particle_process_material.cpp, строка 1741](../source/scene/cd7d117372baf4.html#f30)

Записывает значение свойства `alpha_curve`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-11de25bfd1324a"></a>

### `get_alpha_curve() → Texture2D`

[particle_process_material.cpp, строка 1749](../source/scene/cd7d117372baf4.html#f31)

Возвращает значение свойства `alpha_curve`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-7ab6e9a1775d3f"></a>

### `set_emission_curve(curve: Texture2D) → void`

[particle_process_material.cpp, строка 1753](../source/scene/cd7d117372baf4.html#f32)

Записывает значение свойства `emission_curve`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-1216d5f91c5b73"></a>

### `get_emission_curve() → Texture2D`

[particle_process_material.cpp, строка 1761](../source/scene/cd7d117372baf4.html#f33)

Возвращает значение свойства `emission_curve`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-a665b2f1ef9906"></a>

### `set_color_initial_ramp(ramp: Texture2D) → void`

[particle_process_material.cpp, строка 1720](../source/scene/cd7d117372baf4.html#f27)

Записывает значение свойства `color_initial_ramp`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-b7aecec7357e91"></a>

### `get_color_initial_ramp() → Texture2D`

[particle_process_material.cpp, строка 1728](../source/scene/cd7d117372baf4.html#f28)

Возвращает значение свойства `color_initial_ramp`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-cacff4b73c6e2a"></a>

### `set_velocity_limit_curve(curve: Texture2D) → void`

[particle_process_material.cpp, строка 1765](../source/scene/cd7d117372baf4.html#f34)

Записывает значение свойства `velocity_limit_curve`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-49ba3f0ccf753d"></a>

### `get_velocity_limit_curve() → Texture2D`

[particle_process_material.cpp, строка 1773](../source/scene/cd7d117372baf4.html#f35)

Возвращает значение свойства `velocity_limit_curve`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-ec5ee783c3c044"></a>

### `set_velocity_pivot(pivot: Vector3) → void`

[particle_process_material.cpp, строка 1430](../source/scene/cd7d117372baf4.html#f12)

Записывает значение свойства `velocity_pivot`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-2f489d8ea9a611"></a>

### `get_velocity_pivot() → Vector3`

[particle_process_material.cpp, строка 1435](../source/scene/cd7d117372baf4.html#f13)

Возвращает значение свойства `velocity_pivot`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-688efb5de6990f"></a>

### `set_emission_shape(shape: enum::ParticleProcessMaterial.EmissionShape) → void`

[particle_process_material.cpp, строка 1782](../source/scene/cd7d117372baf4.html#f37)

Записывает значение свойства `emission_shape`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-51b33dc1a7c5aa"></a>

### `get_emission_shape() → enum::ParticleProcessMaterial.EmissionShape`

[particle_process_material.cpp, строка 1877](../source/scene/cd7d117372baf4.html#f50)

Возвращает значение свойства `emission_shape`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-4cfc87612f8c62"></a>

### `set_emission_sphere_radius(radius: float) → void`

[particle_process_material.cpp, строка 1792](../source/scene/cd7d117372baf4.html#f38)

Записывает значение свойства `emission_sphere_radius`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-6837e5efdaf9b2"></a>

### `get_emission_sphere_radius() → float`

[particle_process_material.cpp, строка 1881](../source/scene/cd7d117372baf4.html#f51)

Возвращает значение свойства `emission_sphere_radius`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-e57dc40529f5e6"></a>

### `set_emission_box_extents(extents: Vector3) → void`

[particle_process_material.cpp, строка 1800](../source/scene/cd7d117372baf4.html#f39)

Записывает значение свойства `emission_box_extents`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-31bae47f47aec3"></a>

### `get_emission_box_extents() → Vector3`

[particle_process_material.cpp, строка 1885](../source/scene/cd7d117372baf4.html#f52)

Возвращает значение свойства `emission_box_extents`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-c838daea9af502"></a>

### `set_emission_point_texture(texture: Texture2D) → void`

[particle_process_material.cpp, строка 1808](../source/scene/cd7d117372baf4.html#f40)

Записывает значение свойства `emission_point_texture`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-756c148eab7325"></a>

### `get_emission_point_texture() → Texture2D`

[particle_process_material.cpp, строка 1889](../source/scene/cd7d117372baf4.html#f53)

Возвращает значение свойства `emission_point_texture`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-7f5a4467f16698"></a>

### `set_emission_normal_texture(texture: Texture2D) → void`

[particle_process_material.cpp, строка 1814](../source/scene/cd7d117372baf4.html#f41)

Записывает значение свойства `emission_normal_texture`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-76ba7a013c581c"></a>

### `get_emission_normal_texture() → Texture2D`

[particle_process_material.cpp, строка 1893](../source/scene/cd7d117372baf4.html#f54)

Возвращает значение свойства `emission_normal_texture`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-e933af3f301e44"></a>

### `set_emission_color_texture(texture: Texture2D) → void`

[particle_process_material.cpp, строка 1820](../source/scene/cd7d117372baf4.html#f42)

Записывает значение свойства `emission_color_texture`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-43ad10ed769868"></a>

### `get_emission_color_texture() → Texture2D`

[particle_process_material.cpp, строка 1897](../source/scene/cd7d117372baf4.html#f55)

Возвращает значение свойства `emission_color_texture`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-5b2ca1ea83de0a"></a>

### `set_emission_point_count(point_count: int) → void`

[particle_process_material.cpp, строка 1827](../source/scene/cd7d117372baf4.html#f43)

Записывает значение свойства `emission_point_count`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-9b548eea4166ec"></a>

### `get_emission_point_count() → int`

[particle_process_material.cpp, строка 1901](../source/scene/cd7d117372baf4.html#f56)

Возвращает значение свойства `emission_point_count`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-8013db6c4117c3"></a>

### `set_emission_ring_axis(axis: Vector3) → void`

[particle_process_material.cpp, строка 1832](../source/scene/cd7d117372baf4.html#f44)

Записывает значение свойства `emission_ring_axis`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-1eb75bf0fba348"></a>

### `get_emission_ring_axis() → Vector3`

[particle_process_material.cpp, строка 1905](../source/scene/cd7d117372baf4.html#f57)

Возвращает значение свойства `emission_ring_axis`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-bd0297999c768f"></a>

### `set_emission_ring_height(height: float) → void`

[particle_process_material.cpp, строка 1840](../source/scene/cd7d117372baf4.html#f45)

Записывает значение свойства `emission_ring_height`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-4e747ea750f5ba"></a>

### `get_emission_ring_height() → float`

[particle_process_material.cpp, строка 1909](../source/scene/cd7d117372baf4.html#f58)

Возвращает значение свойства `emission_ring_height`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-ec5b3ba904b2dd"></a>

### `set_emission_ring_radius(radius: float) → void`

[particle_process_material.cpp, строка 1848](../source/scene/cd7d117372baf4.html#f46)

Записывает значение свойства `emission_ring_radius`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-664eb1fdfba05a"></a>

### `get_emission_ring_radius() → float`

[particle_process_material.cpp, строка 1913](../source/scene/cd7d117372baf4.html#f59)

Возвращает значение свойства `emission_ring_radius`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-f8818e151360df"></a>

### `set_emission_ring_inner_radius(inner_radius: float) → void`

[particle_process_material.cpp, строка 1856](../source/scene/cd7d117372baf4.html#f47)

Записывает значение свойства `emission_ring_inner_radius`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-f59329ddc467d3"></a>

### `get_emission_ring_inner_radius() → float`

[particle_process_material.cpp, строка 1917](../source/scene/cd7d117372baf4.html#f60)

Возвращает значение свойства `emission_ring_inner_radius`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-e1804412433c15"></a>

### `set_emission_ring_cone_angle(cone_angle: float) → void`

[particle_process_material.cpp, строка 1864](../source/scene/cd7d117372baf4.html#f48)

Записывает значение свойства `emission_ring_cone_angle`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-049ab32e4aa20c"></a>

### `get_emission_ring_cone_angle() → float`

[particle_process_material.cpp, строка 1921](../source/scene/cd7d117372baf4.html#f61)

Возвращает значение свойства `emission_ring_cone_angle`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-aa05fa4c4d3ff1"></a>

### `set_emission_shape_offset(emission_shape_offset: Vector3) → void`

[particle_process_material.cpp, строка 1925](../source/scene/cd7d117372baf4.html#f62)

Записывает значение свойства `emission_shape_offset`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-621195de040816"></a>

### `get_emission_shape_offset() → Vector3`

[particle_process_material.cpp, строка 1933](../source/scene/cd7d117372baf4.html#f63)

Возвращает значение свойства `emission_shape_offset`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-d26ded53620f79"></a>

### `set_emission_shape_scale(emission_shape_scale: Vector3) → void`

[particle_process_material.cpp, строка 1937](../source/scene/cd7d117372baf4.html#f64)

Записывает значение свойства `emission_shape_scale`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-5add7dcfd5cbc8"></a>

### `get_emission_shape_scale() → Vector3`

[particle_process_material.cpp, строка 1945](../source/scene/cd7d117372baf4.html#f65)

Возвращает значение свойства `emission_shape_scale`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-5a6f4b0113d1b1"></a>

### `get_turbulence_enabled() → bool`

[particle_process_material.cpp, строка 2071](../source/scene/cd7d117372baf4.html#f88)

Возвращает значение свойства `turbulence_enabled`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-eefd33856802d7"></a>

### `set_turbulence_enabled(turbulence_enabled: bool) → void`

[particle_process_material.cpp, строка 2064](../source/scene/cd7d117372baf4.html#f87)

Записывает значение свойства `turbulence_enabled`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-5e2b08b9df4d10"></a>

### `get_turbulence_noise_strength() → float`

[particle_process_material.cpp, строка 2080](../source/scene/cd7d117372baf4.html#f90)

Возвращает значение свойства `turbulence_noise_strength`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-24f58dc8fb3679"></a>

### `set_turbulence_noise_strength(turbulence_noise_strength: float) → void`

[particle_process_material.cpp, строка 2075](../source/scene/cd7d117372baf4.html#f89)

Записывает значение свойства `turbulence_noise_strength`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-659511bc6911d4"></a>

### `get_turbulence_noise_scale() → float`

[particle_process_material.cpp, строка 2094](../source/scene/cd7d117372baf4.html#f92)

Возвращает значение свойства `turbulence_noise_scale`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-ad2653f18bb1a1"></a>

### `set_turbulence_noise_scale(turbulence_noise_scale: float) → void`

[particle_process_material.cpp, строка 2084](../source/scene/cd7d117372baf4.html#f91)

Записывает значение свойства `turbulence_noise_scale`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-8ed9ef49b7871d"></a>

### `get_turbulence_noise_speed_random() → float`

[particle_process_material.cpp, строка 2103](../source/scene/cd7d117372baf4.html#f94)

Возвращает значение свойства `turbulence_noise_speed_random`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-78ddaad42b12ff"></a>

### `set_turbulence_noise_speed_random(turbulence_noise_speed_random: float) → void`

[particle_process_material.cpp, строка 2098](../source/scene/cd7d117372baf4.html#f93)

Записывает значение свойства `turbulence_noise_speed_random`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-39602b9a89f75e"></a>

### `get_turbulence_noise_speed() → Vector3`

[particle_process_material.cpp, строка 2112](../source/scene/cd7d117372baf4.html#f96)

Возвращает значение свойства `turbulence_noise_speed`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-f2b338afef099d"></a>

### `set_turbulence_noise_speed(turbulence_noise_speed: Vector3) → void`

[particle_process_material.cpp, строка 2107](../source/scene/cd7d117372baf4.html#f95)

Записывает значение свойства `turbulence_noise_speed`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-a793c60c8d7c2c"></a>

### `get_gravity() → Vector3`

[particle_process_material.cpp, строка 2125](../source/scene/cd7d117372baf4.html#f98)

Возвращает значение свойства `gravity`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-4b60dc9516075c"></a>

### `set_gravity(accel_vec: Vector3) → void`

[particle_process_material.cpp, строка 2116](../source/scene/cd7d117372baf4.html#f97)

Записывает значение свойства `gravity`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-aeafc4d304a606"></a>

### `set_lifetime_randomness(randomness: float) → void`

[particle_process_material.cpp, строка 2129](../source/scene/cd7d117372baf4.html#f99)

Записывает значение свойства `lifetime_randomness`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-16f4cdb9a465e8"></a>

### `get_lifetime_randomness() → float`

[particle_process_material.cpp, строка 2134](../source/scene/cd7d117372baf4.html#f100)

Возвращает значение свойства `lifetime_randomness`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-0b50bdd0918771"></a>

### `get_sub_emitter_mode() → enum::ParticleProcessMaterial.SubEmitterMode`

[particle_process_material.cpp, строка 2292](../source/scene/cd7d117372baf4.html#f105)

Возвращает значение свойства `sub_emitter_mode`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-2040ce10289dae"></a>

### `set_sub_emitter_mode(mode: enum::ParticleProcessMaterial.SubEmitterMode) → void`

[particle_process_material.cpp, строка 2283](../source/scene/cd7d117372baf4.html#f104)

Записывает значение свойства `sub_emitter_mode`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-6788155f6b3a2f"></a>

### `get_sub_emitter_frequency() → float`

[particle_process_material.cpp, строка 2301](../source/scene/cd7d117372baf4.html#f107)

Возвращает значение свойства `sub_emitter_frequency`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-cb316a470bb9d9"></a>

### `set_sub_emitter_frequency(hz: float) → void`

[particle_process_material.cpp, строка 2296](../source/scene/cd7d117372baf4.html#f106)

Записывает значение свойства `sub_emitter_frequency`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-8f77a113c9fea9"></a>

### `get_sub_emitter_amount_at_end() → int`

[particle_process_material.cpp, строка 2310](../source/scene/cd7d117372baf4.html#f109)

Возвращает значение свойства `sub_emitter_amount_at_end`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-8add92e4492d5c"></a>

### `set_sub_emitter_amount_at_end(amount: int) → void`

[particle_process_material.cpp, строка 2305](../source/scene/cd7d117372baf4.html#f108)

Записывает значение свойства `sub_emitter_amount_at_end`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-4bd6857b9c1924"></a>

### `get_sub_emitter_amount_at_collision() → int`

[particle_process_material.cpp, строка 2319](../source/scene/cd7d117372baf4.html#f111)

Возвращает значение свойства `sub_emitter_amount_at_collision`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-3b06f24f9ffc7f"></a>

### `set_sub_emitter_amount_at_collision(amount: int) → void`

[particle_process_material.cpp, строка 2314](../source/scene/cd7d117372baf4.html#f110)

Записывает значение свойства `sub_emitter_amount_at_collision`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-5bbce91144966d"></a>

### `get_sub_emitter_amount_at_start() → int`

[particle_process_material.cpp, строка 2328](../source/scene/cd7d117372baf4.html#f113)

Возвращает значение свойства `sub_emitter_amount_at_start`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-54c0ac128bb9a8"></a>

### `set_sub_emitter_amount_at_start(amount: int) → void`

[particle_process_material.cpp, строка 2323](../source/scene/cd7d117372baf4.html#f112)

Записывает значение свойства `sub_emitter_amount_at_start`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-2d1a183019d9ce"></a>

### `get_sub_emitter_keep_velocity() → bool`

[particle_process_material.cpp, строка 2336](../source/scene/cd7d117372baf4.html#f115)

Возвращает значение свойства `sub_emitter_keep_velocity`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-53f71a2caae6ed"></a>

### `set_sub_emitter_keep_velocity(enable: bool) → void`

[particle_process_material.cpp, строка 2332](../source/scene/cd7d117372baf4.html#f114)

Записывает значение свойства `sub_emitter_keep_velocity`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-dc4c8f6da38bac"></a>

### `set_attractor_interaction_enabled(enabled: bool) → void`

[particle_process_material.cpp, строка 2340](../source/scene/cd7d117372baf4.html#f116)

Записывает значение свойства `attractor_interaction_enabled`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-80428b66ebe299"></a>

### `is_attractor_interaction_enabled() → bool`

[particle_process_material.cpp, строка 2345](../source/scene/cd7d117372baf4.html#f117)

Возвращает значение свойства `attractor_interaction_enabled`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-9ec30149dec5a3"></a>

### `set_collision_mode(mode: enum::ParticleProcessMaterial.CollisionMode) → void`

[particle_process_material.cpp, строка 2349](../source/scene/cd7d117372baf4.html#f118)

Записывает значение свойства `collision_mode`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-11ec3430b801be"></a>

### `get_collision_mode() → enum::ParticleProcessMaterial.CollisionMode`

[particle_process_material.cpp, строка 2355](../source/scene/cd7d117372baf4.html#f119)

Возвращает значение свойства `collision_mode`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-d5e2b3382527ce"></a>

### `set_collision_use_scale(radius: bool) → void`

[particle_process_material.cpp, строка 2359](../source/scene/cd7d117372baf4.html#f120)

Записывает значение свойства `collision_use_scale`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-1a78efd778368b"></a>

### `is_collision_using_scale() → bool`

[particle_process_material.cpp, строка 2364](../source/scene/cd7d117372baf4.html#f121)

Возвращает значение свойства `collision_use_scale`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-8773ac798a7cbd"></a>

### `set_collision_friction(friction: float) → void`

[particle_process_material.cpp, строка 2368](../source/scene/cd7d117372baf4.html#f122)

Записывает значение свойства `collision_friction`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-2641a5eba85a09"></a>

### `get_collision_friction() → float`

[particle_process_material.cpp, строка 2373](../source/scene/cd7d117372baf4.html#f123)

Возвращает значение свойства `collision_friction`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-d55bbbcce1514e"></a>

### `set_collision_bounce(bounce: float) → void`

[particle_process_material.cpp, строка 2377](../source/scene/cd7d117372baf4.html#f124)

Записывает значение свойства `collision_bounce`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-23fee5fee288d2"></a>

### `get_collision_bounce() → float`

[particle_process_material.cpp, строка 2382](../source/scene/cd7d117372baf4.html#f125)

Возвращает значение свойства `collision_bounce`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-71968412b4b025"></a>

### `set_using_rotation_velocity_3d(use_rotation_velocity_3d: bool) → void`

Записывает значение свойства `use_rotation_velocity_3d`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-0db43248aa7cfc"></a>

### `is_using_rotation_velocity_3d() → bool`

[particle_process_material.cpp, строка 2030](../source/scene/cd7d117372baf4.html#f80)

Возвращает значение свойства `use_rotation_velocity_3d`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-3987a7c8dc32c6"></a>

### `set_rotation_velocity_3d_max(rotation_velocity_3d_max: Vector3) → void`

[particle_process_material.cpp, строка 2043](../source/scene/cd7d117372baf4.html#f83)

Записывает значение свойства `rotation_velocity_3d_max`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-cf0885065800cd"></a>

### `get_rotation_velocity_3d_max() → Vector3`

[particle_process_material.cpp, строка 2048](../source/scene/cd7d117372baf4.html#f84)

Возвращает значение свойства `rotation_velocity_3d_max`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-3292ab52887ecd"></a>

### `set_rotation_velocity_3d_min(rotation_velocity_3d_min: Vector3) → void`

[particle_process_material.cpp, строка 2034](../source/scene/cd7d117372baf4.html#f81)

Записывает значение свойства `rotation_velocity_3d_min`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-82e2cc4616583b"></a>

### `get_rotation_velocity_3d_min() → Vector3`

[particle_process_material.cpp, строка 2039](../source/scene/cd7d117372baf4.html#f82)

Возвращает значение свойства `rotation_velocity_3d_min`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-617d2894dc2859"></a>

### `set_rotation_velocity_3d_curve(rotation_velocity_3d_curve: Texture2D) → void`

[particle_process_material.cpp, строка 2052](../source/scene/cd7d117372baf4.html#f85)

Записывает значение свойства `rotation_velocity_3d_curve`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-4d1b44e9481e23"></a>

### `get_rotation_velocity_3d_curve() → Texture2D`

[particle_process_material.cpp, строка 2060](../source/scene/cd7d117372baf4.html#f86)

Возвращает значение свойства `rotation_velocity_3d_curve`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/resources/particle_process_material.cpp](../source/scene/cd7d117372baf4.html)
- [scene/resources/particle_process_material.h](../source/scene/6b4ba605bfd6f4.html)
