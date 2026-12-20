# CharacterBody3D

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [PhysicsBody3D](type-PhysicsBody3D.md) → [CollisionObject3D](type-CollisionObject3D.md) → [Node3D](type-Node3D.md) → [Node](type-Node.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/CharacterBody3D.xml)

Трехмерное физическое тело, специально разработанное для персонажей, перемещаемых по сценарию.

[CharacterBody3D](type-CharacterBody3D.md) — это специализированный класс для физических тел, которые должны контролироваться пользователем. Они вообще не подвержены влиянию физики, но влияют на другие физические тела на своем пути. Они в основном используются для предоставления высокоуровневого API для перемещения объектов с обнаружением стен и склонов (метод `move_and_slide`) в дополнение к общему обнаружению столкновений, предоставляемому `PhysicsBody3D.move_and_collide`. Это делает его полезным для высоконастраиваемых физических тел, которые должны двигаться определенным образом и сталкиваться с миром, как это часто бывает с персонажами, контролируемыми пользователем.
Для игровых объектов, которые не требуют сложного движения или обнаружения столкновений, таких как движущиеся платформы, [AnimatableBody3D](type-AnimatableBody3D.md) проще в настройке.

core · Создание экземпляра через ClassDB доступно

## Руководства

- [Physics introduction](../manual/tutorials/physics/physics_introduction.html)
- [Troubleshooting physics issues](../manual/tutorials/physics/troubleshooting_physics_issues.html)
- [Kinematic character (2D)](../manual/tutorials/physics/kinematic_character_2d.html)
- [3D Kinematic Character Demo](https://godotengine.org/asset-library/asset/2739)
- [3D Platformer Demo](https://godotengine.org/asset-library/asset/2748)
- [3D Voxel Demo](https://godotengine.org/asset-library/asset/2755)
- [Third Person Shooter (TPS) Demo](https://godotengine.org/asset-library/asset/2710)

## Методы

<a id="entry-c05913d17f174b"></a>

### `apply_floor_snap() → void`

[character_body_3d.cpp, строка 459](../source/scene/5d98701a09fd29.html#f3)

Позволяет вручную применить привязку к полу независимо от скорости тела. Эта функция ничего не делает, когда `is_on_floor` возвращает `true`.

<a id="entry-e039c045847542"></a>

### `get_floor_angle(up_direction: Vector3 = Vector3(0, 1, 0)) → float`

[character_body_3d.cpp, строка 699](../source/scene/5d98701a09fd29.html#f23)

Модификаторы `const`

Возвращает угол столкновения пола в последней точке столкновения в соответствии с `up_direction`, который по умолчанию равен `Vector3.UP`. Это значение всегда положительно и действительно только после вызова `move_and_slide` и когда `is_on_floor` возвращает `true`.

<a id="entry-67b3b17e4ded31"></a>

### `get_floor_normal() → Vector3`

[character_body_3d.cpp, строка 679](../source/scene/5d98701a09fd29.html#f18)

Модификаторы `const`

Возвращает нормаль столкновения пола в последней точке столкновения. Действительно только после вызова `move_and_slide` и когда `is_on_floor` возвращает `true`.
**Предупреждение:** Нормаль столкновения не всегда совпадает с нормалью поверхности.

<a id="entry-d6b88d586bd6d6"></a>

### `get_last_motion() → Vector3`

[character_body_3d.cpp, строка 687](../source/scene/5d98701a09fd29.html#f20)

Модификаторы `const`

Возвращает последнее движение, примененное к [CharacterBody3D](type-CharacterBody3D.md) во время последнего вызова `move_and_slide`. Движение может быть разделено на несколько движений, когда происходит скольжение, и этот метод возвращает последнее, что полезно для получения текущего направления движения.

<a id="entry-565f304e7dbe61"></a>

### `get_last_slide_collision() → KinematicCollision3D`

Возвращает [KinematicCollision3D](type-KinematicCollision3D.md), если произошло столкновение. Возвращаемое значение содержит информацию о последнем столкновении, произошедшем во время последнего вызова метода `move_and_slide`. Возвращает `null`, если столкновения не произошло. См. также `get_slide_collision`.

<a id="entry-da30026f600063"></a>

### `get_platform_angular_velocity() → Vector3`

[character_body_3d.cpp, строка 708](../source/scene/5d98701a09fd29.html#f25)

Модификаторы `const`

Возвращает угловую скорость платформы в последней точке столкновения. Действует только после вызова `move_and_slide`.

<a id="entry-13a5762841769b"></a>

### `get_platform_velocity() → Vector3`

[character_body_3d.cpp, строка 704](../source/scene/5d98701a09fd29.html#f24)

Модификаторы `const`

Возвращает линейную скорость платформы в последней точке столкновения. Действительно только после вызова `move_and_slide`.

<a id="entry-50fc13b3a84ff5"></a>

### `get_position_delta() → Vector3`

[character_body_3d.cpp, строка 691](../source/scene/5d98701a09fd29.html#f21)

Модификаторы `const`

Возвращает перемещение (дельту положения), произошедшее во время последнего вызова `move_and_slide`.

<a id="entry-b88a50d6712b31"></a>

### `get_real_velocity() → Vector3`

[character_body_3d.cpp, строка 695](../source/scene/5d98701a09fd29.html#f22)

Модификаторы `const`

Возвращает текущую реальную скорость с момента последнего вызова `move_and_slide`. Например, когда вы поднимаетесь по склону, вы будете двигаться по диагонали, даже если скорость горизонтальная. Этот метод возвращает диагональное движение, в отличие от `velocity`, который возвращает запрошенную скорость.

<a id="entry-c2914eef2ad8d6"></a>

### `get_slide_collision(slide_idx: int) → KinematicCollision3D`

[character_body_3d.cpp, строка 720](../source/scene/5d98701a09fd29.html#f28)

Возвращает [KinematicCollision3D](type-KinematicCollision3D.md), содержащий информацию о столкновении, произошедшем во время последнего вызова метода `move_and_slide`. Поскольку тело может столкнуться несколько раз за один вызов `move_and_slide`, необходимо указать индекс столкновения в диапазоне от 0 до (`get_slide_collision_count` - 1). См. также `get_last_slide_collision`.

<a id="entry-d81c58b4c5e73e"></a>

### `get_slide_collision_count() → int`

[character_body_3d.cpp, строка 716](../source/scene/5d98701a09fd29.html#f27)

Модификаторы `const`

Возвращает количество столкновений тела и изменение его направления во время последнего вызова `move_and_slide`.

<a id="entry-c5c1dce2d521a0"></a>

### `get_wall_normal() → Vector3`

[character_body_3d.cpp, строка 683](../source/scene/5d98701a09fd29.html#f19)

Модификаторы `const`

Возвращает нормаль столкновения стены в последней точке столкновения. Действительно только после вызова `move_and_slide` и когда `is_on_wall` возвращает `true`.
**Предупреждение:** Нормаль столкновения не всегда совпадает с нормалью поверхности.

<a id="entry-8165e2e6c6f3b6"></a>

### `is_on_ceiling() → bool`

[character_body_3d.cpp, строка 671](../source/scene/5d98701a09fd29.html#f16)

Модификаторы `const`

Возвращает `true`, если тело столкнулось с потолком при последнем вызове `move_and_slide`. В противном случае возвращает `false`. `up_direction` и `floor_max_angle` используются для определения того, является ли поверхность «потолком» или нет.

<a id="entry-043cca4d2e444a"></a>

### `is_on_ceiling_only() → bool`

[character_body_3d.cpp, строка 675](../source/scene/5d98701a09fd29.html#f17)

Модификаторы `const`

Возвращает `true`, если тело столкнулось только с потолком при последнем вызове `move_and_slide`. В противном случае возвращает `false`. `up_direction` и `floor_max_angle` используются для определения того, является ли поверхность «потолком» или нет.

<a id="entry-281e9b9375bc21"></a>

### `is_on_floor() → bool`

[character_body_3d.cpp, строка 655](../source/scene/5d98701a09fd29.html#f12)

Модификаторы `const`

Возвращает `true`, если тело столкнулось с полом при последнем вызове `move_and_slide`. В противном случае возвращает `false`. `up_direction` и `floor_max_angle` используются для определения того, является ли поверхность «полом» или нет.

<a id="entry-7160523f4ef992"></a>

### `is_on_floor_only() → bool`

[character_body_3d.cpp, строка 659](../source/scene/5d98701a09fd29.html#f13)

Модификаторы `const`

Возвращает `true`, если тело столкнулось только с полом при последнем вызове `move_and_slide`. В противном случае возвращает `false`. `up_direction` и `floor_max_angle` используются для определения того, является ли поверхность «полом» или нет.

<a id="entry-65e76e7bfda9e1"></a>

### `is_on_wall() → bool`

[character_body_3d.cpp, строка 663](../source/scene/5d98701a09fd29.html#f14)

Модификаторы `const`

Возвращает `true`, если тело столкнулось со стеной при последнем вызове `move_and_slide`. В противном случае возвращает `false`. [Member up_direction] и `floor_max_angle` используются для определения того, является ли поверхность «стеной» или нет.

<a id="entry-c9ff12571b2d35"></a>

### `is_on_wall_only() → bool`

[character_body_3d.cpp, строка 667](../source/scene/5d98701a09fd29.html#f15)

Модификаторы `const`

Возвращает `true`, если тело столкнулось только со стеной при последнем вызове `move_and_slide`. В противном случае возвращает `false`. [Member up_direction] и `floor_max_angle` используются для определения того, является ли поверхность «стеной» или нет.

<a id="entry-d3f5a2a1b4e5b1"></a>

### `move_and_slide() → bool`

[character_body_3d.cpp, строка 43](../source/scene/5d98701a09fd29.html#f0)

Перемещает тело на основе `speed`. При столкновении с другим телом оно будет скользить вдоль другого тела, а не останавливаться немедленно. В случие других тел — [CharacterBody3D](type-CharacterBody3D.md) или [RigidBody3D](type-RigidBody3D.md), оно также будет подвержено влиянию движения другого тела. Это можно использовать для создания движущихся и вращающихся платформ, а также для того, чтобы узлы толкали другие узлы.
Этот метод следует использовать в `Node._physics_process` (или в методе, вызываемом `Node._physics_process`), так как он автоматически использует значение `delta` шага физики в расчётах. В противном случае моделирование будет выполняться с неверной скоростью.
Изменяет `velocity`, если произошло скользящее столкновение. Чтобы получить последнее столкновение, вызовите `get_last_slide_collision`. Для получения более подробной информации о произошедших столкновениях используйте `get_slide_collision`. 
При касании телом движущейся платформы скорость платформы автоматически добавляется к движению тела. Если столкновение происходит из-за движения платформы, оно всегда будет первым в списке столкновений при скольжении.
Возвращает `true`, если тело столкнулось, в противном случае возвращает `false`.

## Свойства

<a id="entry-3df3b66192d3cb"></a>

### `floor_block_on_wall`

Тип `bool` · Запись `set_floor_block_on_wall_enabled` · Чтение `is_floor_block_on_wall_enabled` · По умолчанию `true`

Если `true`, тело сможет двигаться только по полу. Эта опция исключает возможность ходить по стенам, однако позволяет скользить по ним.

<a id="entry-e75cc38a751ed8"></a>

### `floor_constant_speed`

Тип `bool` · Запись `set_floor_constant_speed_enabled` · Чтение `is_floor_constant_speed_enabled` · По умолчанию `false`

Если `false` (по умолчанию), тело будет двигаться быстрее на спусках и медленнее на подъемах.
Если `true`, тело всегда будет двигаться с одинаковой скоростью на земле, независимо от уклона. Обратите внимание, что вам нужно использовать `floor_snap_length`, чтобы придерживаться спуска с постоянной скоростью.

<a id="entry-ad2535b3e0569d"></a>

### `floor_max_angle`

Тип `float` · Запись `set_floor_max_angle` · Чтение `get_floor_max_angle` · По умолчанию `0.7853982`

Максимальный угол (в радианах), при котором наклон все еще считается полом (или потолком), а не стеной, при вызове `move_and_slide`. Значение по умолчанию равно 45 градусам.

<a id="entry-41cbfd4376bec3"></a>

### `floor_snap_length`

Тип `float` · Запись `set_floor_snap_length` · Чтение `get_floor_snap_length` · По умолчанию `0.1`

Устанавливает расстояние привязки. Если установлено значение, отличное от `0.0`, тело остается прикрепленным к склонам при вызове `move_and_slide`. Вектор привязки определяется заданным расстоянием вдоль противоположного направления `up_direction`.
Пока вектор привязки находится в контакте с землей и тело движется против `up_direction`, тело будет оставаться прикрепленным к поверхности. Привязка не применяется, если тело движется вдоль `up_direction`, то есть оно содержит вертикальную скорость подъема, поэтому оно сможет оторваться от земли при прыжке или когда тело что-то толкает вверх. Если вы хотите применить привязку без учета скорости, используйте `apply_floor_snap`.

<a id="entry-da5cf859a4fc01"></a>

### `floor_stop_on_slope`

Тип `bool` · Запись `set_floor_stop_on_slope_enabled` · Чтение `is_floor_stop_on_slope_enabled` · По умолчанию `true`

Если `true`, тело не будет скользить по склонам при вызове `move_and_slide`, когда тело стоит на месте.
Если `false`, тело будет скользить по склонам пола, когда `velocity` прикладывает направленную вниз силу.

<a id="entry-523a76e2c3fe5a"></a>

### `max_slides`

Тип `int` · Запись `set_max_slides` · Чтение `get_max_slides` · По умолчанию `6`

Максимальное количество раз, которое тело может изменить направление, прежде чем оно остановится при вызове `move_and_slide`. Должно быть больше нуля.

<a id="entry-f5ac613b56e3ae"></a>

### `motion_mode`

Тип `int` · Запись `set_motion_mode` · Чтение `get_motion_mode` · Перечисление `CharacterBody3D.MotionMode` · По умолчанию `0`

Устанавливает режим движения, который определяет поведение `move_and_slide`.

<a id="entry-a60d07bfa26256"></a>

### `platform_floor_layers`

Тип `int` · Запись `set_platform_floor_layers` · Чтение `get_platform_floor_layers` · По умолчанию `4294967295`

Слои столкновений, которые будут включены для обнаружения тел пола, которые будут действовать как движущиеся платформы, за которыми будет следовать [CharacterBody3D](type-CharacterBody3D.md). По умолчанию все тела пола обнаруживаются и распространяют свою скорость.

<a id="entry-f5b2296e275cfe"></a>

### `platform_on_leave`

Тип `int` · Запись `set_platform_on_leave` · Чтение `get_platform_on_leave` · Перечисление `CharacterBody3D.PlatformOnLeave` · По умолчанию `0`

Устанавливает поведение, применяемое при покидании движущейся платформы. По умолчанию, для физической точности, при покидании применяется последняя скорость платформы.

<a id="entry-2360923e7838f1"></a>

### `platform_wall_layers`

Тип `int` · Запись `set_platform_wall_layers` · Чтение `get_platform_wall_layers` · По умолчанию `0`

Слои столкновений, которые будут включены для обнаружения тел стен, которые будут действовать как движущиеся платформы, за которыми будет следовать [CharacterBody3D](type-CharacterBody3D.md). По умолчанию все тела стен игнорируются.

<a id="entry-7aa46b10b5a62c"></a>

### `safe_margin`

Тип `float` · Запись `set_safe_margin` · Чтение `get_safe_margin` · По умолчанию `0.001`

Дополнительный запас используется для восстановления столкновений при вызове `move_and_slide`.
Если тело находится как минимум на таком расстоянии от другого тела, оно будет считать их сталкивающимися и будет оттолкнуто перед выполнением фактического движения.
Более высокое значение означает большую гибкость для обнаружения столкновений, что помогает последовательно обнаруживать стены и полы.
Более низкое значение заставляет алгоритм столкновений использовать более точное обнаружение, поэтому его можно использовать в случаях, когда требуется особая точность, например, в очень низком масштабе, чтобы избежать видимого дрожания, или для стабильности со стопкой тел персонажей.

<a id="entry-cee897d53d21b3"></a>

### `slide_on_ceiling`

Тип `bool` · Запись `set_slide_on_ceiling_enabled` · Чтение `is_slide_on_ceiling_enabled` · По умолчанию `true`

Если `true`, то при прыжке у потолка тело будет скользить, если `false` — остановится и упадет вертикально.

<a id="entry-c03973fec826b2"></a>

### `up_direction`

Тип `Vector3` · Запись `set_up_direction` · Чтение `get_up_direction` · По умолчанию `Vector3(0, 1, 0)`

Вектор, направленный вверх, используется для определения того, что является стеной, а что полом (или потолком) при вызове `move_and_slide`. По умолчанию `Vector3.UP`. Поскольку вектор будет нормализован, он не может быть равен `Vector3.ZERO`, если вы хотите, чтобы все столкновения были зарегистрированы как стены, рассмотрите возможность использования `MOTION_MODE_FLOATING` в качестве `motion_mode`.

<a id="entry-375e60fdcde7d1"></a>

### `velocity`

Тип `Vector3` · Запись `set_velocity` · Чтение `get_velocity` · По умолчанию `Vector3(0, 0, 0)`

Текущий вектор скорости (обычно в метрах в секунду), используемый и изменяемый во время вызовов метода `move_and_slide`.
**Примечание:** Распространенная ошибка — установка этого свойства равным желаемой скорости, умноженной на `delta`, что приводит к созданию вектора движения (обычно в метрах).

<a id="entry-4448956a191344"></a>

### `wall_min_slide_angle`

Тип `float` · Запись `set_wall_min_slide_angle` · Чтение `get_wall_min_slide_angle` · По умолчанию `0.2617994`

Минимальный угол (в радианах), под которым тело может скользить при столкновении со стеной. Значение по умолчанию равно 15 градусам. Когда `motion_mode` равно `MOTION_MODE_GROUNDED`, это влияет на движение только в том случае, если `floor_block_on_wall` равно `true`.

## Константы и перечисления

<a id="entry-b8c29d76cc1cd3"></a>

### `MOTION_MODE_GROUNDED`

Значение `0` · Перечисление `MotionMode`

Применять, когда важны понятия стен, потолка и пола. В этом режиме движение тела будет реагировать на наклоны (ускорение/замедление). Этот режим подходит для игр с приземлением, таких как платформеры.

<a id="entry-5f92cdbd72baa1"></a>

### `MOTION_MODE_FLOATING`

Значение `1` · Перечисление `MotionMode`

Применять, когда нет понятия пола или потолка. Все столкновения будут сообщаться как `on_wall`. В этом режиме при скольжении скорость всегда будет постоянной. Этот режим подходит для игр без земли, например, космических игр.

<a id="entry-beb0c5ce652ba2"></a>

### `PLATFORM_ON_LEAVE_ADD_VELOCITY`

Значение `0` · Перечисление `PlatformOnLeave`

Добавьте последнюю скорость платформы к `velocity`, когда вы покидаете движущуюся платформу.

<a id="entry-ccdf88277757c8"></a>

### `PLATFORM_ON_LEAVE_ADD_UPWARD_VELOCITY`

Значение `1` · Перечисление `PlatformOnLeave`

Добавьте последнюю скорость платформы к `velocity`, когда вы покидаете движущуюся платформу, но любое движение вниз игнорируется. Полезно сохранять полную высоту прыжка, даже когда платформа движется вниз.

<a id="entry-5349cf33ebfe30"></a>

### `PLATFORM_ON_LEAVE_DO_NOTHING`

Значение `2` · Перечисление `PlatformOnLeave`

Покидая платформу, не предпринимайте никаких действий.

## Дополнительные методы в дампе Windows

<a id="entry-8e17f1473b9303"></a>

### `set_velocity(velocity: Vector3) → void`

[character_body_3d.cpp, строка 651](../source/scene/5d98701a09fd29.html#f11)

Записывает значение свойства `velocity`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-b62e50cf8da5ce"></a>

### `get_velocity() → Vector3`

[character_body_3d.cpp, строка 647](../source/scene/5d98701a09fd29.html#f10)

Возвращает значение свойства `velocity`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-37a5712cb633d7"></a>

### `set_safe_margin(margin: float) → void`

[character_body_3d.cpp, строка 639](../source/scene/5d98701a09fd29.html#f8)

Записывает значение свойства `safe_margin`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-dd094ad0fca851"></a>

### `get_safe_margin() → float`

[character_body_3d.cpp, строка 643](../source/scene/5d98701a09fd29.html#f9)

Возвращает значение свойства `safe_margin`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-c009f615001e25"></a>

### `is_floor_stop_on_slope_enabled() → bool`

[character_body_3d.cpp, строка 748](../source/scene/5d98701a09fd29.html#f31)

Возвращает значение свойства `floor_stop_on_slope`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-e412c696332481"></a>

### `set_floor_stop_on_slope_enabled(enabled: bool) → void`

[character_body_3d.cpp, строка 752](../source/scene/5d98701a09fd29.html#f32)

Записывает значение свойства `floor_stop_on_slope`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-3e62b97f609df8"></a>

### `set_floor_constant_speed_enabled(enabled: bool) → void`

[character_body_3d.cpp, строка 760](../source/scene/5d98701a09fd29.html#f34)

Записывает значение свойства `floor_constant_speed`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-7a03df563975bc"></a>

### `is_floor_constant_speed_enabled() → bool`

[character_body_3d.cpp, строка 756](../source/scene/5d98701a09fd29.html#f33)

Возвращает значение свойства `floor_constant_speed`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-0de979edf955d7"></a>

### `set_floor_block_on_wall_enabled(enabled: bool) → void`

[character_body_3d.cpp, строка 768](../source/scene/5d98701a09fd29.html#f36)

Записывает значение свойства `floor_block_on_wall`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-bf5c6f5a77f2bb"></a>

### `is_floor_block_on_wall_enabled() → bool`

[character_body_3d.cpp, строка 764](../source/scene/5d98701a09fd29.html#f35)

Возвращает значение свойства `floor_block_on_wall`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-7bbbbaa245a651"></a>

### `set_slide_on_ceiling_enabled(enabled: bool) → void`

[character_body_3d.cpp, строка 776](../source/scene/5d98701a09fd29.html#f38)

Записывает значение свойства `slide_on_ceiling`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-16fe6e2b82e857"></a>

### `is_slide_on_ceiling_enabled() → bool`

[character_body_3d.cpp, строка 772](../source/scene/5d98701a09fd29.html#f37)

Возвращает значение свойства `slide_on_ceiling`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-99598b7a0f2571"></a>

### `set_platform_floor_layers(exclude_layer: int) → void`

[character_body_3d.cpp, строка 784](../source/scene/5d98701a09fd29.html#f40)

Записывает значение свойства `platform_floor_layers`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-56f53e1b30ccb0"></a>

### `get_platform_floor_layers() → int`

[character_body_3d.cpp, строка 780](../source/scene/5d98701a09fd29.html#f39)

Возвращает значение свойства `platform_floor_layers`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-8dfdbe2d7ef2ad"></a>

### `set_platform_wall_layers(exclude_layer: int) → void`

[character_body_3d.cpp, строка 792](../source/scene/5d98701a09fd29.html#f42)

Записывает значение свойства `platform_wall_layers`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-c8e45a8d0d33cb"></a>

### `get_platform_wall_layers() → int`

[character_body_3d.cpp, строка 788](../source/scene/5d98701a09fd29.html#f41)

Возвращает значение свойства `platform_wall_layers`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-b0ee3710bcbe75"></a>

### `get_max_slides() → int`

[character_body_3d.cpp, строка 812](../source/scene/5d98701a09fd29.html#f47)

Возвращает значение свойства `max_slides`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-c55834b132f73f"></a>

### `set_max_slides(max_slides: int) → void`

[character_body_3d.cpp, строка 816](../source/scene/5d98701a09fd29.html#f48)

Записывает значение свойства `max_slides`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-7d5cc7cf224ff0"></a>

### `get_floor_max_angle() → float`

[character_body_3d.cpp, строка 821](../source/scene/5d98701a09fd29.html#f49)

Возвращает значение свойства `floor_max_angle`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-b29f9f1f800d49"></a>

### `set_floor_max_angle(radians: float) → void`

[character_body_3d.cpp, строка 825](../source/scene/5d98701a09fd29.html#f50)

Записывает значение свойства `floor_max_angle`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-c2a36d7cac4ba1"></a>

### `get_floor_snap_length() → float`

[character_body_3d.cpp, строка 829](../source/scene/5d98701a09fd29.html#f51)

Возвращает значение свойства `floor_snap_length`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-efbc18ad4cfb09"></a>

### `set_floor_snap_length(floor_snap_length: float) → void`

[character_body_3d.cpp, строка 833](../source/scene/5d98701a09fd29.html#f52)

Записывает значение свойства `floor_snap_length`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-b66c901969f753"></a>

### `get_wall_min_slide_angle() → float`

[character_body_3d.cpp, строка 838](../source/scene/5d98701a09fd29.html#f53)

Возвращает значение свойства `wall_min_slide_angle`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-1b6aeffd0f2121"></a>

### `set_wall_min_slide_angle(radians: float) → void`

[character_body_3d.cpp, строка 842](../source/scene/5d98701a09fd29.html#f54)

Записывает значение свойства `wall_min_slide_angle`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-7c85a839b6a304"></a>

### `get_up_direction() → Vector3`

[character_body_3d.cpp, строка 846](../source/scene/5d98701a09fd29.html#f55)

Возвращает значение свойства `up_direction`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-d49c1b65e00020"></a>

### `set_up_direction(up_direction: Vector3) → void`

[character_body_3d.cpp, строка 850](../source/scene/5d98701a09fd29.html#f56)

Записывает значение свойства `up_direction`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-b8da98d23aae19"></a>

### `set_motion_mode(mode: enum::CharacterBody3D.MotionMode) → void`

[character_body_3d.cpp, строка 796](../source/scene/5d98701a09fd29.html#f43)

Записывает значение свойства `motion_mode`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-ed8ba4ce68102b"></a>

### `get_motion_mode() → enum::CharacterBody3D.MotionMode`

[character_body_3d.cpp, строка 800](../source/scene/5d98701a09fd29.html#f44)

Возвращает значение свойства `motion_mode`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-a38615e3f8113a"></a>

### `set_platform_on_leave(on_leave_apply_velocity: enum::CharacterBody3D.PlatformOnLeave) → void`

[character_body_3d.cpp, строка 804](../source/scene/5d98701a09fd29.html#f45)

Записывает значение свойства `platform_on_leave`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-77558705cb8dbb"></a>

### `get_platform_on_leave() → enum::CharacterBody3D.PlatformOnLeave`

[character_body_3d.cpp, строка 808](../source/scene/5d98701a09fd29.html#f46)

Возвращает значение свойства `platform_on_leave`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/3d/physics/character_body_3d.cpp](../source/scene/5d98701a09fd29.html)
