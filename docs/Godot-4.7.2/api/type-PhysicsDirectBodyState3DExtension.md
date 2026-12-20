# PhysicsDirectBodyState3DExtension

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [PhysicsDirectBodyState3D](type-PhysicsDirectBodyState3D.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/PhysicsDirectBodyState3DExtension.xml)

Предоставляет виртуальные методы, которые можно переопределить для создания пользовательских реализаций [PhysicsDirectBodyState3D](type-PhysicsDirectBodyState3D.md).

Этот класс расширяет [PhysicsDirectBodyState3D](type-PhysicsDirectBodyState3D.md), предоставляя дополнительные виртуальные методы, которые можно переопределить. Когда эти методы переопределяются, они будут вызываться вместо внутренних методов физического сервера.
Предназначено для использования с GDExtension для создания пользовательских реализаций [PhysicsDirectBodyState3D](type-PhysicsDirectBodyState3D.md).

core · Создание экземпляра через ClassDB доступно

## Методы

<a id="entry-bc19a829b14d14"></a>

### `_add_constant_central_force(force: Vector3) → void`

Модификаторы `virtual required`

Обработчик операции `PhysicsDirectBodyState3D.add_constant_central_force`. Контракт базового метода приведён ниже.

Добавляет постоянную направленную силу, не влияя на вращение, которая продолжает применяться с течением времени, пока не будет очищена с помощью `constant_force = Vector3(0, 0, 0)`. 
Это эквивалентно использованию `add_constant_force` в центре масс тела.

<a id="entry-87aa8d7ef1d085"></a>

### `_add_constant_force(force: Vector3, position: Vector3) → void`

Модификаторы `virtual required`

Обработчик операции `PhysicsDirectBodyState3D.add_constant_force`. Контракт базового метода приведён ниже.

Добавляет к телу постоянную позиционную силу, которая продолжает применяться с течением времени, пока не будет очищена с помощью `constant_force = Vector3(0, 0, 0)`.
`position` — это смещение от начала координат тела в глобальных координатах.

<a id="entry-2db2ca435e528d"></a>

### `_add_constant_torque(torque: Vector3) → void`

Модификаторы `virtual required`

Обработчик операции `PhysicsDirectBodyState3D.add_constant_torque`. Контракт базового метода приведён ниже.

Добавляет постоянную вращательную силу, не влияя на положение, которая продолжает применяться с течением времени, пока не будет очищена с помощью `constant_torque = Vector3(0, 0, 0)`.

<a id="entry-a8b160e9e94dfe"></a>

### `_apply_central_force(force: Vector3) → void`

Модификаторы `virtual required`

Обработчик операции `PhysicsDirectBodyState3D.apply_central_force`. Контракт базового метода приведён ниже.

Применяет направленную силу, не влияя на вращение. Сила зависит от времени и должна применяться при каждом обновлении физики. 
Это эквивалентно использованию `apply_force` в центре масс тела.

<a id="entry-335a04226caec1"></a>

### `_apply_central_impulse(impulse: Vector3) → void`

Модификаторы `virtual required`

Обработчик операции `PhysicsDirectBodyState3D.apply_central_impulse`. Контракт базового метода приведён ниже.

Применяет направленный импульс, не влияя на вращение.
Импульс не зависит от времени! Применение импульса в каждом кадре приведет к силе, зависящей от частоты кадров. По этой причине его следует использовать только при моделировании одноразовых ударов (в противном случае используйте функции "_force").
Это эквивалентно использованию `apply_impulse` в центре масс тела.

<a id="entry-c5a9dadb743c78"></a>

### `_apply_force(force: Vector3, position: Vector3) → void`

Модификаторы `virtual required`

Обработчик операции `PhysicsDirectBodyState3D.apply_force`. Контракт базового метода приведён ниже.

Применяет позиционированную силу к телу. Сила зависит от времени и должна применяться при каждом обновлении физики.
`position` — это смещение от начала координат тела в глобальных координатах.

<a id="entry-b35c19f09ce29a"></a>

### `_apply_impulse(impulse: Vector3, position: Vector3) → void`

Модификаторы `virtual required`

Обработчик операции `PhysicsDirectBodyState3D.apply_impulse`. Контракт базового метода приведён ниже.

Применяет позиционированный импульс к телу.
Импульс не зависит от времени! Применение импульса в каждом кадре приведет к силе, зависящей от частоты кадров. По этой причине его следует использовать только при моделировании одноразовых ударов (в противном случае используйте функции "_force").
`position` — это смещение от начала координат тела в глобальных координатах.

<a id="entry-6dfd73682fea0d"></a>

### `_apply_torque(torque: Vector3) → void`

Модификаторы `virtual required`

