# RigidBody2D

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [PhysicsBody2D](type-PhysicsBody2D.md) → [CollisionObject2D](type-CollisionObject2D.md) → [Node2D](type-Node2D.md) → [CanvasItem](type-CanvasItem.md) → [Node](type-Node.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/RigidBody2D.xml)

Двухмерное физическое тело, которое перемещается с помощью симуляции физики.

[RigidBody2D](type-RigidBody2D.md) реализует полноценную двумерную физику. Им нельзя управлять напрямую, вместо этого необходимо прикладывать к нему силы (гравитацию, импульсы и т. д.), а физическая симуляция вычисляет результирующее движение, вращение, реагирует на столкновения и влияет на другие физические тела на его пути.
Поведение тела можно настроить с помощью `lock_rotation`, `freeze` и `freeze_mode`. Изменяя различные свойства объекта, такие как `mass`, можно управлять тем, как на него воздействует физическая симуляция.
Твёрдое тело всегда сохраняет свою форму и размер, даже при приложении к нему сил. Это полезно для объектов, с которыми можно взаимодействовать в окружающей среде, например, для дерева, которое можно опрокинуть, или для штабеля ящиков, которые можно толкать.
Если вам нужно напрямую воздействовать на тело, предпочтительнее `_integrate_forces`, поскольку он позволяет напрямую получать доступ к физическому состоянию.
Если вам нужно переопределить физическое поведение по умолчанию, вы можете написать собственную функцию интегрирования сил. См. `custom_integrator`.
**Примечание:** Изменение двумерного преобразования или `linear_velocity` объекта [RigidBody2D](type-RigidBody2D.md) очень часто может привести к непредсказуемому поведению. Это также происходит, когда [RigidBody2D](type-RigidBody2D.md) является потомком постоянно движущегося узла, например, другого [RigidBody2D](type-RigidBody2D.md), поскольку это приведёт к установке его глобального преобразования при каждом перемещении его предка.

core · Создание экземпляра через ClassDB доступно

## Руководства

