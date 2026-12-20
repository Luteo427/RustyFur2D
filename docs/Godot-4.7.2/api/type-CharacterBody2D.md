# CharacterBody2D

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [PhysicsBody2D](type-PhysicsBody2D.md) → [CollisionObject2D](type-CollisionObject2D.md) → [Node2D](type-Node2D.md) → [CanvasItem](type-CanvasItem.md) → [Node](type-Node.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/CharacterBody2D.xml)

Двухмерное физическое тело, специально предназначенное для персонажей, перемещаемых по сценарию.

[CharacterBody2D](type-CharacterBody2D.md) — это специализированный класс для физических тел, которые должны контролироваться пользователем. Они вообще не подвержены влиянию физики, но влияют на другие физические тела на своем пути. Они в основном используются для предоставления высокоуровневого API для перемещения объектов с обнаружением стен и наклонов (метод `move_and_slide`) в дополнение к общему обнаружению столкновений, предоставляемому `PhysicsBody2D.move_and_collide`. Это делает его полезным для высоконастраиваемых физических тел, которые должны двигаться определенным образом и сталкиваться с миром, как это часто бывает с персонажами, контролируемыми пользователем.
Для игровых объектов, которые не требуют сложного движения или обнаружения столкновений, таких как движущиеся платформы, [AnimatableBody2D](type-AnimatableBody2D.md) проще в настройке.

core · Создание экземпляра через ClassDB доступно

## Руководства