Обработчик операции `PhysicsDirectBodyState3D.apply_torque`. Контракт базового метода приведён ниже.

Применяет вращательную силу, не влияя на положение. Сила зависит от времени и должна применяться при каждом обновлении физики.
**Примечание:** для работы требуется `inverse_inertia`. Чтобы иметь `inverse_inertia`, активный [CollisionShape3D](type-CollisionShape3D.md) должен быть дочерним элементом узла, или вы можете вручную задать `inverse_inertia`.

<a id="entry-8e9074b86c0236"></a>

### `_apply_torque_impulse(impulse: Vector3) → void`

Модификаторы `virtual required`

Обработчик операции `PhysicsDirectBodyState3D.apply_torque_impulse`. Контракт базового метода приведён ниже.

Применяет вращательный импульс к телу, не влияя на положение.
Импульс не зависит от времени! Применение импульса в каждом кадре приведет к силе, зависящей от частоты кадров. По этой причине его следует использовать только при моделировании одноразовых ударов (в противном случае используйте функции "_force").
**Примечание:** для работы требуется `inverse_inertia`. Чтобы иметь `inverse_inertia`, активный [CollisionShape3D](type-CollisionShape3D.md) должен быть дочерним элементом узла, или вы можете вручную задать `inverse_inertia`.

<a id="entry-8ee6ca55d75da7"></a>

### `_get_angular_velocity() → Vector3`

Модификаторы `virtual required const`

Точка входа реализации PhysicsDirectBodyState3DExtension. Сигнатура задаёт типы данных на границе между движком и расширением.

<a id="entry-a15f1e80a9e17f"></a>

### `_get_center_of_mass() → Vector3`

Модификаторы `virtual required const`

Точка входа реализации PhysicsDirectBodyState3DExtension. Сигнатура задаёт типы данных на границе между движком и расширением.

<a id="entry-86d419f373091b"></a>

### `_get_center_of_mass_local() → Vector3`

Модификаторы `virtual required const`

Точка входа реализации PhysicsDirectBodyState3DExtension. Сигнатура задаёт типы данных на границе между движком и расширением.

<a id="entry-5f4e080bacdd38"></a>

### `_get_collision_layer() → int`

Модификаторы `virtual required const`

Точка входа реализации PhysicsDirectBodyState3DExtension. Сигнатура задаёт типы данных на границе между движком и расширением.

<a id="entry-4c7ad7762277d6"></a>

### `_get_collision_mask() → int`

Модификаторы `virtual required const`

Точка входа реализации PhysicsDirectBodyState3DExtension. Сигнатура задаёт типы данных на границе между движком и расширением.

<a id="entry-bd98fd14ce6436"></a>

### `_get_constant_force() → Vector3`

Модификаторы `virtual required const`

Обработчик операции `PhysicsDirectBodyState3D.get_constant_force`. Контракт базового метода приведён ниже.

Возвращает общие постоянные позиционные силы тела, применяемые во время каждого обновления физики.
См. `add_constant_force` и `add_constant_central_force`.

<a id="entry-575a280f496b0b"></a>

### `_get_constant_torque() → Vector3`

Модификаторы `virtual required const`

Обработчик операции `PhysicsDirectBodyState3D.get_constant_torque`. Контракт базового метода приведён ниже.

Возвращает общие постоянные вращательные силы тела, применяемые во время каждого обновления физики.
См. `add_constant_torque`.

<a id="entry-9687c3d4faf725"></a>

### `_get_contact_collider(contact_idx: int) → RID`

Модификаторы `virtual required const`

Обработчик операции `PhysicsDirectBodyState3D.get_contact_collider`. Контракт базового метода приведён ниже.

Возвращает [RID](type-RID.md) коллайдера (collider).

<a id="entry-0a503546cb7e7a"></a>

### `_get_contact_collider_id(contact_idx: int) → int`

Модификаторы `virtual required const`

Обработчик операции `PhysicsDirectBodyState3D.get_contact_collider_id`. Контракт базового метода приведён ниже.

Возвращает идентификатор объекта коллайдера.

<a id="entry-9745070260c6f1"></a>

### `_get_contact_collider_object(contact_idx: int) → Object`

Модификаторы `virtual required const`

Обработчик операции `PhysicsDirectBodyState3D.get_contact_collider_object`. Контракт базового метода приведён ниже.

Возвращает объект коллайдера.

<a id="entry-ca13acac91bb70"></a>

### `_get_contact_collider_position(contact_idx: int) → Vector3`

Модификаторы `virtual required const`

Обработчик операции `PhysicsDirectBodyState3D.get_contact_collider_position`. Контракт базового метода приведён ниже.

Возвращает положение точки контакта на коллайдере в глобальной системе координат.

