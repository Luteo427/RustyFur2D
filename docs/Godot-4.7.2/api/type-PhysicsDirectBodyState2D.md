# PhysicsDirectBodyState2D

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/PhysicsDirectBodyState2D.xml)

Предоставляет прямой доступ к физическому телу в [PhysicsServer2D](type-PhysicsServer2D.md).

Предоставляет прямой доступ к физическому телу в [PhysicsServer2D](type-PhysicsServer2D.md), позволяя безопасно изменять физические свойства. Этот объект передается через прямой обратный вызов состояния [RigidBody2D](type-RigidBody2D.md) и предназначен для изменения прямого состояния этого тела. См. `RigidBody2D._integrate_forces`.

core · Создание экземпляра через ClassDB отключено

## Руководства

- [Physics introduction](../manual/tutorials/physics/physics_introduction.html)
- [Ray-casting](../manual/tutorials/physics/ray-casting.html)

## Методы

<a id="entry-471dae51ac3477"></a>

### `add_constant_central_force(force: Vector2 = Vector2(0, 0)) → void`

Добавляет постоянную направленную силу, не влияя на вращение, которая продолжает применяться с течением времени, пока не будет очищена с помощью `constant_force = Vector2(0, 0)`. 
Это эквивалентно использованию `add_constant_force` в центре масс тела.

<a id="entry-72b225f22998da"></a>

### `add_constant_force(force: Vector2, position: Vector2 = Vector2(0, 0)) → void`

Добавляет к телу постоянную позиционную силу, которая продолжает применяться с течением времени, пока не будет очищена с помощью `constant_force = Vector2(0, 0)`.
`position` — это смещение от начала координат тела в глобальных координатах.

<a id="entry-e604389ec86699"></a>

### `add_constant_torque(torque: float) → void`

Добавляет постоянную вращательную силу, не влияя на положение, которая продолжает применяться с течением времени, пока не будет очищена с помощью `constant_torque = 0`.

<a id="entry-7e219f80cdd9b8"></a>

### `apply_central_force(force: Vector2 = Vector2(0, 0)) → void`

Применяет направленную силу, не влияя на вращение. Сила зависит от времени и должна применяться при каждом обновлении физики. 
Это эквивалентно использованию `apply_force` в центре масс тела.

<a id="entry-4d73457de87f61"></a>

### `apply_central_impulse(impulse: Vector2) → void`

Применяет направленный импульс, не влияя на вращение.
Импульс не зависит от времени! Применение импульса в каждом кадре приведет к силе, зависящей от частоты кадров. По этой причине его следует использовать только при моделировании одноразовых ударов (в противном случае используйте функции "_force").
Это эквивалентно использованию `apply_impulse` в центре масс тела.

<a id="entry-04c66cbe072f96"></a>

### `apply_force(force: Vector2, position: Vector2 = Vector2(0, 0)) → void`

Применяет позиционированную силу к телу. Сила зависит от времени и должна применяться при каждом обновлении физики.
`position` — это смещение от начала координат тела в глобальных координатах.

<a id="entry-1da7754659362c"></a>

### `apply_impulse(impulse: Vector2, position: Vector2 = Vector2(0, 0)) → void`

Применяет позиционированный импульс к телу.
Импульс не зависит от времени! Применение импульса в каждом кадре приведет к силе, зависящей от частоты кадров. По этой причине его следует использовать только при моделировании одноразовых ударов (в противном случае используйте функции "_force").
`position` — это смещение от начала координат тела в глобальных координатах.

<a id="entry-b4a25fa8d023c3"></a>

### `apply_torque(torque: float) → void`

Применяет вращательную силу, не влияя на положение. Сила зависит от времени и должна применяться при каждом обновлении физики.
**Примечание:** для работы требуется `inverse_inertia`. Чтобы иметь `inverse_inertia`, активный [CollisionShape2D](type-CollisionShape2D.md) должен быть дочерним элементом узла, или вы можете вручную задать `inverse_inertia`.

<a id="entry-cb5e62948ad930"></a>

### `apply_torque_impulse(impulse: float) → void`

Применяет вращательный импульс к телу, не влияя на положение.
Импульс не зависит от времени! Применение импульса в каждом кадре приведет к силе, зависящей от частоты кадров. По этой причине его следует использовать только при моделировании одноразовых ударов (в противном случае используйте функции "_force").
**Примечание:** для работы требуется `inverse_inertia`. Чтобы иметь `inverse_inertia`, активный [CollisionShape2D](type-CollisionShape2D.md) должен быть дочерним элементом узла, или вы можете вручную задать `inverse_inertia`.

<a id="entry-40bd1b070e4477"></a>

### `get_constant_force() → Vector2`

Модификаторы `const`

Возвращает общие постоянные позиционные силы тела, применяемые во время каждого обновления физики.
См. `add_constant_force` и `add_constant_central_force`.

