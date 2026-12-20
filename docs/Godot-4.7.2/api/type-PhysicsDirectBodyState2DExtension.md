# PhysicsDirectBodyState2DExtension

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [PhysicsDirectBodyState2D](type-PhysicsDirectBodyState2D.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/PhysicsDirectBodyState2DExtension.xml)

Предоставляет виртуальные методы, которые можно переопределить для создания пользовательских реализаций [PhysicsDirectBodyState2D](type-PhysicsDirectBodyState2D.md).

Этот класс расширяет [PhysicsDirectBodyState2D](type-PhysicsDirectBodyState2D.md), предоставляя дополнительные виртуальные методы, которые можно переопределить. Когда эти методы переопределяются, они будут вызываться вместо внутренних методов физического сервера.
Предназначено для использования с GDExtension для создания пользовательских реализаций [PhysicsDirectBodyState2D](type-PhysicsDirectBodyState2D.md).

core · Создание экземпляра через ClassDB доступно

## Методы

<a id="entry-a2f100e4e64f44"></a>

### `_add_constant_central_force(force: Vector2) → void`

Модификаторы `virtual required`

Переопределяемая версия `PhysicsDirectBodyState2D.add_constant_central_force`.

<a id="entry-f6c6bf65153f93"></a>

### `_add_constant_force(force: Vector2, position: Vector2) → void`

Модификаторы `virtual required`

Переопределяемая версия `PhysicsDirectBodyState2D.add_constant_force`.

<a id="entry-978827939c8245"></a>

### `_add_constant_torque(torque: float) → void`

Модификаторы `virtual required`

Переопределяемая версия `PhysicsDirectBodyState2D.add_constant_torque`.

<a id="entry-985d95315b2304"></a>

### `_apply_central_force(force: Vector2) → void`

Модификаторы `virtual required`

Переопределяемая версия `PhysicsDirectBodyState2D.apply_central_force`.

<a id="entry-a80ca965b5020c"></a>

### `_apply_central_impulse(impulse: Vector2) → void`

Модификаторы `virtual required`

Переопределяемая версия `PhysicsDirectBodyState2D.apply_central_impulse`.

<a id="entry-180a17c9f20c0e"></a>

### `_apply_force(force: Vector2, position: Vector2) → void`

Модификаторы `virtual required`

Переопределяемая версия `PhysicsDirectBodyState2D.apply_force`.

<a id="entry-32ca5a5a338853"></a>

### `_apply_impulse(impulse: Vector2, position: Vector2) → void`

Модификаторы `virtual required`

Переопределяемая версия `PhysicsDirectBodyState2D.apply_impulse`.

<a id="entry-4fd1e8d07c901a"></a>

### `_apply_torque(torque: float) → void`

Модификаторы `virtual required`

Переопределяемая версия `PhysicsDirectBodyState2D.apply_torque`.

<a id="entry-eb11e1511a18b2"></a>

### `_apply_torque_impulse(impulse: float) → void`

Модификаторы `virtual required`

Переопределяемая версия `PhysicsDirectBodyState2D.apply_torque_impulse`.

<a id="entry-1599302142506b"></a>

### `_get_angular_velocity() → float`

Модификаторы `virtual required const`

Реализуйте переопределение поведения `PhysicsDirectBodyState2D.angular_velocity` и его соответствующего геттера.

<a id="entry-2dea3bf185f0e8"></a>

### `_get_center_of_mass() → Vector2`

Модификаторы `virtual required const`

Реализуйте переопределение поведения `PhysicsDirectBodyState2D.center_of_mass` и его соответствующего геттера.

<a id="entry-892af7c84480df"></a>

### `_get_center_of_mass_local() → Vector2`

Модификаторы `virtual required const`

Реализуйте переопределение поведения `PhysicsDirectBodyState2D.center_of_mass_local` и его соответствующего геттера.

<a id="entry-5f4e080bacdd38"></a>

### `_get_collision_layer() → int`

Модификаторы `virtual required const`

Точка входа реализации PhysicsDirectBodyState2DExtension. Сигнатура задаёт типы данных на границе между движком и расширением.

<a id="entry-4c7ad7762277d6"></a>

### `_get_collision_mask() → int`

Модификаторы `virtual required const`

