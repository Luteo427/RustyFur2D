# PhysicsDirectBodyState3D

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/PhysicsDirectBodyState3D.xml)

Предоставляет прямой доступ к физическому телу в [PhysicsServer3D](type-PhysicsServer3D.md).

Предоставляет прямой доступ к физическому телу в [PhysicsServer3D](type-PhysicsServer3D.md), позволяя безопасно изменять физические свойства. Этот объект передается через прямой обратный вызов состояния [RigidBody3D](type-RigidBody3D.md) и предназначен для изменения прямого состояния этого тела. См. `RigidBody3D._integrate_forces`.

core · Создание экземпляра через ClassDB отключено

## Руководства

- [Physics introduction](../manual/tutorials/physics/physics_introduction.html)
- [Ray-casting](../manual/tutorials/physics/ray-casting.html)

## Методы

<a id="entry-3ed2b38033a0a9"></a>

### `add_constant_central_force(force: Vector3 = Vector3(0, 0, 0)) → void`

Добавляет постоянную направленную силу, не влияя на вращение, которая продолжает применяться с течением времени, пока не будет очищена с помощью `constant_force = Vector3(0, 0, 0)`. 
Это эквивалентно использованию `add_constant_force` в центре масс тела.

<a id="entry-2bbe75876d3ae6"></a>

### `add_constant_force(force: Vector3, position: Vector3 = Vector3(0, 0, 0)) → void`

Добавляет к телу постоянную позиционную силу, которая продолжает применяться с течением времени, пока не будет очищена с помощью `constant_force = Vector3(0, 0, 0)`.
`position` — это смещение от начала координат тела в глобальных координатах.

<a id="entry-833ac9c5324a2a"></a>

### `add_constant_torque(torque: Vector3) → void`

Добавляет постоянную вращательную силу, не влияя на положение, которая продолжает применяться с течением времени, пока не будет очищена с помощью `constant_torque = Vector3(0, 0, 0)`.

<a id="entry-79b6bc1a41988b"></a>

### `apply_central_force(force: Vector3 = Vector3(0, 0, 0)) → void`

Применяет направленную силу, не влияя на вращение. Сила зависит от времени и должна применяться при каждом обновлении физики. 
Это эквивалентно использованию `apply_force` в центре масс тела.

<a id="entry-767c55494c1905"></a>

### `apply_central_impulse(impulse: Vector3 = Vector3(0, 0, 0)) → void`

Применяет направленный импульс, не влияя на вращение.
Импульс не зависит от времени! Применение импульса в каждом кадре приведет к силе, зависящей от частоты кадров. По этой причине его следует использовать только при моделировании одноразовых ударов (в противном случае используйте функции "_force").
Это эквивалентно использованию `apply_impulse` в центре масс тела.

<a id="entry-df77d8bae47bad"></a>

### `apply_force(force: Vector3, position: Vector3 = Vector3(0, 0, 0)) → void`

Применяет позиционированную силу к телу. Сила зависит от времени и должна применяться при каждом обновлении физики.
`position` — это смещение от начала координат тела в глобальных координатах.

<a id="entry-3ba486e0266c8f"></a>

### `apply_impulse(impulse: Vector3, position: Vector3 = Vector3(0, 0, 0)) → void`

Применяет позиционированный импульс к телу.
Импульс не зависит от времени! Применение импульса в каждом кадре приведет к силе, зависящей от частоты кадров. По этой причине его следует использовать только при моделировании одноразовых ударов (в противном случае используйте функции "_force").
`position` — это смещение от начала координат тела в глобальных координатах.

<a id="entry-9fb50422ee2f94"></a>

### `apply_torque(torque: Vector3) → void`

Применяет вращательную силу, не влияя на положение. Сила зависит от времени и должна применяться при каждом обновлении физики.
**Примечание:** для работы требуется `inverse_inertia`. Чтобы иметь `inverse_inertia`, активный [CollisionShape3D](type-CollisionShape3D.md) должен быть дочерним элементом узла, или вы можете вручную задать `inverse_inertia`.

<a id="entry-e24066419ed803"></a>