- [Physics introduction](../manual/tutorials/physics/physics_introduction.html)
- [Troubleshooting physics issues](../manual/tutorials/physics/troubleshooting_physics_issues.html)
- [Kinematic character (2D)](../manual/tutorials/physics/kinematic_character_2d.html)
- [Using CharacterBody2D](../manual/tutorials/physics/using_character_body_2d.html)
- [2D Kinematic Character Demo](https://godotengine.org/asset-library/asset/2719)
- [2D Platformer Demo](https://godotengine.org/asset-library/asset/2727)

## Методы

<a id="entry-c05913d17f174b"></a>

### `apply_floor_snap() → void`

[character_body_2d.cpp, строка 337](../source/scene/4ab64a787446b3.html#f3)

Позволяет вручную применить привязку к полу независимо от скорости тела. Эта функция ничего не делает, когда `is_on_floor` возвращает `true`.

<a id="entry-f8b70c4ebc7ba1"></a>

### `get_floor_angle(up_direction: Vector2 = Vector2(0, -1)) → float`

[character_body_2d.cpp, строка 499](../source/scene/4ab64a787446b3.html#f22)

Модификаторы `const`

Возвращает угол столкновения пола в последней точке столкновения в соответствии с `up_direction`, который по умолчанию равен `Vector2.UP`. Это значение всегда положительно и действительно только после вызова `move_and_slide` и когда `is_on_floor` возвращает `true`.

<a id="entry-561f2e3e45565b"></a>

### `get_floor_normal() → Vector2`

[character_body_2d.cpp, строка 479](../source/scene/4ab64a787446b3.html#f17)

Модификаторы `const`

Возвращает нормаль столкновения пола в последней точке столкновения. Действительно только после вызова `move_and_slide` и когда `is_on_floor` возвращает `true`.
**Предупреждение:** Нормаль столкновения не всегда совпадает с нормалью поверхности.

<a id="entry-292a0cc7552850"></a>

### `get_last_motion() → Vector2`

[character_body_2d.cpp, строка 487](../source/scene/4ab64a787446b3.html#f19)

Модификаторы `const`

Возвращает последнее движение, примененное к [CharacterBody2D](type-CharacterBody2D.md) во время последнего вызова `move_and_slide`. Движение может быть разделено на несколько движений, когда происходит скольжение, и этот метод возвращает последнее, что полезно для получения текущего направления движения.

<a id="entry-621eea6dd0be8e"></a>

### `get_last_slide_collision() → KinematicCollision2D`

Возвращает [KinematicCollision2D](type-KinematicCollision2D.md), если произошло столкновение. Возвращаемое значение содержит информацию о последнем столкновении, произошедшем во время последнего вызова `move_and_slide`. Возвращает `null`, если столкновения не произошло. См. также `get_slide_collision`.

<a id="entry-17a70f925a533a"></a>

### `get_platform_velocity() → Vector2`

[character_body_2d.cpp, строка 504](../source/scene/4ab64a787446b3.html#f23)

Модификаторы `const`

Возвращает линейную скорость платформы в последней точке столкновения. Действительно только после вызова `move_and_slide`.

<a id="entry-5276b336070657"></a>

### `get_position_delta() → Vector2`

[character_body_2d.cpp, строка 491](../source/scene/4ab64a787446b3.html#f20)

Модификаторы `const`

Возвращает перемещение (дельту положения), произошедшее во время последнего вызова `move_and_slide`.

<a id="entry-81cdf0d8b895b2"></a>

### `get_real_velocity() → Vector2`

[character_body_2d.cpp, строка 495](../source/scene/4ab64a787446b3.html#f21)

Модификаторы `const`

Возвращает текущую реальную скорость с момента последнего вызова `move_and_slide`. Например, когда вы поднимаетесь по склону, вы будете двигаться по диагонали, даже если скорость горизонтальная. Этот метод возвращает диагональное движение, в отличие от `velocity`, который возвращает запрошенную скорость.

<a id="entry-873abdde3d717a"></a>

### `get_slide_collision(slide_idx: int) → KinematicCollision2D`

[character_body_2d.cpp, строка 512](../source/scene/4ab64a787446b3.html#f25)

Возвращает [KinematicCollision2D](type-KinematicCollision2D.md), содержащий информацию о столкновении, произошедшем во время последнего вызова метода `move_and_slide`. Поскольку тело может столкнуться несколько раз за один вызов `move_and_slide`, необходимо указать индекс столкновения в диапазоне от 0 до (`get_slide_collision_count` - 1). См. также `get_last_slide_collision`.
**Пример:** Переберите столкновения с помощью цикла `for`:



```gdscript
for i in get_slide_collision_count():
	var collision = get_slide_collision(i)
	print("Произошло столкновение с: ", collision.get_collider().name)
```




```csharp
for (int i = 0; i < GetSlideCollisionCount(); i++)
{
	KinematicCollision2D collision = GetSlideCollision(i);
	GD.Print("Произошло столкновение с: ", (collision.GetCollider() as Node).Name);
}
```

<a id="entry-d81c58b4c5e73e"></a>

### `get_slide_collision_count() → int`

[character_body_2d.cpp, строка 508](../source/scene/4ab64a787446b3.html#f24)

Модификаторы `const`

Возвращает количество столкновений тела и изменение его направления во время последнего вызова `move_and_slide`.

<a id="entry-3d4af90b36abe7"></a>

### `get_wall_normal() → Vector2`

[character_body_2d.cpp, строка 483](../source/scene/4ab64a787446b3.html#f18)

Модификаторы `const`

Возвращает нормаль столкновения стены в последней точке столкновения. Действительно только после вызова `move_and_slide` и когда `is_on_wall` возвращает `true`.
**Предупреждение:** Нормаль столкновения не всегда совпадает с нормалью поверхности.

<a id="entry-8165e2e6c6f3b6"></a>

### `is_on_ceiling() → bool`

[character_body_2d.cpp, строка 471](../source/scene/4ab64a787446b3.html#f15)

Модификаторы `const`

Возвращает `true`, если тело столкнулось с потолком при последнем вызове `move_and_slide`. В противном случае возвращает `false`. `up_direction` и `floor_max_angle` используются для определения того, является ли поверхность «потолком» или нет.

<a id="entry-043cca4d2e444a"></a>

### `is_on_ceiling_only() → bool`

[character_body_2d.cpp, строка 475](../source/scene/4ab64a787446b3.html#f16)

Модификаторы `const`

Возвращает `true`, если тело столкнулось только с потолком при последнем вызове `move_and_slide`. В противном случае возвращает `false`. `up_direction` и `floor_max_angle` используются для определения того, является ли поверхность «потолком» или нет.

<a id="entry-281e9b9375bc21"></a>

### `is_on_floor() → bool`

[character_body_2d.cpp, строка 455](../source/scene/4ab64a787446b3.html#f11)

Модификаторы `const`

Возвращает `true`, если тело столкнулось с полом при последнем вызове `move_and_slide`. В противном случае возвращает `false`. `up_direction` и `floor_max_angle` используются для определения того, является ли поверхность «полом» или нет.

<a id="entry-7160523f4ef992"></a>

### `is_on_floor_only() → bool`

[character_body_2d.cpp, строка 459](../source/scene/4ab64a787446b3.html#f12)

Модификаторы `const`

Возвращает `true`, если тело столкнулось только с полом при последнем вызове `move_and_slide`. В противном случае возвращает `false`. `up_direction` и `floor_max_angle` используются для определения того, является ли поверхность «полом» или нет.

<a id="entry-65e76e7bfda9e1"></a>

### `is_on_wall() → bool`

[character_body_2d.cpp, строка 463](../source/scene/4ab64a787446b3.html#f13)

Модификаторы `const`

Возвращает `true`, если тело столкнулось со стеной при последнем вызове `move_and_slide`. В противном случае возвращает `false`. [Member up_direction] и `floor_max_angle` используются для определения того, является ли поверхность «стеной» или нет.

<a id="entry-c9ff12571b2d35"></a>

### `is_on_wall_only() → bool`

[character_body_2d.cpp, строка 467](../source/scene/4ab64a787446b3.html#f14)

Модификаторы `const`

Возвращает `true`, если тело столкнулось только со стеной при последнем вызове `move_and_slide`. В противном случае возвращает `false`. [Member up_direction] и `floor_max_angle` используются для определения того, является ли поверхность «стеной» или нет.

<a id="entry-d3f5a2a1b4e5b1"></a>

### `move_and_slide() → bool`

[character_body_2d.cpp, строка 43](../source/scene/4ab64a787446b3.html#f0)

Перемещает тело на основе `velocity`. При столкновении с другим телом оно будет скользить вдоль другого тела (по умолчанию только по полу), а не останавливаться немедленно. Если другое тело — [CharacterBody2D](type-CharacterBody2D.md) или [RigidBody2D](type-RigidBody2D.md), оно также будет подвержено влиянию движения другого тела. Это можно использовать для создания движущихся и вращающихся платформ, а также для того, чтобы узлы толкали другие узлы.
Этот метод следует использовать в `Node._physics_process` (или в методе, вызываемом `Node._physics_process`), так как он автоматически использует значение `delta` шага физики в расчётах. В противном случае моделирование будет выполняться с неверной скоростью.
Изменяет `velocity` при столкновении скольжения. Чтобы получить информацию о последнем столкновении, вызовите `get_last_slide_collision`, а для получения подробной информации о произошедших столкновениях используйте `get_slide_collision`. 
Когда тело касается движущейся платформы, скорость платформы автоматически добавляется к движению тела. Если столкновение происходит из-за движения платформы, оно всегда будет первым в списке столкновений при скольжении.
Общее поведение и доступные свойства изменяются в соответствии с `motion_mode`.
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

Тип `float` · Запись `set_floor_snap_length` · Чтение `get_floor_snap_length` · По умолчанию `1.0`

Устанавливает расстояние привязки. Если установлено значение, отличное от `0.0`, тело остается прикрепленным к склонам при вызове `move_and_slide`. Вектор привязки определяется заданным расстоянием вдоль противоположного направления `up_direction`.
Пока вектор привязки находится в контакте с землей и тело движется против `up_direction`, тело будет оставаться прикрепленным к поверхности. Привязка не применяется, если тело движется вдоль `up_direction`, то есть оно содержит вертикальную скорость подъема, поэтому оно сможет оторваться от земли при прыжке или когда тело что-то толкает вверх. Если вы хотите применить привязку без учета скорости, используйте `apply_floor_snap`.

<a id="entry-da5cf859a4fc01"></a>

### `floor_stop_on_slope`

Тип `bool` · Запись `set_floor_stop_on_slope_enabled` · Чтение `is_floor_stop_on_slope_enabled` · По умолчанию `true`

Если `true`, тело не будет скользить по склонам при вызове `move_and_slide`, когда тело стоит на месте.
Если `false`, тело будет скользить по склонам пола, когда `velocity` прикладывает направленную вниз силу.

<a id="entry-523a76e2c3fe5a"></a>

### `max_slides`

Тип `int` · Запись `set_max_slides` · Чтение `get_max_slides` · По умолчанию `4`

Максимальное количество раз, которое тело может изменить направление, прежде чем оно остановится при вызове `move_and_slide`. Должно быть больше нуля.

<a id="entry-f5ac613b56e3ae"></a>

### `motion_mode`

Тип `int` · Запись `set_motion_mode` · Чтение `get_motion_mode` · Перечисление `CharacterBody2D.MotionMode` · По умолчанию `0`

Устанавливает режим движения, который определяет поведение `move_and_slide`.

<a id="entry-a60d07bfa26256"></a>

### `platform_floor_layers`

Тип `int` · Запись `set_platform_floor_layers` · Чтение `get_platform_floor_layers` · По умолчанию `4294967295`

Слои столкновений, которые будут включены для обнаружения напольных тел, которые будут действовать как движущиеся платформы, за которыми будет следовать [CharacterBody2D](type-CharacterBody2D.md). По умолчанию все напольные тела обнаруживаются и распространяют свою скорость.

<a id="entry-f5b2296e275cfe"></a>

### `platform_on_leave`

Тип `int` · Запись `set_platform_on_leave` · Чтение `get_platform_on_leave` · Перечисление `CharacterBody2D.PlatformOnLeave` · По умолчанию `0`

Устанавливает поведение, применяемое при покидании движущейся платформы. По умолчанию, для физической точности, при покидании применяется последняя скорость платформы.

<a id="entry-2360923e7838f1"></a>

### `platform_wall_layers`

Тип `int` · Запись `set_platform_wall_layers` · Чтение `get_platform_wall_layers` · По умолчанию `0`

Слои столкновений, которые будут включены для обнаружения тел стен, которые будут действовать как движущиеся платформы, за которыми будет следовать [CharacterBody2D](type-CharacterBody2D.md). По умолчанию все тела стен игнорируются.

<a id="entry-7aa46b10b5a62c"></a>

### `safe_margin`

Тип `float` · Запись `set_safe_margin` · Чтение `get_safe_margin` · По умолчанию `0.08`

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

Тип `Vector2` · Запись `set_up_direction` · Чтение `get_up_direction` · По умолчанию `Vector2(0, -1)`

Вектор, направленный вверх, используется для определения того, что является стеной, а что полом (или потолком) при вызове `move_and_slide`. По умолчанию `Vector2.UP`. Поскольку вектор будет нормализован, он не может быть равен `Vector2.ZERO`, если вы хотите, чтобы все столкновения были зарегистрированы как стены, рассмотрите возможность использования `MOTION_MODE_FLOATING` в качестве `motion_mode`.

<a id="entry-375e60fdcde7d1"></a>

### `velocity`

Тип `Vector2` · Запись `set_velocity` · Чтение `get_velocity` · По умолчанию `Vector2(0, 0)`

Текущий вектор скорости в пикселях в секунду, используемый и изменяемый во время вызовов `move_and_slide`.
**Примечание:** Распространенная ошибка — установка этого свойства равным желаемой скорости, умноженной на `delta`, что приводит к вектору движения в пикселях.

<a id="entry-4448956a191344"></a>

### `wall_min_slide_angle`

Тип `float` · Запись `set_wall_min_slide_angle` · Чтение `get_wall_min_slide_angle` · По умолчанию `0.2617994`

Минимальный угол (в радианах), под которым тело может скользить при столкновении со стеной. Значение по умолчанию равно 15 градусам. Это свойство влияет на движение только тогда, когда `motion_mode` равно `MOTION_MODE_FLOATING`.

## Константы и перечисления

<a id="entry-b8c29d76cc1cd3"></a>

### `MOTION_MODE_GROUNDED`

Значение `0` · Перечисление `MotionMode`

Применять, когда важны понятия стен, потолка и пола. В этом режиме движение тела будет реагировать на наклоны (ускорение/замедление). Этот режим подходит для односторонних игр, таких как платформеры.

<a id="entry-5f92cdbd72baa1"></a>

### `MOTION_MODE_FLOATING`

Значение `1` · Перечисление `MotionMode`

Применять, когда нет понятия пола или потолка. Все столкновения будут сообщаться как `on_wall`. В этом режиме при скольжении скорость всегда будет постоянной. Этот режим подходит для игр сверху вниз.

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

<a id="entry-345e601e19d895"></a>

### `set_velocity(velocity: Vector2) → void`

[character_body_2d.cpp, строка 451](../source/scene/4ab64a787446b3.html#f10)

Записывает значение свойства `velocity`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-ea966c76acefe9"></a>

### `get_velocity() → Vector2`

[character_body_2d.cpp, строка 447](../source/scene/4ab64a787446b3.html#f9)

Возвращает значение свойства `velocity`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-37a5712cb633d7"></a>

### `set_safe_margin(margin: float) → void`

[character_body_2d.cpp, строка 540](../source/scene/4ab64a787446b3.html#f28)

Записывает значение свойства `safe_margin`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-dd094ad0fca851"></a>

### `get_safe_margin() → float`

[character_body_2d.cpp, строка 544](../source/scene/4ab64a787446b3.html#f29)

Возвращает значение свойства `safe_margin`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-c009f615001e25"></a>

### `is_floor_stop_on_slope_enabled() → bool`

[character_body_2d.cpp, строка 548](../source/scene/4ab64a787446b3.html#f30)

Возвращает значение свойства `floor_stop_on_slope`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-e412c696332481"></a>

### `set_floor_stop_on_slope_enabled(enabled: bool) → void`

[character_body_2d.cpp, строка 552](../source/scene/4ab64a787446b3.html#f31)

Записывает значение свойства `floor_stop_on_slope`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-3e62b97f609df8"></a>

### `set_floor_constant_speed_enabled(enabled: bool) → void`

[character_body_2d.cpp, строка 560](../source/scene/4ab64a787446b3.html#f33)

Записывает значение свойства `floor_constant_speed`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-7a03df563975bc"></a>

### `is_floor_constant_speed_enabled() → bool`

[character_body_2d.cpp, строка 556](../source/scene/4ab64a787446b3.html#f32)

Возвращает значение свойства `floor_constant_speed`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-0de979edf955d7"></a>

### `set_floor_block_on_wall_enabled(enabled: bool) → void`

[character_body_2d.cpp, строка 568](../source/scene/4ab64a787446b3.html#f35)

Записывает значение свойства `floor_block_on_wall`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-bf5c6f5a77f2bb"></a>

### `is_floor_block_on_wall_enabled() → bool`

[character_body_2d.cpp, строка 564](../source/scene/4ab64a787446b3.html#f34)

Возвращает значение свойства `floor_block_on_wall`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-7bbbbaa245a651"></a>

### `set_slide_on_ceiling_enabled(enabled: bool) → void`

[character_body_2d.cpp, строка 576](../source/scene/4ab64a787446b3.html#f37)

Записывает значение свойства `slide_on_ceiling`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-16fe6e2b82e857"></a>

### `is_slide_on_ceiling_enabled() → bool`

[character_body_2d.cpp, строка 572](../source/scene/4ab64a787446b3.html#f36)

Возвращает значение свойства `slide_on_ceiling`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-99598b7a0f2571"></a>

### `set_platform_floor_layers(exclude_layer: int) → void`

[character_body_2d.cpp, строка 584](../source/scene/4ab64a787446b3.html#f39)

Записывает значение свойства `platform_floor_layers`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-56f53e1b30ccb0"></a>

### `get_platform_floor_layers() → int`

[character_body_2d.cpp, строка 580](../source/scene/4ab64a787446b3.html#f38)

Возвращает значение свойства `platform_floor_layers`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-8dfdbe2d7ef2ad"></a>

### `set_platform_wall_layers(exclude_layer: int) → void`

[character_body_2d.cpp, строка 592](../source/scene/4ab64a787446b3.html#f41)

Записывает значение свойства `platform_wall_layers`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-c8e45a8d0d33cb"></a>

### `get_platform_wall_layers() → int`

[character_body_2d.cpp, строка 588](../source/scene/4ab64a787446b3.html#f40)

Возвращает значение свойства `platform_wall_layers`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-b0ee3710bcbe75"></a>

### `get_max_slides() → int`

[character_body_2d.cpp, строка 612](../source/scene/4ab64a787446b3.html#f46)

Возвращает значение свойства `max_slides`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-c55834b132f73f"></a>

### `set_max_slides(max_slides: int) → void`

[character_body_2d.cpp, строка 616](../source/scene/4ab64a787446b3.html#f47)

Записывает значение свойства `max_slides`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-7d5cc7cf224ff0"></a>

### `get_floor_max_angle() → float`

[character_body_2d.cpp, строка 621](../source/scene/4ab64a787446b3.html#f48)

Возвращает значение свойства `floor_max_angle`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-b29f9f1f800d49"></a>

### `set_floor_max_angle(radians: float) → void`

[character_body_2d.cpp, строка 625](../source/scene/4ab64a787446b3.html#f49)

Записывает значение свойства `floor_max_angle`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-c2a36d7cac4ba1"></a>

### `get_floor_snap_length() → float`

[character_body_2d.cpp, строка 629](../source/scene/4ab64a787446b3.html#f50)

Возвращает значение свойства `floor_snap_length`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-efbc18ad4cfb09"></a>

### `set_floor_snap_length(floor_snap_length: float) → void`

[character_body_2d.cpp, строка 633](../source/scene/4ab64a787446b3.html#f51)

Записывает значение свойства `floor_snap_length`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-b66c901969f753"></a>

### `get_wall_min_slide_angle() → float`

[character_body_2d.cpp, строка 638](../source/scene/4ab64a787446b3.html#f52)

Возвращает значение свойства `wall_min_slide_angle`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-1b6aeffd0f2121"></a>

### `set_wall_min_slide_angle(radians: float) → void`

[character_body_2d.cpp, строка 642](../source/scene/4ab64a787446b3.html#f53)

Записывает значение свойства `wall_min_slide_angle`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-a29df5c349c8a4"></a>

### `get_up_direction() → Vector2`

[character_body_2d.cpp, строка 646](../source/scene/4ab64a787446b3.html#f54)

Возвращает значение свойства `up_direction`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-85becd02f5beef"></a>

### `set_up_direction(up_direction: Vector2) → void`

[character_body_2d.cpp, строка 650](../source/scene/4ab64a787446b3.html#f55)

Записывает значение свойства `up_direction`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-119ed8ec8af85b"></a>

### `set_motion_mode(mode: enum::CharacterBody2D.MotionMode) → void`

[character_body_2d.cpp, строка 596](../source/scene/4ab64a787446b3.html#f42)

Записывает значение свойства `motion_mode`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-67b6d14f69a835"></a>

### `get_motion_mode() → enum::CharacterBody2D.MotionMode`

[character_body_2d.cpp, строка 600](../source/scene/4ab64a787446b3.html#f43)

Возвращает значение свойства `motion_mode`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-146666707d0cda"></a>

### `set_platform_on_leave(on_leave_apply_velocity: enum::CharacterBody2D.PlatformOnLeave) → void`

[character_body_2d.cpp, строка 604](../source/scene/4ab64a787446b3.html#f44)

Записывает значение свойства `platform_on_leave`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-0d27c8f9881301"></a>

### `get_platform_on_leave() → enum::CharacterBody2D.PlatformOnLeave`

[character_body_2d.cpp, строка 608](../source/scene/4ab64a787446b3.html#f45)

Возвращает значение свойства `platform_on_leave`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/2d/physics/character_body_2d.cpp](../source/scene/4ab64a787446b3.html)