Точка входа реализации PhysicsDirectBodyState2DExtension. Сигнатура задаёт типы данных на границе между движком и расширением.

<a id="entry-713fcf1a142059"></a>

### `_get_constant_force() → Vector2`

Модификаторы `virtual required const`

Переопределяемая версия `PhysicsDirectBodyState2D.get_constant_force`.

<a id="entry-1bdbc3352b1e99"></a>

### `_get_constant_torque() → float`

Модификаторы `virtual required const`

Переопределяемая версия `PhysicsDirectBodyState2D.get_constant_torque`.

<a id="entry-9687c3d4faf725"></a>

### `_get_contact_collider(contact_idx: int) → RID`

Модификаторы `virtual required const`

Переопределяемая версия `PhysicsDirectBodyState2D.get_contact_collider`.

<a id="entry-0a503546cb7e7a"></a>

### `_get_contact_collider_id(contact_idx: int) → int`

Модификаторы `virtual required const`

Переопределяемая версия `PhysicsDirectBodyState2D.get_contact_collider_id`.

<a id="entry-9745070260c6f1"></a>

### `_get_contact_collider_object(contact_idx: int) → Object`

Модификаторы `virtual required const`

Переопределяемая версия `PhysicsDirectBodyState2D.get_contact_collider_object`.

<a id="entry-e6d36e38c95585"></a>

### `_get_contact_collider_position(contact_idx: int) → Vector2`

Модификаторы `virtual required const`

Переопределяемая версия `PhysicsDirectBodyState2D.get_contact_collider_position`.

<a id="entry-2c2ac0a9807db8"></a>

### `_get_contact_collider_shape(contact_idx: int) → int`

Модификаторы `virtual required const`

Переопределяемая версия `PhysicsDirectBodyState2D.get_contact_collider_shape`.

<a id="entry-3531f0d9bc802a"></a>

### `_get_contact_collider_velocity_at_position(contact_idx: int) → Vector2`

Модификаторы `virtual required const`

Переопределяемая версия `PhysicsDirectBodyState2D.get_contact_collider_velocity_at_position`.

<a id="entry-b34190eaca7c02"></a>

### `_get_contact_count() → int`

Модификаторы `virtual required const`

Переопределяемая версия `PhysicsDirectBodyState2D.get_contact_count`.

<a id="entry-a8e42245b00ef4"></a>

### `_get_contact_impulse(contact_idx: int) → Vector2`

Модификаторы `virtual required const`

Переопределяемая версия `PhysicsDirectBodyState2D.get_contact_impulse`.

<a id="entry-e06541fe219e44"></a>

### `_get_contact_local_normal(contact_idx: int) → Vector2`

Модификаторы `virtual required const`

Переопределяемая версия `PhysicsDirectBodyState2D.get_contact_local_normal`.

<a id="entry-1129828b757670"></a>

### `_get_contact_local_position(contact_idx: int) → Vector2`

Модификаторы `virtual required const`

Переопределяемая версия `PhysicsDirectBodyState2D.get_contact_local_position`.

<a id="entry-6ae2c56d726993"></a>

### `_get_contact_local_shape(contact_idx: int) → int`

Модификаторы `virtual required const`

Переопределяемая версия `PhysicsDirectBodyState2D.get_contact_local_shape`.

<a id="entry-9ca52f682ad696"></a>

### `_get_contact_local_velocity_at_position(contact_idx: int) → Vector2`

Модификаторы `virtual required const`

Переопределяемая версия `PhysicsDirectBodyState2D.get_contact_local_velocity_at_position`.

<a id="entry-dd6f0cef70b75f"></a>

### `_get_inverse_inertia() → float`

Модификаторы `virtual required const`

Реализуйте переопределение поведения `PhysicsDirectBodyState2D.inverse_inertia` и его соответствующего геттера.

<a id="entry-b40e10cc23e929"></a>

### `_get_inverse_mass() → float`

Модификаторы `virtual required const`

Реализуйте переопределение поведения `PhysicsDirectBodyState2D.inverse_mass` и его соответствующего геттера.

<a id="entry-e47de7d62cd96f"></a>

### `_get_linear_velocity() → Vector2`

Модификаторы `virtual required const`

Реализуйте переопределение поведения `PhysicsDirectBodyState2D.linear_velocity` и его соответствующего геттера.

<a id="entry-85163c1ae33b93"></a>