- [Physics introduction](../manual/tutorials/physics/physics_introduction.html)
- [Troubleshooting physics issues](../manual/tutorials/physics/troubleshooting_physics_issues.html)
- [2D Physics Platformer Demo](https://godotengine.org/asset-library/asset/2725)
- [Instancing Demo](https://godotengine.org/asset-library/asset/2716)

## Методы

<a id="entry-059439ab93fbff"></a>

### `_integrate_forces(state: PhysicsDirectBodyState2D) → void`

Модификаторы `virtual`

Вызывается во время обработки физики, позволяя вам читать и безопасно изменять состояние симуляции для объекта. По умолчанию он вызывается перед стандартной интеграцией силы, но свойство `custom_integrator` позволяет вам отключить стандартную интеграцию силы и выполнить полностью настраиваемую интеграцию силы для тела.

<a id="entry-09d78e8750073b"></a>

### `add_constant_central_force(force: Vector2) → void`

[rigid_body_2d.cpp, строка 544](../source/scene/9a26c1919b1a97.html#f52)

Добавляет постоянную направленную силу, не влияя на вращение, которая продолжает применяться с течением времени, пока не будет очищена с помощью `constant_force = Vector2(0, 0)`. 
Это эквивалентно использованию `add_constant_force` в центре масс тела.

<a id="entry-72b225f22998da"></a>

### `add_constant_force(force: Vector2, position: Vector2 = Vector2(0, 0)) → void`

[rigid_body_2d.cpp, строка 548](../source/scene/9a26c1919b1a97.html#f53)

Добавляет к телу постоянную позиционную силу, которая продолжает применяться с течением времени, пока не будет очищена с помощью `constant_force = Vector2(0, 0)`.
`position` — это смещение от начала координат тела в глобальных координатах.

<a id="entry-e604389ec86699"></a>

### `add_constant_torque(torque: float) → void`

[rigid_body_2d.cpp, строка 552](../source/scene/9a26c1919b1a97.html#f54)

Добавляет постоянную вращательную силу, не влияя на положение, которая продолжает применяться с течением времени, пока не будет очищена с помощью `constant_torque = 0`.

<a id="entry-0a1e981f64fcec"></a>

### `apply_central_force(force: Vector2) → void`

[rigid_body_2d.cpp, строка 532](../source/scene/9a26c1919b1a97.html#f49)

Применяет направленную силу, не влияя на вращение. Сила зависит от времени и должна применяться при каждом обновлении физики. 
Это эквивалентно использованию `apply_force` в центре масс тела.

<a id="entry-2b36ace36178e2"></a>

### `apply_central_impulse(impulse: Vector2 = Vector2(0, 0)) → void`

[rigid_body_2d.cpp, строка 520](../source/scene/9a26c1919b1a97.html#f46)

Применяет направленный импульс, не влияя на вращение.
Импульс не зависит от времени! Применение импульса в каждом кадре приведет к силе, зависящей от частоты кадров. По этой причине его следует использовать только при моделировании одноразовых ударов (в противном случае используйте функции "_force").
Это эквивалентно использованию `apply_impulse` в центре масс тела.

<a id="entry-04c66cbe072f96"></a>

### `apply_force(force: Vector2, position: Vector2 = Vector2(0, 0)) → void`

[rigid_body_2d.cpp, строка 536](../source/scene/9a26c1919b1a97.html#f50)

Применяет позиционированную силу к телу. Сила зависит от времени и должна применяться при каждом обновлении физики.
`position` — это смещение от начала координат тела в глобальных координатах.

<a id="entry-1da7754659362c"></a>

### `apply_impulse(impulse: Vector2, position: Vector2 = Vector2(0, 0)) → void`

[rigid_body_2d.cpp, строка 524](../source/scene/9a26c1919b1a97.html#f47)

Применяет позиционированный импульс к телу.
Импульс не зависит от времени! Применение импульса в каждом кадре приведет к силе, зависящей от частоты кадров. По этой причине его следует использовать только при моделировании одноразовых ударов (в противном случае используйте функции "_force").
`position` — это смещение от начала координат тела в глобальных координатах.

<a id="entry-b4a25fa8d023c3"></a>

### `apply_torque(torque: float) → void`

[rigid_body_2d.cpp, строка 540](../source/scene/9a26c1919b1a97.html#f51)

Применяет вращательную силу, не влияя на положение. Сила зависит от времени и должна применяться при каждом обновлении физики.
**Примечание:** для работы требуется `inertia`. Чтобы иметь `inertia`, активный [CollisionShape2D](type-CollisionShape2D.md) должен быть дочерним элементом узла, или вы можете вручную задать `inertia`.

<a id="entry-abed3cae256737"></a>

### `apply_torque_impulse(torque: float) → void`

[rigid_body_2d.cpp, строка 528](../source/scene/9a26c1919b1a97.html#f48)

Применяет вращательный импульс к телу, не влияя на положение.
Импульс не зависит от времени! Применение импульса в каждом кадре приведет к силе, зависящей от частоты кадров. По этой причине его следует использовать только при моделировании одноразовых ударов (в противном случае используйте функции "_force").
**Примечание:** для работы требуется `inertia`. Чтобы иметь `inertia`, активный [CollisionShape2D](type-CollisionShape2D.md) должен быть дочерним элементом узла, или вы можете вручную задать `inertia`.

<a id="entry-36ae85db1ea37b"></a>

### `get_colliding_bodies() → Node2D[]`

[rigid_body_2d.cpp, строка 581](../source/scene/9a26c1919b1a97.html#f61)

Модификаторы `const`

Возвращает список тел, сталкивающихся с этим. Требуется, чтобы `contact_monitor` был установлен на `true`, а `max_contacts_reported` был установлен достаточно высоким для обнаружения всех столкновений.
**Примечание:** Результат этого теста не появляется сразу после перемещения объектов. Для повышения производительности список столкновений обновляется один раз за кадр и перед шагом физики. Рассмотрите возможность использования сигналов вместо этого.

<a id="entry-6845ee6c5d0043"></a>

### `get_contact_count() → int`

[rigid_body_2d.cpp, строка 516](../source/scene/9a26c1919b1a97.html#f45)

Модификаторы `const`

Возвращает количество контактов этого тела с другими телами. По умолчанию возвращается 0, если тела не настроены на отслеживание контактов (см. `contact_monitor`).
**Примечание:** Чтобы получить сталкивающиеся тела, используйте `get_colliding_bodies`.

<a id="entry-84ae9ec02e5cbb"></a>

### `set_axis_velocity(axis_velocity: Vector2) → void`

[rigid_body_2d.cpp, строка 450](../source/scene/9a26c1919b1a97.html#f32)

Устанавливает скорость тела по заданной оси. Скорость по заданной векторной оси будет установлена как заданная длина вектора. Это полезно для прыжкового поведения.

## Свойства

<a id="entry-f0138763a66835"></a>

### `angular_damp`

Тип `float` · Запись `set_angular_damp` · Чтение `get_angular_damp` · По умолчанию `0.0`

Демпфирует вращение тела. По умолчанию тело будет использовать настройку `ProjectSettings.physics/2d/default_angular_damp` или любое переопределение значения, заданное [Area2D](type-Area2D.md), в котором находится тело. В зависимости от `angular_damp_mode` вы можете задать `angular_damp` для добавления или замены значения демпфирования тела.
Подробнее о демпфировании см. в `ProjectSettings.physics/2d/default_angular_damp`.

<a id="entry-d95a381676816f"></a>

### `angular_damp_mode`

Тип `int` · Запись `set_angular_damp_mode` · Чтение `get_angular_damp_mode` · Перечисление `RigidBody2D.DampMode` · По умолчанию `0`

Определяет, как применяется `angular_damp`.

<a id="entry-a58fb83ed86ab1"></a>

### `angular_velocity`

Тип `float` · Запись `set_angular_velocity` · Чтение `get_angular_velocity` · По умолчанию `0.0`

Скорость вращения тела в *радианах* в секунду.

<a id="entry-e233c8bc6e9e82"></a>

### `can_sleep`

Тип `bool` · Запись `set_can_sleep` · Чтение `is_able_to_sleep` · По умолчанию `true`

Если `true`, тело может войти в режим сна, когда нет движения. Смотрите `sleeping`.

<a id="entry-c769905e55531a"></a>

### `center_of_mass`

Тип `Vector2` · Запись `set_center_of_mass` · Чтение `get_center_of_mass` · По умолчанию `Vector2(0, 0)`

Центр масс тела, определяемый пользователем, относительно исходного положения тела, когда `center_of_mass_mode` имеет значение `CENTER_OF_MASS_MODE_CUSTOM`. Это точка равновесия тела, в которой приложенные силы вызывают только линейное ускорение. Приложение сил вне центра масс вызывает угловое ускорение.
Когда `center_of_mass_mode` имеет значение `CENTER_OF_MASS_MODE_AUTO` (значение по умолчанию), центр масс определяется автоматически, но это не приводит к обновлению значения `center_of_mass`.

<a id="entry-6cf4a432be048f"></a>

### `center_of_mass_mode`

Тип `int` · Запись `set_center_of_mass_mode` · Чтение `get_center_of_mass_mode` · Перечисление `RigidBody2D.CenterOfMassMode` · По умолчанию `0`

Определяет способ установки центра массы тела.

<a id="entry-4cbcb24092be32"></a>

### `constant_force`

Тип `Vector2` · Запись `set_constant_force` · Чтение `get_constant_force` · По умолчанию `Vector2(0, 0)`

Общие постоянные позиционные силы тела, применяемые во время каждого обновления физики.
См. `add_constant_force` и `add_constant_central_force`.

<a id="entry-afe9b88c89b0bf"></a>

### `constant_torque`

Тип `float` · Запись `set_constant_torque` · Чтение `get_constant_torque` · По умолчанию `0.0`

Общие постоянные вращательные силы тела, применяемые во время каждого обновления физики.
См. `add_constant_torque`.

<a id="entry-5bb6f9554d36e6"></a>

### `contact_monitor`

Тип `bool` · Запись `set_contact_monitor` · Чтение `is_contact_monitor_enabled` · По умолчанию `false`

Если `true`, RigidBody2D будет издавать сигналы при столкновении с другим телом.
**Примечание:** По умолчанию максимальное количество сообщаемых контактов установлено на 0, что означает, что ничего не будет записано, см. `max_contacts_reported`.

<a id="entry-73985be29b88f5"></a>

### `continuous_cd`

Тип `int` · Запись `set_continuous_collision_detection_mode` · Чтение `get_continuous_collision_detection_mode` · Перечисление `RigidBody2D.CCDMode` · По умолчанию `0`

Режим непрерывного обнаружения столкновений.
Непрерывное обнаружение столкновений пытается предсказать, где движущееся тело столкнется, вместо того, чтобы перемещать его и корректировать его движение после столкновения. Непрерывное обнаружение столкновений медленнее, но точнее и пропускает меньше столкновений с небольшими, быстро движущимися объектами. Доступны методы Raycasting и Shapecasting.

<a id="entry-04d07255602522"></a>

### `custom_integrator`

Тип `bool` · Запись `set_use_custom_integrator` · Чтение `is_using_custom_integrator` · По умолчанию `false`

Если `true`, стандартная интеграция силы (например, гравитация или демпфирование) будет отключена для этого тела. За исключением реакции на столкновение, тело будет двигаться только так, как определено методом `_integrate_forces`, если этот виртуальный метод переопределен.
Установка этого свойства вызовет метод `PhysicsServer2D.body_set_omit_force_integration` внутренне.

<a id="entry-d2cf0d975ccaf2"></a>

### `freeze`

Тип `bool` · Запись `set_freeze_enabled` · Чтение `is_freeze_enabled` · По умолчанию `false`

Если `true`, тело заморожено. Гравитация и силы больше не применяются.
См. `freeze_mode`, чтобы настроить поведение тела в замороженном состоянии.
**Примечание:** Для тела, которое всегда заморожено, используйте [StaticBody2D](type-StaticBody2D.md) или [AnimatableBody2D](type-AnimatableBody2D.md) вместо этого.

<a id="entry-b4a42611e46ec2"></a>

### `freeze_mode`

Тип `int` · Запись `set_freeze_mode` · Чтение `get_freeze_mode` · Перечисление `RigidBody2D.FreezeMode` · По умолчанию `0`

Режим заморозки тела. Определяет поведение тела, когда `freeze` имеет значение `true`.
**Примечание:** Для тела, которое всегда заморожено, используйте [StaticBody2D](type-StaticBody2D.md) или [AnimatableBody2D](type-AnimatableBody2D.md) вместо этого.

<a id="entry-28a08377f7fe8d"></a>

### `gravity_scale`

Тип `float` · Запись `set_gravity_scale` · Чтение `get_gravity_scale` · По умолчанию `1.0`

Умножает силу тяжести, приложенную к телу. Сила тяжести тела рассчитывается на основе настройки проекта `ProjectSettings.physics/2d/default_gravity` и/или любого дополнительного вектора силы тяжести, примененных [Area2D](type-Area2D.md)-ов.

<a id="entry-219cc590dcb18c"></a>

### `inertia`

Тип `float` · Запись `set_inertia` · Чтение `get_inertia` · По умолчанию `0.0`

Момент инерции тела. Это похоже на массу, но для вращения: он определяет, какой крутящий момент требуется для вращения тела. Момент инерции обычно вычисляется автоматически из массы и форм, но это свойство позволяет вам задать пользовательское значение.
Если установлено значение `0`, инерция вычисляется автоматически (значение по умолчанию).
**Примечание:** Это значение не изменяется при автоматическом вычислении инерции. Используйте [PhysicsServer2D](type-PhysicsServer2D.md), чтобы получить вычисленную инерцию.



```gdscript
@onready var ball = $Ball

func get_ball_inertia():
	return 1.0 / PhysicsServer2D.body_get_direct_state(ball.get_rid()).inverse_inertia
```




```csharp
private RigidBody2D _ball;

public override void _Ready()
{
	_ball = GetNode<RigidBody2D>("Ball");
}

private float GetBallInertia()
{
	return 1.0f / PhysicsServer2D.BodyGetDirectState(_ball.GetRid()).InverseInertia;
}
```

<a id="entry-d463c446b4a905"></a>

### `linear_damp`

Тип `float` · Запись `set_linear_damp` · Чтение `get_linear_damp` · По умолчанию `0.0`

Демпфирует движение тела. По умолчанию тело будет использовать настройку `ProjectSettings.physics/2d/default_linear_damp` или любое переопределение значения, заданное [Area2D](type-Area2D.md), в котором находится тело. В зависимости от `linear_damp_mode` вы можете задать `linear_damp` для добавления или замены значения демпфирования тела.
Подробнее о демпфировании см. в `ProjectSettings.physics/2d/default_linear_damp`.

<a id="entry-1781e2dff134cc"></a>

### `linear_damp_mode`

Тип `int` · Запись `set_linear_damp_mode` · Чтение `get_linear_damp_mode` · Перечисление `RigidBody2D.DampMode` · По умолчанию `0`

Определяет, как применяется `linear_damp`.

<a id="entry-1d4e7a1ad895af"></a>

### `linear_velocity`

Тип `Vector2` · Запись `set_linear_velocity` · Чтение `get_linear_velocity` · По умолчанию `Vector2(0, 0)`

Линейная скорость тела в пикселях в секунду. Может использоваться спорадически, но **не устанавливайте это в каждом кадре**, потому что физика может работать в другом потоке и работать с другой гранулярностью. Используйте `_integrate_forces` в качестве цикла процесса для точного управления состоянием тела.

<a id="entry-d806411f313ac5"></a>

### `lock_rotation`

Тип `bool` · Запись `set_lock_rotation_enabled` · Чтение `is_lock_rotation_enabled` · По умолчанию `false`

Если `true`, тело не может вращаться. Гравитация и силы применяют только линейное движение.

<a id="entry-6d5014b2825a5f"></a>

### `mass`

Тип `float` · Запись `set_mass` · Чтение `get_mass` · По умолчанию `1.0`

Масса тела.

<a id="entry-0cf062761c9407"></a>

### `max_contacts_reported`

Тип `int` · Запись `set_max_contacts_reported` · Чтение `get_max_contacts_reported` · По умолчанию `0`

Максимальное количество контактов, которые будут записаны. Требуется значение больше 0 и `contact_monitor` для установки в `true` для начала регистрации контактов. Используйте `get_contact_count` для получения количества или `get_colliding_bodies` для получения тел, с которыми произошло столкновение.
**Примечание:** Количество контактов отличается от количества столкновений. Столкновения между параллельными ребрами приведут к двум контактам (по одному на каждом конце), а столкновения между параллельными гранями приведут к четырем контактам (по одному на каждом углу).

<a id="entry-b7d807fec069ae"></a>

### `physics_material_override`

Тип `PhysicsMaterial` · Запись `set_physics_material_override` · Чтение `get_physics_material_override`

Переопределение физического материала для тела.
Если материал назначен этому свойству, он будет использоваться вместо любого другого физического материала, например унаследованного.

<a id="entry-8f48d3632ca75b"></a>

### `sleeping`

Тип `bool` · Запись `set_sleeping` · Чтение `is_sleeping` · По умолчанию `false`

Если `true`, тело не будет двигаться и не будет вычислять силы, пока не будет разбужено другим телом, например, посредством столкновения или с помощью методов `apply_impulse` или `apply_force`.

## Сигналы

<a id="entry-df3bb716a18922"></a>

### `body_entered(body: Node)`

Вызывается при столкновении с другим [PhysicsBody2D](type-PhysicsBody2D.md) или [TileMap](type-TileMap.md). Требует, чтобы `contact_monitor` был установлен на `true`, а `max_contacts_reported` был установлен достаточно высоким для обнаружения всех столкновений. [TileMap](type-TileMap.md)-ы обнаруживаются, если [TileSet](type-TileSet.md) имеет Столкновение [Shape2D](type-Shape2D.md)-ов.
`body` [Node](type-Node.md), если он существует в дереве, другого [PhysicsBody2D](type-PhysicsBody2D.md) или [TileMap](type-TileMap.md).

<a id="entry-e8851aca2c525b"></a>

### `body_exited(body: Node)`

Вызывается, когда заканчивается столкновение с другим [PhysicsBody2D](type-PhysicsBody2D.md) или [TileMap](type-TileMap.md). Требует, чтобы `contact_monitor` был установлен на `true`, а `max_contacts_reported` был установлен достаточно высоким для обнаружения всех столкновений. [TileMap](type-TileMap.md) обнаруживаются, если [TileSet](type-TileSet.md) имеет Столкновение [Shape2D](type-Shape2D.md)-ов.
`body` [Node](type-Node.md), если он существует в дереве, другого [PhysicsBody2D](type-PhysicsBody2D.md) или [TileMap](type-TileMap.md).

<a id="entry-4fafa46239152d"></a>

### `body_shape_entered(body_rid: RID, body: Node, body_shape_index: int, local_shape_index: int)`

Вызывается, когда один из [Shape2D](type-Shape2D.md)-ов этого RigidBody2D сталкивается с [Shape2D](type-Shape2D.md)-ами другого [PhysicsBody2D](type-PhysicsBody2D.md) или [TileMap](type-TileMap.md). Требует, чтобы `contact_monitor` был установлен на `true`, а `max_contacts_reported` был установлен достаточно высоким для обнаружения всех столкновений. [TileMap](type-TileMap.md)-ы обнаруживаются, если [TileSet](type-TileSet.md) имеет Столкновение [Shape2D](type-Shape2D.md)-ов.
`body_rid` [RID](type-RID.md) другого [PhysicsBody2D](type-PhysicsBody2D.md) или [TileSet](type-TileSet.md) [CollisionObject2D](type-CollisionObject2D.md), используемого [PhysicsServer2D](type-PhysicsServer2D.md).
`body` [Node](type-Node.md), если он существует в дереве, другого [PhysicsBody2D](type-PhysicsBody2D.md) или [TileMap](type-TileMap.md).
`body_shape_index` индекс [Shape2D](type-Shape2D.md) другого [PhysicsBody2D](type-PhysicsBody2D.md) или [TileMap](type-TileMap.md), используемого [PhysicsServer2D](type-PhysicsServer2D.md). Получите узел [CollisionShape2D](type-CollisionShape2D.md) с помощью `body.shape_owner_get_owner(body.shape_find_owner(body_shape_index))`.
`local_shape_index` индекс [Shape2D](type-Shape2D.md) этого RigidBody2D, используемый [PhysicsServer2D](type-PhysicsServer2D.md). Получите узел [CollisionShape2D](type-CollisionShape2D.md) с помощью `self.shape_owner_get_owner(self.shape_find_owner(local_shape_index))`.

<a id="entry-07b0794a23627a"></a>

### `body_shape_exited(body_rid: RID, body: Node, body_shape_index: int, local_shape_index: int)`

Вызывается, когда заканчивается столкновение между одним из [Shape2D](type-Shape2D.md)-ов этого RigidBody2D и другим [PhysicsBody2D](type-PhysicsBody2D.md) или [TileMap](type-TileMap.md) [Shape2D](type-Shape2D.md)-ов. Требует, чтобы `contact_monitor` был установлен на `true`, а `max_contacts_reported` был установлен достаточно высоким для обнаружения всех столкновений. [TileMap](type-TileMap.md) обнаруживаются, если [TileSet](type-TileSet.md) имеет Collision [Shape2D](type-Shape2D.md)-ов.
`body_rid` [RID](type-RID.md) другого [PhysicsBody2D](type-PhysicsBody2D.md) или [TileSet](type-TileSet.md) [CollisionObject2D](type-CollisionObject2D.md), используемого [PhysicsServer2D](type-PhysicsServer2D.md).
`body` [Node](type-Node.md), если он существует в дереве, другого [PhysicsBody2D](type-PhysicsBody2D.md) или [TileMap](type-TileMap.md).
`body_shape_index` индекс [Shape2D](type-Shape2D.md) другого [PhysicsBody2D](type-PhysicsBody2D.md) или [TileMap](type-TileMap.md), используемого [PhysicsServer2D](type-PhysicsServer2D.md). Получите узел [CollisionShape2D](type-CollisionShape2D.md) с помощью `body.shape_owner_get_owner(body.shape_find_owner(body_shape_index))`.
`local_shape_index` индекс [Shape2D](type-Shape2D.md) этого RigidBody2D, используемого [PhysicsServer2D](type-PhysicsServer2D.md). Получите узел [CollisionShape2D](type-CollisionShape2D.md) с помощью `self.shape_owner_get_owner(self.shape_find_owner(local_shape_index))`.

<a id="entry-66fe7f37f53a51"></a>

### `sleeping_state_changed()`

Выдается, когда физический движок изменяет состояние сна тела.
**Примечание:** Изменение значения `sleeping` не вызовет этот сигнал. Он выдается только в том случае, если состояние сна изменено физическим движком или используется `emit_signal("sleeping_state_changed")`.

## Константы и перечисления

<a id="entry-7f61b7abd09890"></a>

### `FREEZE_MODE_STATIC`

Значение `0` · Перечисление `FreezeMode`

Режим статической заморозки тела (по умолчанию). Тело не подвержено влиянию гравитации и сил. Его можно перемещать только с помощью пользовательского кода, и оно не сталкивается с другими телами на своем пути.

<a id="entry-13653a64eecdf1"></a>

### `FREEZE_MODE_KINEMATIC`

Значение `1` · Перечисление `FreezeMode`

Режим кинематической заморозки тела. Похож на `FREEZE_MODE_STATIC`, но сталкивается с другими телами на своем пути при перемещении. Полезно для замороженного тела, которое нужно анимировать.

<a id="entry-09a85b354d0ee7"></a>

### `CENTER_OF_MASS_MODE_AUTO`

Значение `0` · Перечисление `CenterOfMassMode`

В этом режиме центр масс тела вычисляется автоматически на основе его форм. Это предполагает, что начало форм также является их центром масс.

<a id="entry-7786791f032962"></a>

### `CENTER_OF_MASS_MODE_CUSTOM`

Значение `1` · Перечисление `CenterOfMassMode`

В этом режиме центр масс тела задается через `center_of_mass`. По умолчанию — исходное положение тела.

<a id="entry-3b363b63ec638c"></a>

### `DAMP_MODE_COMBINE`

Значение `0` · Перечисление `DampMode`

В этом режиме значение демпфирования тела добавляется к любому значению, заданному в областях, или к значению по умолчанию.

<a id="entry-bfa6542cb851d4"></a>

### `DAMP_MODE_REPLACE`

Значение `1` · Перечисление `DampMode`

В этом режиме значение демпфирования тела заменяет любое значение, заданное в областях, или значение по умолчанию.

<a id="entry-002b55411e96a3"></a>

### `CCD_MODE_DISABLED`

Значение `0` · Перечисление `CCDMode`

Непрерывное обнаружение столкновений отключено. Это самый быстрый способ обнаружения столкновений тел, но он может пропускать мелкие быстро движущиеся объекты.

<a id="entry-4eb361a9c1d6b0"></a>

### `CCD_MODE_CAST_RAY`

Значение `1` · Перечисление `CCDMode`

Непрерывное обнаружение столкновений включено с помощью raycasting. Это быстрее, чем shapecasting, но менее точно.

<a id="entry-83523edd624242"></a>

### `CCD_MODE_CAST_SHAPE`

Значение `2` · Перечисление `CCDMode`

Непрерывное обнаружение столкновений, включенное с помощью shapecasting. Это самый медленный метод CCD и самый точный.

## Дополнительные методы в дампе Windows

<a id="entry-2f6fbe9b01b138"></a>

### `set_mass(mass: float) → void`

[rigid_body_2d.cpp, строка 323](../source/scene/9a26c1919b1a97.html#f12)

Записывает значение свойства `mass`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-a096c8bea9190e"></a>

### `get_mass() → float`

[rigid_body_2d.cpp, строка 329](../source/scene/9a26c1919b1a97.html#f13)

Возвращает значение свойства `mass`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-fa7976febae466"></a>

### `get_inertia() → float`

[rigid_body_2d.cpp, строка 339](../source/scene/9a26c1919b1a97.html#f15)

Возвращает значение свойства `inertia`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-fe00e92078f625"></a>

### `set_inertia(inertia: float) → void`

[rigid_body_2d.cpp, строка 333](../source/scene/9a26c1919b1a97.html#f14)

Записывает значение свойства `inertia`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-706e6ebe071836"></a>

### `set_center_of_mass_mode(mode: enum::RigidBody2D.CenterOfMassMode) → void`

[rigid_body_2d.cpp, строка 343](../source/scene/9a26c1919b1a97.html#f16)

Записывает значение свойства `center_of_mass_mode`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-2617afd6d031c2"></a>

### `get_center_of_mass_mode() → enum::RigidBody2D.CenterOfMassMode`

[rigid_body_2d.cpp, строка 367](../source/scene/9a26c1919b1a97.html#f17)

Возвращает значение свойства `center_of_mass_mode`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-2c5f753320d2b5"></a>

### `set_center_of_mass(center_of_mass: Vector2) → void`

[rigid_body_2d.cpp, строка 371](../source/scene/9a26c1919b1a97.html#f18)

Записывает значение свойства `center_of_mass`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-f5a456b1f95db6"></a>

### `get_center_of_mass() → Vector2`

[rigid_body_2d.cpp, строка 382](../source/scene/9a26c1919b1a97.html#f19)

Возвращает значение свойства `center_of_mass`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-48e3c3d7b5b4c5"></a>

### `set_physics_material_override(physics_material_override: PhysicsMaterial) → void`

[rigid_body_2d.cpp, строка 386](../source/scene/9a26c1919b1a97.html#f20)

Записывает значение свойства `physics_material_override`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-1e273cbf47055f"></a>

### `get_physics_material_override() → PhysicsMaterial`

[rigid_body_2d.cpp, строка 399](../source/scene/9a26c1919b1a97.html#f21)

Возвращает значение свойства `physics_material_override`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-c2a3e7237e64e9"></a>

### `set_gravity_scale(gravity_scale: float) → void`

[rigid_body_2d.cpp, строка 403](../source/scene/9a26c1919b1a97.html#f22)

Записывает значение свойства `gravity_scale`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-a337a24746b545"></a>

### `get_gravity_scale() → float`

[rigid_body_2d.cpp, строка 408](../source/scene/9a26c1919b1a97.html#f23)

Возвращает значение свойства `gravity_scale`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-503dd65dced55c"></a>

### `set_linear_damp_mode(linear_damp_mode: enum::RigidBody2D.DampMode) → void`

[rigid_body_2d.cpp, строка 412](../source/scene/9a26c1919b1a97.html#f24)

Записывает значение свойства `linear_damp_mode`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-a794f91dca80e6"></a>

### `get_linear_damp_mode() → enum::RigidBody2D.DampMode`

[rigid_body_2d.cpp, строка 417](../source/scene/9a26c1919b1a97.html#f25)

Возвращает значение свойства `linear_damp_mode`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-73baa1d9eb1e83"></a>

### `set_angular_damp_mode(angular_damp_mode: enum::RigidBody2D.DampMode) → void`

[rigid_body_2d.cpp, строка 421](../source/scene/9a26c1919b1a97.html#f26)

Записывает значение свойства `angular_damp_mode`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-f75a2a107ee789"></a>

### `get_angular_damp_mode() → enum::RigidBody2D.DampMode`

[rigid_body_2d.cpp, строка 426](../source/scene/9a26c1919b1a97.html#f27)

Возвращает значение свойства `angular_damp_mode`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-ad2deea260c157"></a>

### `set_linear_damp(linear_damp: float) → void`

[rigid_body_2d.cpp, строка 430](../source/scene/9a26c1919b1a97.html#f28)

Записывает значение свойства `linear_damp`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-1f1942c6adcecc"></a>

### `get_linear_damp() → float`

[rigid_body_2d.cpp, строка 436](../source/scene/9a26c1919b1a97.html#f29)

Возвращает значение свойства `linear_damp`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-0da76c7fb48022"></a>

### `set_angular_damp(angular_damp: float) → void`

[rigid_body_2d.cpp, строка 440](../source/scene/9a26c1919b1a97.html#f30)

Записывает значение свойства `angular_damp`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-98acccaaebd58b"></a>

### `get_angular_damp() → float`

[rigid_body_2d.cpp, строка 446](../source/scene/9a26c1919b1a97.html#f31)

Возвращает значение свойства `angular_damp`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-bfd4c1f6f383fd"></a>

### `set_linear_velocity(linear_velocity: Vector2) → void`

[rigid_body_2d.cpp, строка 457](../source/scene/9a26c1919b1a97.html#f33)

Записывает значение свойства `linear_velocity`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-97bf220a6deac3"></a>

### `get_linear_velocity() → Vector2`

[rigid_body_2d.cpp, строка 462](../source/scene/9a26c1919b1a97.html#f34)

Возвращает значение свойства `linear_velocity`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-9e56d7c60a5fbc"></a>

### `set_angular_velocity(angular_velocity: float) → void`

[rigid_body_2d.cpp, строка 466](../source/scene/9a26c1919b1a97.html#f35)

Записывает значение свойства `angular_velocity`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-162740d71703af"></a>

### `get_angular_velocity() → float`

[rigid_body_2d.cpp, строка 471](../source/scene/9a26c1919b1a97.html#f36)

Возвращает значение свойства `angular_velocity`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-1c92eedc6fcc2b"></a>

### `set_max_contacts_reported(amount: int) → void`

[rigid_body_2d.cpp, строка 506](../source/scene/9a26c1919b1a97.html#f43)

Записывает значение свойства `max_contacts_reported`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-b4a95bd65221dd"></a>

### `get_max_contacts_reported() → int`

[rigid_body_2d.cpp, строка 512](../source/scene/9a26c1919b1a97.html#f44)

Возвращает значение свойства `max_contacts_reported`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-2921ec5a4544f0"></a>

### `set_use_custom_integrator(enable: bool) → void`

[rigid_body_2d.cpp, строка 475](../source/scene/9a26c1919b1a97.html#f37)

Записывает значение свойства `custom_integrator`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-03cbf468fe542e"></a>

### `is_using_custom_integrator() → bool`

[rigid_body_2d.cpp, строка 484](../source/scene/9a26c1919b1a97.html#f38)

Возвращает значение свойства `custom_integrator`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-4dd05cf72e0176"></a>

### `set_contact_monitor(enabled: bool) → void`

[rigid_body_2d.cpp, строка 599](../source/scene/9a26c1919b1a97.html#f62)

Записывает значение свойства `contact_monitor`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-d535dbc1d259d3"></a>

### `is_contact_monitor_enabled() → bool`

[rigid_body_2d.cpp, строка 628](../source/scene/9a26c1919b1a97.html#f63)

Возвращает значение свойства `contact_monitor`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-4103073108a31a"></a>

### `set_continuous_collision_detection_mode(mode: enum::RigidBody2D.CCDMode) → void`

[rigid_body_2d.cpp, строка 572](../source/scene/9a26c1919b1a97.html#f59)

Записывает значение свойства `continuous_cd`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-962ede4e308e49"></a>

### `get_continuous_collision_detection_mode() → enum::RigidBody2D.CCDMode`

[rigid_body_2d.cpp, строка 577](../source/scene/9a26c1919b1a97.html#f60)

Возвращает значение свойства `continuous_cd`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-a21bd7e685951c"></a>

### `set_constant_force(force: Vector2) → void`

[rigid_body_2d.cpp, строка 556](../source/scene/9a26c1919b1a97.html#f55)

Записывает значение свойства `constant_force`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-0ca9e1de70ed58"></a>

### `get_constant_force() → Vector2`

[rigid_body_2d.cpp, строка 560](../source/scene/9a26c1919b1a97.html#f56)

Возвращает значение свойства `constant_force`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-e220debd734c16"></a>

### `set_constant_torque(torque: float) → void`

[rigid_body_2d.cpp, строка 564](../source/scene/9a26c1919b1a97.html#f57)

Записывает значение свойства `constant_torque`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-bc804b078f46d9"></a>

### `get_constant_torque() → float`

[rigid_body_2d.cpp, строка 568](../source/scene/9a26c1919b1a97.html#f58)

Возвращает значение свойства `constant_torque`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-6f9f8ec6229036"></a>

### `set_sleeping(sleeping: bool) → void`

[rigid_body_2d.cpp, строка 488](../source/scene/9a26c1919b1a97.html#f39)

Записывает значение свойства `sleeping`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-6e5127e6e41e96"></a>

### `is_sleeping() → bool`

[rigid_body_2d.cpp, строка 502](../source/scene/9a26c1919b1a97.html#f42)

Возвращает значение свойства `sleeping`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-cf7911e5ce0e5c"></a>

### `set_can_sleep(able_to_sleep: bool) → void`

[rigid_body_2d.cpp, строка 493](../source/scene/9a26c1919b1a97.html#f40)

Записывает значение свойства `can_sleep`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-fe0659fb357744"></a>

### `is_able_to_sleep() → bool`

[rigid_body_2d.cpp, строка 498](../source/scene/9a26c1919b1a97.html#f41)

Возвращает значение свойства `can_sleep`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-e3215dc050b559"></a>

### `set_lock_rotation_enabled(lock_rotation: bool) → void`

[rigid_body_2d.cpp, строка 284](../source/scene/9a26c1919b1a97.html#f6)

Записывает значение свойства `lock_rotation`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-4bc37b43c44c57"></a>

### `is_lock_rotation_enabled() → bool`

[rigid_body_2d.cpp, строка 293](../source/scene/9a26c1919b1a97.html#f7)

Возвращает значение свойства `lock_rotation`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-4c811119dc3824"></a>

### `set_freeze_enabled(freeze_mode: bool) → void`

[rigid_body_2d.cpp, строка 297](../source/scene/9a26c1919b1a97.html#f8)

Записывает значение свойства `freeze`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-ceb63d75f17c10"></a>

### `is_freeze_enabled() → bool`

[rigid_body_2d.cpp, строка 306](../source/scene/9a26c1919b1a97.html#f9)

Возвращает значение свойства `freeze`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-d2c877e3a49957"></a>

### `set_freeze_mode(freeze_mode: enum::RigidBody2D.FreezeMode) → void`

[rigid_body_2d.cpp, строка 310](../source/scene/9a26c1919b1a97.html#f10)

Записывает значение свойства `freeze_mode`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-2692ac856cf2b1"></a>

### `get_freeze_mode() → enum::RigidBody2D.FreezeMode`

[rigid_body_2d.cpp, строка 319](../source/scene/9a26c1919b1a97.html#f11)

Возвращает значение свойства `freeze_mode`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/2d/physics/rigid_body_2d.cpp](../source/scene/9a26c1919b1a97.html)