<a id="entry-7d2300488556e1"></a>

### `get_constant_torque() → float`

Модификаторы `const`

Возвращает общие постоянные вращательные силы тела, применяемые во время каждого обновления физики.
См. `add_constant_torque`.

<a id="entry-6fad8cbb2eb96f"></a>

### `get_contact_collider(contact_idx: int) → RID`

Модификаторы `const`

Возвращает [RID](type-RID.md) коллайдера (collider).

<a id="entry-4eb3cfa994019a"></a>

### `get_contact_collider_id(contact_idx: int) → int`

Модификаторы `const`

Возвращает идентификатор объекта коллайдера.

<a id="entry-4c291b6fe6a83b"></a>

### `get_contact_collider_object(contact_idx: int) → Object`

[physics_server_2d.cpp, строка 67](../source/servers/4bda34a7f5e967.html#f1)

Модификаторы `const`

Возвращает объект коллайдера. Это зависит от того, как он был создан (возвращает узел сцены, если таковой использовался для его создания).

<a id="entry-fb5b55847b27ad"></a>

### `get_contact_collider_position(contact_idx: int) → Vector2`

Модификаторы `const`

Возвращает положение точки контакта на коллайдере в глобальной системе координат.

<a id="entry-ed05dac8ed3a06"></a>

### `get_contact_collider_shape(contact_idx: int) → int`

Модификаторы `const`

Возвращает индекс формы коллайдера.

<a id="entry-2caf4af0364f0b"></a>

### `get_contact_collider_velocity_at_position(contact_idx: int) → Vector2`

Модификаторы `const`

Возвращает вектор скорости в точке контакта коллайдера.

<a id="entry-6845ee6c5d0043"></a>

### `get_contact_count() → int`

Модификаторы `const`

Возвращает количество контактов этого тела с другими телами.
**Примечание:** По умолчанию возвращается 0, если тела не настроены на мониторинг контактов. См. `RigidBody2D.contact_monitor`.

<a id="entry-0ab8b52ada4de4"></a>

### `get_contact_impulse(contact_idx: int) → Vector2`

Модификаторы `const`

Возвращает импульс, созданный контактом.

<a id="entry-e81a6737b1a85e"></a>

### `get_contact_local_normal(contact_idx: int) → Vector2`

Модификаторы `const`

Возвращает локальную нормаль в точке контакта.

<a id="entry-99b6762f3b1ca6"></a>

### `get_contact_local_position(contact_idx: int) → Vector2`

Модификаторы `const`

Возвращает положение точки контакта на теле в глобальной системе координат.

<a id="entry-d578aafc239f7c"></a>

### `get_contact_local_shape(contact_idx: int) → int`

Модификаторы `const`

Возвращает локальный индекс формы столкновения.

<a id="entry-804844ba70befa"></a>

### `get_contact_local_velocity_at_position(contact_idx: int) → Vector2`

Модификаторы `const`

Возвращает вектор скорости в точке контакта тела.

<a id="entry-8997b5796d27af"></a>

### `get_space_state() → PhysicsDirectSpaceState2D`

Возвращает текущее состояние пространства, полезно для запросов.

<a id="entry-e9cc6fa0f0d234"></a>

### `get_velocity_at_local_position(local_position: Vector2) → Vector2`

Модификаторы `const`

Возвращает скорость тела в заданном относительном положении.
`local_position` — смещение относительно начала координат тела в глобальных координатах.

<a id="entry-e9516165097f97"></a>

### `integrate_forces() → void`

[physics_server_2d.cpp, строка 40](../source/servers/4bda34a7f5e967.html#f0)

Обновляет линейную и угловую скорость тела, применяя гравитацию и демпфирование в течение эквивалента одного физического тика.

<a id="entry-33a2981b673cff"></a>

### `set_constant_force(force: Vector2) → void`

Устанавливает общие постоянные позиционные силы тела, применяемые во время каждого обновления физики.
См. `add_constant_force` и `add_constant_central_force`.

<a id="entry-28afb62d126fa3"></a>

### `set_constant_torque(torque: float) → void`

Устанавливает общие постоянные вращательные силы тела, применяемые во время каждого обновления физики.
См. `add_constant_torque`.

## Свойства

<a id="entry-a58fb83ed86ab1"></a>

### `angular_velocity`

Тип `float` · Запись `set_angular_velocity` · Чтение `get_angular_velocity`

Скорость вращения тела в *радианах* в секунду.

<a id="entry-c769905e55531a"></a>

### `center_of_mass`

Тип `Vector2` · Чтение `get_center_of_mass`

Положение центра масс тела относительно центра тела в глобальной системе координат.

<a id="entry-f13744e00ae7e4"></a>

### `center_of_mass_local`

Тип `Vector2` · Чтение `get_center_of_mass_local`

Положение центра масс тела в локальной системе координат тела.

<a id="entry-21af4aaa5736c1"></a>

### `collision_layer`

Тип `int` · Запись `set_collision_layer` · Чтение `get_collision_layer`

Слой столкновений тела.

<a id="entry-ff21bb380e3399"></a>

### `collision_mask`

Тип `int` · Запись `set_collision_mask` · Чтение `get_collision_mask`

Маска столкновения тела.

<a id="entry-0d34f902b182e6"></a>

### `inverse_inertia`

Тип `float` · Чтение `get_inverse_inertia`

Величина, обратная инерции тела.

<a id="entry-36975aa907f6e2"></a>

### `inverse_mass`

Тип `float` · Чтение `get_inverse_mass`

Величина, обратная массе тела.

<a id="entry-1d4e7a1ad895af"></a>

### `linear_velocity`

Тип `Vector2` · Запись `set_linear_velocity` · Чтение `get_linear_velocity`

Линейная скорость тела в пикселях в секунду.

<a id="entry-8f48d3632ca75b"></a>

### `sleeping`

Тип `bool` · Запись `set_sleep_state` · Чтение `is_sleeping`

Если `true`, это тело в данный момент спит (не активно).

<a id="entry-589dd38e5c32b1"></a>

### `step`

Тип `float` · Чтение `get_step`

Временной шаг (дельта), используемый для симуляции.

<a id="entry-14a0fccd34f7c5"></a>

### `total_angular_damp`

Тип `float` · Чтение `get_total_angular_damp`

Скорость, при которой тело прекращает вращение, если на него не действуют никакие другие силы.

<a id="entry-2ac1685e924c39"></a>

### `total_gravity`

Тип `Vector2` · Чтение `get_total_gravity`

Суммарный вектор гравитации, действующий в данный момент на это тело.

<a id="entry-5a5a57bef89f3d"></a>

### `total_linear_damp`

Тип `float` · Чтение `get_total_linear_damp`

Скорость, с которой тело прекращает движение, если на него не действуют никакие другие силы.

<a id="entry-f0bebfaa0d43c8"></a>

### `transform`

Тип `Transform2D` · Запись `set_transform` · Чтение `get_transform`

Матрица трансформации тела.

## Дополнительные методы в дампе Windows

<a id="entry-5d68e20d0ad9e2"></a>

### `get_total_gravity() → Vector2`

Возвращает значение свойства `total_gravity`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-1766ca276cfd42"></a>

### `get_total_linear_damp() → float`

Возвращает значение свойства `total_linear_damp`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-738ab31155117c"></a>

### `get_total_angular_damp() → float`

Возвращает значение свойства `total_angular_damp`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-f5a456b1f95db6"></a>

### `get_center_of_mass() → Vector2`

Возвращает значение свойства `center_of_mass`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-cbefc0ed652198"></a>

### `get_center_of_mass_local() → Vector2`

Возвращает значение свойства `center_of_mass_local`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-4ecc317d5f4678"></a>

### `get_inverse_mass() → float`

Возвращает значение свойства `inverse_mass`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-d1b77b2237ec59"></a>

### `get_inverse_inertia() → float`

Возвращает значение свойства `inverse_inertia`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-5cd3ef0412ed75"></a>

### `set_linear_velocity(velocity: Vector2) → void`

Записывает значение свойства `linear_velocity`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-97bf220a6deac3"></a>

### `get_linear_velocity() → Vector2`

Возвращает значение свойства `linear_velocity`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-9a100ae08228d6"></a>

### `set_angular_velocity(velocity: float) → void`

Записывает значение свойства `angular_velocity`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-162740d71703af"></a>

### `get_angular_velocity() → float`

Возвращает значение свойства `angular_velocity`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-1e0dc5b66f7a33"></a>

### `set_transform(transform: Transform2D) → void`

Записывает значение свойства `transform`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-a1b2dd2bc00641"></a>

### `get_transform() → Transform2D`

Возвращает значение свойства `transform`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-b74e4ac60f6a5d"></a>

### `set_sleep_state(enabled: bool) → void`

Записывает значение свойства `sleeping`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-6e5127e6e41e96"></a>

### `is_sleeping() → bool`

Возвращает значение свойства `sleeping`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-78bc4c93ff9a42"></a>

### `set_collision_layer(layer: int) → void`

Записывает значение свойства `collision_layer`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-62cc84f405b740"></a>

### `get_collision_layer() → int`

Возвращает значение свойства `collision_layer`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-50deeaf2deeb85"></a>

### `set_collision_mask(mask: int) → void`

Записывает значение свойства `collision_mask`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-878622bdfe09f1"></a>

### `get_collision_mask() → int`

Возвращает значение свойства `collision_mask`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-d10f1ce50fee30"></a>

### `get_step() → float`

Возвращает значение свойства `step`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [servers/physics_2d/physics_server_2d.cpp](../source/servers/4bda34a7f5e967.html)