<a id="entry-2c2ac0a9807db8"></a>

### `_get_contact_collider_shape(contact_idx: int) → int`

Модификаторы `virtual required const`

Обработчик операции `PhysicsDirectBodyState3D.get_contact_collider_shape`. Контракт базового метода приведён ниже.

Возвращает индекс формы коллайдера.

<a id="entry-48eb49291a1221"></a>

### `_get_contact_collider_velocity_at_position(contact_idx: int) → Vector3`

Модификаторы `virtual required const`

Обработчик операции `PhysicsDirectBodyState3D.get_contact_collider_velocity_at_position`. Контракт базового метода приведён ниже.

Возвращает вектор линейной скорости в точке контакта коллайдера.

<a id="entry-b34190eaca7c02"></a>

### `_get_contact_count() → int`

Модификаторы `virtual required const`

Обработчик операции `PhysicsDirectBodyState3D.get_contact_count`. Контракт базового метода приведён ниже.

Возвращает количество контактов этого тела с другими телами.
**Примечание:** По умолчанию возвращается 0, если тела не настроены на мониторинг контактов. См. `RigidBody3D.contact_monitor`.

<a id="entry-c35865619c3df0"></a>

### `_get_contact_impulse(contact_idx: int) → Vector3`

Модификаторы `virtual required const`

Обработчик операции `PhysicsDirectBodyState3D.get_contact_impulse`. Контракт базового метода приведён ниже.

Импульс, создаваемый контактом.

<a id="entry-aa689b439df6dc"></a>

### `_get_contact_local_normal(contact_idx: int) → Vector3`

Модификаторы `virtual required const`

Обработчик операции `PhysicsDirectBodyState3D.get_contact_local_normal`. Контракт базового метода приведён ниже.

Возвращает локальную нормаль в точке контакта.

<a id="entry-753238616593b4"></a>

### `_get_contact_local_position(contact_idx: int) → Vector3`

Модификаторы `virtual required const`

Обработчик операции `PhysicsDirectBodyState3D.get_contact_local_position`. Контракт базового метода приведён ниже.

Возвращает положение точки контакта на теле в глобальной системе координат.

<a id="entry-6ae2c56d726993"></a>

### `_get_contact_local_shape(contact_idx: int) → int`

Модификаторы `virtual required const`

Обработчик операции `PhysicsDirectBodyState3D.get_contact_local_shape`. Контракт базового метода приведён ниже.

Возвращает локальный индекс формы столкновения.

<a id="entry-dbaed3a595129c"></a>

### `_get_contact_local_velocity_at_position(contact_idx: int) → Vector3`

Модификаторы `virtual required const`

Обработчик операции `PhysicsDirectBodyState3D.get_contact_local_velocity_at_position`. Контракт базового метода приведён ниже.

Возвращает вектор линейной скорости в точке контакта тела.

<a id="entry-dcd0d8b89e3434"></a>

### `_get_inverse_inertia() → Vector3`

Модификаторы `virtual required const`

Точка входа реализации PhysicsDirectBodyState3DExtension. Сигнатура задаёт типы данных на границе между движком и расширением.

<a id="entry-75b6a6fe63c6ce"></a>

### `_get_inverse_inertia_tensor() → Basis`

Модификаторы `virtual required const`

Точка входа реализации PhysicsDirectBodyState3DExtension. Сигнатура задаёт типы данных на границе между движком и расширением.

<a id="entry-b40e10cc23e929"></a>

### `_get_inverse_mass() → float`

Модификаторы `virtual required const`

Точка входа реализации PhysicsDirectBodyState3DExtension. Сигнатура задаёт типы данных на границе между движком и расширением.

<a id="entry-f029f14c092fcc"></a>

### `_get_linear_velocity() → Vector3`

Модификаторы `virtual required const`

Точка входа реализации PhysicsDirectBodyState3DExtension. Сигнатура задаёт типы данных на границе между движком и расширением.

<a id="entry-b48b1db025674b"></a>

### `_get_principal_inertia_axes() → Basis`

Модификаторы `virtual required const`

Точка входа реализации PhysicsDirectBodyState3DExtension. Сигнатура задаёт типы данных на границе между движком и расширением.

<a id="entry-738da38edd10ad"></a>

### `_get_space_state() → PhysicsDirectSpaceState3D`

Модификаторы `virtual required`

Обработчик операции `PhysicsDirectBodyState3D.get_space_state`. Контракт базового метода приведён ниже.

Возвращает текущее состояние пространства, полезно для запросов.

<a id="entry-e552cf79340261"></a>

### `_get_step() → float`

Модификаторы `virtual required const`

Точка входа реализации PhysicsDirectBodyState3DExtension. Сигнатура задаёт типы данных на границе между движком и расширением.