### `_get_space_state() → PhysicsDirectSpaceState2D`

Модификаторы `virtual required`

Переопределяемая версия `PhysicsDirectBodyState2D.get_space_state`.

<a id="entry-e552cf79340261"></a>

### `_get_step() → float`

Модификаторы `virtual required const`

Реализуйте переопределение поведения `PhysicsDirectBodyState2D.step` и его соответствующего геттера.

<a id="entry-ea3585c8d3e7d7"></a>

### `_get_total_angular_damp() → float`

Модификаторы `virtual required const`

Реализуйте переопределение поведения `PhysicsDirectBodyState2D.total_angular_damp` и его соответствующего геттера.

<a id="entry-59758adea187e1"></a>

### `_get_total_gravity() → Vector2`

Модификаторы `virtual required const`

Реализуйте переопределение поведения `PhysicsDirectBodyState2D.total_gravity` и его соответствующего геттера.

<a id="entry-a8c7bfd3c191aa"></a>

### `_get_total_linear_damp() → float`

Модификаторы `virtual required const`

Реализуйте переопределение поведения `PhysicsDirectBodyState2D.total_linear_damp` и его соответствующего геттера.

<a id="entry-823ac7fb951377"></a>

### `_get_transform() → Transform2D`

Модификаторы `virtual required const`

Реализуйте переопределение поведения `PhysicsDirectBodyState2D.transform` и его соответствующего геттера.

<a id="entry-c3b75985a3ddf3"></a>

### `_get_velocity_at_local_position(local_position: Vector2) → Vector2`

Модификаторы `virtual required const`

Переопределяемая версия `PhysicsDirectBodyState2D.get_velocity_at_local_position`.

<a id="entry-a86a944cc4517a"></a>

### `_integrate_forces() → void`

Модификаторы `virtual required`

Переопределяемая версия `PhysicsDirectBodyState2D.integrate_forces`.

<a id="entry-4c91a853727286"></a>

### `_is_sleeping() → bool`

Модификаторы `virtual required const`

Реализуйте переопределение поведения `PhysicsDirectBodyState2D.sleeping` и его соответствующего геттера.

<a id="entry-26f79e401060ea"></a>

### `_set_angular_velocity(velocity: float) → void`

Модификаторы `virtual required`

Реализуйте переопределение поведения `PhysicsDirectBodyState2D.angular_velocity` и его соответствующего сеттера.

<a id="entry-7562be72a0197b"></a>

### `_set_collision_layer(layer: int) → void`

Модификаторы `virtual required`

Точка входа реализации PhysicsDirectBodyState2DExtension. Сигнатура задаёт типы данных на границе между движком и расширением.

<a id="entry-5fb512ae3bc98f"></a>

### `_set_collision_mask(mask: int) → void`

Модификаторы `virtual required`

Точка входа реализации PhysicsDirectBodyState2DExtension. Сигнатура задаёт типы данных на границе между движком и расширением.

<a id="entry-453389193bf0c0"></a>

### `_set_constant_force(force: Vector2) → void`

Модификаторы `virtual required`

Переопределяемая версия `PhysicsDirectBodyState2D.set_constant_force`.

<a id="entry-ef57c305b9ffc0"></a>

### `_set_constant_torque(torque: float) → void`

Модификаторы `virtual required`

Переопределяемая версия `PhysicsDirectBodyState2D.set_constant_torque`.

<a id="entry-b7950ff0a493e3"></a>

### `_set_linear_velocity(velocity: Vector2) → void`

Модификаторы `virtual required`

Реализуйте переопределение поведения `PhysicsDirectBodyState2D.linear_velocity` и его соответствующего сеттера.

<a id="entry-7b645921434f80"></a>

### `_set_sleep_state(enabled: bool) → void`

Модификаторы `virtual required`

Реализуйте переопределение поведения `PhysicsDirectBodyState2D.sleeping` и его соответствующего сеттера.

<a id="entry-5006656327231c"></a>

### `_set_transform(transform: Transform2D) → void`

Модификаторы `virtual required`

Реализуйте переопределение поведения `PhysicsDirectBodyState2D.transform` и его соответствующего сеттера.

## Реализация в исходниках

- [servers/physics_2d/physics_server_2d_extension.cpp](../source/servers/a3395704f0c81a.html)