### `apply_torque_impulse(impulse: Vector3) → void`

Применяет вращательный импульс к телу, не влияя на положение.
Импульс не зависит от времени! Применение импульса в каждом кадре приведет к силе, зависящей от частоты кадров. По этой причине его следует использовать только при моделировании одноразовых ударов (в противном случае используйте функции "_force").
**Примечание:** для работы требуется `inverse_inertia`. Чтобы иметь `inverse_inertia`, активный [CollisionShape3D](type-CollisionShape3D.md) должен быть дочерним элементом узла, или вы можете вручную задать `inverse_inertia`.

<a id="entry-25564bdd66245f"></a>

### `get_constant_force() → Vector3`

Модификаторы `const`

Возвращает общие постоянные позиционные силы тела, применяемые во время каждого обновления физики.
См. `add_constant_force` и `add_constant_central_force`.

<a id="entry-1e124c2207055e"></a>

### `get_constant_torque() → Vector3`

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

[physics_server_3d.cpp, строка 85](../source/servers/6bde356ac604ae.html#f5)

Модификаторы `const`

Возвращает объект коллайдера.

<a id="entry-75add5b76f9e2e"></a>

### `get_contact_collider_position(contact_idx: int) → Vector3`

Модификаторы `const`

Возвращает положение точки контакта на коллайдере в глобальной системе координат.

<a id="entry-ed05dac8ed3a06"></a>

### `get_contact_collider_shape(contact_idx: int) → int`

Модификаторы `const`

Возвращает индекс формы коллайдера.

<a id="entry-3a6c821aad5c53"></a>

### `get_contact_collider_velocity_at_position(contact_idx: int) → Vector3`

Модификаторы `const`

Возвращает вектор линейной скорости в точке контакта коллайдера.

<a id="entry-6845ee6c5d0043"></a>

### `get_contact_count() → int`

Модификаторы `const`

Возвращает количество контактов этого тела с другими телами.
**Примечание:** По умолчанию возвращается 0, если тела не настроены на мониторинг контактов. См. `RigidBody3D.contact_monitor`.

<a id="entry-2425a036bf3b68"></a>

### `get_contact_impulse(contact_idx: int) → Vector3`

Модификаторы `const`

Импульс, создаваемый контактом.

<a id="entry-bedc2719dc63b2"></a>

### `get_contact_local_normal(contact_idx: int) → Vector3`

Модификаторы `const`

Возвращает локальную нормаль в точке контакта.

<a id="entry-b111de37cfe2dc"></a>

### `get_contact_local_position(contact_idx: int) → Vector3`

Модификаторы `const`

Возвращает положение точки контакта на теле в глобальной системе координат.

<a id="entry-d578aafc239f7c"></a>

### `get_contact_local_shape(contact_idx: int) → int`

Модификаторы `const`

Возвращает локальный индекс формы столкновения.

<a id="entry-afde3e85d128bc"></a>

### `get_contact_local_velocity_at_position(contact_idx: int) → Vector3`

Модификаторы `const`

Возвращает вектор линейной скорости в точке контакта тела.

<a id="entry-9e3892316c195e"></a>

### `get_space_state() → PhysicsDirectSpaceState3D`

Возвращает текущее состояние пространства, полезно для запросов.

<a id="entry-1359bb302843ae"></a>

### `get_velocity_at_local_position(local_position: Vector3) → Vector3`

Модификаторы `const`

Возвращает скорость тела в заданном относительном положении.
`local_position` — смещение относительно начала координат тела в глобальных координатах.

<a id="entry-e9516165097f97"></a>

### `integrate_forces() → void`

[physics_server_3d.cpp, строка 59](../source/servers/6bde356ac604ae.html#f4)

Обновляет линейную и угловую скорость тела, применяя гравитацию и демпфирование в течение эквивалента одного физического тика.

<a id="entry-0c5a127e11ea50"></a>

### `set_constant_force(force: Vector3) → void`

Устанавливает общие постоянные позиционные силы тела, применяемые во время каждого обновления физики.
См. `add_constant_force` и `add_constant_central_force`.

<a id="entry-8d2f1b56288157"></a>

### `set_constant_torque(torque: Vector3) → void`

Устанавливает общие постоянные вращательные силы тела, применяемые во время каждого обновления физики.
См. `add_constant_torque`.

## Свойства

<a id="entry-a58fb83ed86ab1"></a>

### `angular_velocity`

Тип `Vector3` · Запись `set_angular_velocity` · Чтение `get_angular_velocity`

Скорость вращения тела в *радианах* в секунду.

<a id="entry-c769905e55531a"></a>

### `center_of_mass`

Тип `Vector3` · Чтение `get_center_of_mass`

Положение центра масс тела относительно центра тела в глобальной системе координат.

<a id="entry-f13744e00ae7e4"></a>

### `center_of_mass_local`

Тип `Vector3` · Чтение `get_center_of_mass_local`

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

Тип `Vector3` · Чтение `get_inverse_inertia`

Величина, обратная инерции тела.

<a id="entry-ff8ff8f9bb0f58"></a>

### `inverse_inertia_tensor`

Тип `Basis` · Чтение `get_inverse_inertia_tensor`

Обратная величина тензора инерции тела.

<a id="entry-36975aa907f6e2"></a>

### `inverse_mass`

Тип `float` · Чтение `get_inverse_mass`

Величина, обратная массе тела.

<a id="entry-1d4e7a1ad895af"></a>

### `linear_velocity`

Тип `Vector3` · Запись `set_linear_velocity` · Чтение `get_linear_velocity`

Линейная скорость тела в единицах в секунду.

<a id="entry-a13c432e43ed93"></a>

### `principal_inertia_axes`

Тип `Basis` · Чтение `get_principal_inertia_axes`

Базис главных осей инерции физического тела.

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

Тип `Vector3` · Чтение `get_total_gravity`

Суммарный вектор гравитации, действующий в данный момент на это тело.

<a id="entry-5a5a57bef89f3d"></a>

### `total_linear_damp`

Тип `float` · Чтение `get_total_linear_damp`

Скорость, с которой тело прекращает движение, если на него не действуют никакие другие силы.

<a id="entry-f0bebfaa0d43c8"></a>

### `transform`

Тип `Transform3D` · Запись `set_transform` · Чтение `get_transform`

Матрица трансформации тела.

## Дополнительные методы в дампе Windows

<a id="entry-1549e0befbf0f7"></a>

### `get_total_gravity() → Vector3`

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

<a id="entry-31aa8805064254"></a>

### `get_center_of_mass() → Vector3`

Возвращает значение свойства `center_of_mass`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-16cece32fa7870"></a>

### `get_center_of_mass_local() → Vector3`

Возвращает значение свойства `center_of_mass_local`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-fd531ca307e3f1"></a>

### `get_principal_inertia_axes() → Basis`

Возвращает значение свойства `principal_inertia_axes`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-4ecc317d5f4678"></a>

### `get_inverse_mass() → float`

Возвращает значение свойства `inverse_mass`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-f9bb11d3c4ea1e"></a>

### `get_inverse_inertia() → Vector3`

Возвращает значение свойства `inverse_inertia`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-c179445af9ab12"></a>

### `get_inverse_inertia_tensor() → Basis`

Возвращает значение свойства `inverse_inertia_tensor`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-ba5a222c42b5a4"></a>

### `set_linear_velocity(velocity: Vector3) → void`

Записывает значение свойства `linear_velocity`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-6476b0b18ccc2b"></a>

### `get_linear_velocity() → Vector3`

Возвращает значение свойства `linear_velocity`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-be0c3b338ec474"></a>

### `set_angular_velocity(velocity: Vector3) → void`

Записывает значение свойства `angular_velocity`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-47475ac1f3a650"></a>

### `get_angular_velocity() → Vector3`

Возвращает значение свойства `angular_velocity`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-cee46efc120bec"></a>

### `set_transform(transform: Transform3D) → void`

Записывает значение свойства `transform`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-2b1767acf69fa4"></a>

### `get_transform() → Transform3D`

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

- [servers/physics_3d/physics_server_3d.cpp](../source/servers/6bde356ac604ae.html)