<a id="entry-ea3585c8d3e7d7"></a>

### `_get_total_angular_damp() → float`

Модификаторы `virtual required const`

Точка входа реализации PhysicsDirectBodyState3DExtension. Сигнатура задаёт типы данных на границе между движком и расширением.

<a id="entry-27627d81578e86"></a>

### `_get_total_gravity() → Vector3`

Модификаторы `virtual required const`

Точка входа реализации PhysicsDirectBodyState3DExtension. Сигнатура задаёт типы данных на границе между движком и расширением.

<a id="entry-a8c7bfd3c191aa"></a>

### `_get_total_linear_damp() → float`

Модификаторы `virtual required const`

Точка входа реализации PhysicsDirectBodyState3DExtension. Сигнатура задаёт типы данных на границе между движком и расширением.

<a id="entry-a0d1e209b8d559"></a>

### `_get_transform() → Transform3D`

Модификаторы `virtual required const`

Точка входа реализации PhysicsDirectBodyState3DExtension. Сигнатура задаёт типы данных на границе между движком и расширением.

<a id="entry-37acb809b548ac"></a>

### `_get_velocity_at_local_position(local_position: Vector3) → Vector3`

Модификаторы `virtual required const`

Обработчик операции `PhysicsDirectBodyState3D.get_velocity_at_local_position`. Контракт базового метода приведён ниже.

Возвращает скорость тела в заданном относительном положении.
`local_position` — смещение относительно начала координат тела в глобальных координатах.

<a id="entry-a86a944cc4517a"></a>

### `_integrate_forces() → void`

Модификаторы `virtual required`

Обработчик операции `PhysicsDirectBodyState3D.integrate_forces`. Контракт базового метода приведён ниже.

Обновляет линейную и угловую скорость тела, применяя гравитацию и демпфирование в течение эквивалента одного физического тика.

<a id="entry-4c91a853727286"></a>

### `_is_sleeping() → bool`

Модификаторы `virtual required const`

Точка входа реализации PhysicsDirectBodyState3DExtension. Сигнатура задаёт типы данных на границе между движком и расширением.

<a id="entry-6a973808be685a"></a>

### `_set_angular_velocity(velocity: Vector3) → void`

Модификаторы `virtual required`

Точка входа реализации PhysicsDirectBodyState3DExtension. Сигнатура задаёт типы данных на границе между движком и расширением.

<a id="entry-7562be72a0197b"></a>

### `_set_collision_layer(layer: int) → void`

Модификаторы `virtual required`

Точка входа реализации PhysicsDirectBodyState3DExtension. Сигнатура задаёт типы данных на границе между движком и расширением.

<a id="entry-5fb512ae3bc98f"></a>

### `_set_collision_mask(mask: int) → void`

Модификаторы `virtual required`

Точка входа реализации PhysicsDirectBodyState3DExtension. Сигнатура задаёт типы данных на границе между движком и расширением.

<a id="entry-2ee7864378d532"></a>

### `_set_constant_force(force: Vector3) → void`

Модификаторы `virtual required`

Обработчик операции `PhysicsDirectBodyState3D.set_constant_force`. Контракт базового метода приведён ниже.

Устанавливает общие постоянные позиционные силы тела, применяемые во время каждого обновления физики.
См. `add_constant_force` и `add_constant_central_force`.

<a id="entry-073816428cd7d7"></a>

### `_set_constant_torque(torque: Vector3) → void`

Модификаторы `virtual required`

Обработчик операции `PhysicsDirectBodyState3D.set_constant_torque`. Контракт базового метода приведён ниже.

Устанавливает общие постоянные вращательные силы тела, применяемые во время каждого обновления физики.
См. `add_constant_torque`.

<a id="entry-bc9f1b7ff4a34e"></a>

### `_set_linear_velocity(velocity: Vector3) → void`

Модификаторы `virtual required`

Точка входа реализации PhysicsDirectBodyState3DExtension. Сигнатура задаёт типы данных на границе между движком и расширением.

<a id="entry-7b645921434f80"></a>

### `_set_sleep_state(enabled: bool) → void`

Модификаторы `virtual required`

Точка входа реализации PhysicsDirectBodyState3DExtension. Сигнатура задаёт типы данных на границе между движком и расширением.

<a id="entry-f0e6083e95ae56"></a>

### `_set_transform(transform: Transform3D) → void`

Модификаторы `virtual required`

Точка входа реализации PhysicsDirectBodyState3DExtension. Сигнатура задаёт типы данных на границе между движком и расширением.

## Реализация в исходниках

- [servers/physics_3d/physics_server_3d_extension.cpp](../source/servers/40e70433bb0a80.html)
