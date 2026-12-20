# PhysicalBone3D

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [PhysicsBody3D](type-PhysicsBody3D.md) → [CollisionObject3D](type-CollisionObject3D.md) → [Node3D](type-Node3D.md) → [Node](type-Node.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/PhysicalBone3D.xml)

Физическое тело, используемое для того, чтобы кости в [Skeleton3D](type-Skeleton3D.md) реагировали на физику.

Узел [PhysicalBone3D](type-PhysicalBone3D.md) — это физическое тело, которое можно использовать для того, чтобы кости в [Skeleton3D](type-Skeleton3D.md) реагировали на физику.
**Примечание:** Для обнаружения физических костей с помощью raycasts свойство `SkeletonModifier3D.active` родительского [PhysicalBoneSimulator3D](type-PhysicalBoneSimulator3D.md) должно быть `true`, а кость [Skeleton3D](type-Skeleton3D.md) должна быть правильно назначена [PhysicalBone3D](type-PhysicalBone3D.md); это означает, что `get_bone_id` должен возвращать действительный идентификатор (`>= 0`).

core · Создание экземпляра через ClassDB доступно

## Руководства

- [Ragdoll System](../manual/tutorials/physics/ragdoll_system.html)

## Методы

<a id="entry-2d08e579ae5cbf"></a>

### `_integrate_forces(state: PhysicsDirectBodyState3D) → void`

Модификаторы `virtual`

Вызывается во время обработки физики, позволяя вам читать и безопасно изменять состояние симуляции для объекта. По умолчанию он вызывается перед стандартной интеграцией силы, но свойство `custom_integrator` позволяет вам отключить стандартную интеграцию силы и выполнить полностью настраиваемую интеграцию силы для тела.

<a id="entry-4241ced724a944"></a>

### `apply_central_impulse(impulse: Vector3) → void`

[physical_bone_3d.cpp, строка 53](../source/scene/542a00adba6a06.html#f3)

Применяет направленный импульс, не влияя на вращение.
Импульс не зависит от времени! Применение импульса в каждом кадре приведет к силе, зависящей от частоты кадров. По этой причине его следует использовать только при моделировании одноразовых ударов (в противном случае используйте функции "_integrate_forces").
Это эквивалентно использованию `apply_impulse` в центре масс тела.

<a id="entry-3ba486e0266c8f"></a>

### `apply_impulse(impulse: Vector3, position: Vector3 = Vector3(0, 0, 0)) → void`

[physical_bone_3d.cpp, строка 57](../source/scene/542a00adba6a06.html#f4)

Применяет позиционированный импульс к PhysicsBone3D.
Импульс не зависит от времени! Применение импульса в каждом кадре приведет к силе, зависящей от частоты кадров. По этой причине его следует использовать только при моделировании одноразовых ударов (в противном случае используйте функции "_integrate_forces").
`position` — это смещение от начала координат PhysicsBone3D в глобальных координатах.

<a id="entry-91aad76d250493"></a>

### `get_bone_id() → int`

[physical_bone_3d.h, строка 238](../source/scene/3990bddbe3b68a.html#f7)

Модификаторы `const`

Возвращает уникальный идентификатор PhysicsBone3D.

<a id="entry-adb956b1f17b5a"></a>

### `get_simulate_physics() → bool`

[physical_bone_3d.cpp, строка 1176](../source/scene/542a00adba6a06.html#f55)

Возвращает `true`, если PhysicsBone3D разрешено моделировать физику.

<a id="entry-65761353f7aa64"></a>

### `is_simulating_physics() → bool`

[physical_bone_3d.cpp, строка 1180](../source/scene/542a00adba6a06.html#f56)

Возвращает `true`, если PhysicsBone3D в данный момент моделирует физику.

## Свойства

<a id="entry-f0138763a66835"></a>

### `angular_damp`

Тип `float` · Запись `set_angular_damp` · Чтение `get_angular_damp` · По умолчанию `0.0`

Демпфирует вращение тела. По умолчанию тело будет использовать настройку проекта `ProjectSettings.physics/3d/default_angular_damp` или любое переопределение значения, заданное [Area3D](type-Area3D.md), в котором находится тело. В зависимости от `angular_damp_mode` вы можете задать `angular_damp` для добавления или замены значения демпфирования тела.
Подробнее о демпфировании см. в `ProjectSettings.physics/3d/default_angular_damp`.

<a id="entry-d95a381676816f"></a>

### `angular_damp_mode`

Тип `int` · Запись `set_angular_damp_mode` · Чтение `get_angular_damp_mode` · Перечисление `PhysicalBone3D.DampMode` · По умолчанию `0`

Определяет, как применяется `angular_damp`.

<a id="entry-a58fb83ed86ab1"></a>

### `angular_velocity`

Тип `Vector3` · Запись `set_angular_velocity` · Чтение `get_angular_velocity` · По умолчанию `Vector3(0, 0, 0)`

Скорость вращения PhysicalBone3D в *радианах* в секунду.

<a id="entry-16e495b3a334d5"></a>

### `body_offset`

Тип `Transform3D` · Запись `set_body_offset` · Чтение `get_body_offset` · По умолчанию `Transform3D(1, 0, 0, 0, 1, 0, 0, 0, 1, 0, 0, 0)`

Устанавливает трансформацию тела.

<a id="entry-908463175906d0"></a>

### `bounce`

Тип `float` · Запись `set_bounce` · Чтение `get_bounce` · По умолчанию `0.0`

Упругость тела. Значения варьируются от `0` (без отскока) до `1` (полная упругость).
**Примечание:** Даже если `bounce` установлен на `1.0`, часть энергии будет потеряна со временем из-за линейного и углового затухания. Чтобы иметь [PhysicalBone3D](type-PhysicalBone3D.md), который сохраняет всю свою энергию с течением времени, установите `bounce` на `1.0`, `linear_damp_mode` на `DAMP_MODE_REPLACE`, `linear_damp` на `0.0`, `angular_damp_mode` на `DAMP_MODE_REPLACE` и `angular_damp` на `0.0`.

<a id="entry-e233c8bc6e9e82"></a>

### `can_sleep`

Тип `bool` · Запись `set_can_sleep` · Чтение `is_able_to_sleep` · По умолчанию `true`

Если `true`, тело деактивируется при отсутствии движения, поэтому оно не будет участвовать в симуляции, пока не будет разбужено внешней силой.

<a id="entry-04d07255602522"></a>

### `custom_integrator`

Тип `bool` · Запись `set_use_custom_integrator` · Чтение `is_using_custom_integrator` · По умолчанию `false`

Если `true`, стандартная интеграция силы (например, гравитация или демпфирование) будет отключена для этого тела. За исключением реакции на столкновение, тело будет двигаться только так, как определено методом `_integrate_forces`, если этот виртуальный метод переопределен.
Установка этого свойства вызовет метод `PhysicsServer3D.body_set_omit_force_integration` внутренне.

<a id="entry-2678e1dfc9be3d"></a>

### `friction`

Тип `float` · Запись `set_friction` · Чтение `get_friction` · По умолчанию `1.0`

Трение тела от `0` (отсутствие трения) до `1` (максимальное трение).

<a id="entry-28a08377f7fe8d"></a>

### `gravity_scale`

Тип `float` · Запись `set_gravity_scale` · Чтение `get_gravity_scale` · По умолчанию `1.0`

Это умножается на `ProjectSettings.physics/3d/default_gravity`, чтобы получить гравитацию этого тела. Например, значение `1.0` применит нормальную гравитацию, `2.0` применит двойную гравитацию, а `0.5` применит половину гравитации к этому телу.

<a id="entry-22d4ebf5211358"></a>

### `joint_offset`

Тип `Transform3D` · Запись `set_joint_offset` · Чтение `get_joint_offset` · По умолчанию `Transform3D(1, 0, 0, 0, 1, 0, 0, 0, 1, 0, 0, 0)`

Устанавливает преобразование сочленения.

<a id="entry-f416a8d979e2a9"></a>

### `joint_rotation`

Тип `Vector3` · Запись `set_joint_rotation` · Чтение `get_joint_rotation` · По умолчанию `Vector3(0, 0, 0)`

Задает угол поворота сочленения в радианах.

<a id="entry-9fba3e00cb9f5c"></a>

### `joint_type`

Тип `int` · Запись `set_joint_type` · Чтение `get_joint_type` · Перечисление `PhysicalBone3D.JointType` · По умолчанию `0`

Устанавливает тип соединения.

<a id="entry-d463c446b4a905"></a>

### `linear_damp`

Тип `float` · Запись `set_linear_damp` · Чтение `get_linear_damp` · По умолчанию `0.0`

Демпфирует движение тела. По умолчанию тело будет использовать `ProjectSettings.physics/3d/default_linear_damp` или любое переопределение значения, заданное [Area3D](type-Area3D.md), в котором находится тело. В зависимости от `linear_damp_mode`, `linear_damp` может быть добавлен или заменен значением демпфирования тела.
Подробнее о демпфировании см. `ProjectSettings.physics/3d/default_linear_damp`.

<a id="entry-1781e2dff134cc"></a>

### `linear_damp_mode`

Тип `int` · Запись `set_linear_damp_mode` · Чтение `get_linear_damp_mode` · Перечисление `PhysicalBone3D.DampMode` · По умолчанию `0`

Определяет, как применяется `linear_damp`.

<a id="entry-1d4e7a1ad895af"></a>

### `linear_velocity`

Тип `Vector3` · Запись `set_linear_velocity` · Чтение `get_linear_velocity` · По умолчанию `Vector3(0, 0, 0)`

Линейная скорость тела в единицах в секунду. Может использоваться спорадически, но **не устанавливайте это в каждом кадре**, потому что физика может работать в другом потоке и работать с другой гранулярностью. Используйте `_integrate_forces` в качестве цикла процесса для точного управления состоянием тела.

<a id="entry-6d5014b2825a5f"></a>

### `mass`

Тип `float` · Запись `set_mass` · Чтение `get_mass` · По умолчанию `1.0`

Масса тела.

## Константы и перечисления

<a id="entry-3b363b63ec638c"></a>

### `DAMP_MODE_COMBINE`

Значение `0` · Перечисление `DampMode`

В этом режиме значение демпфирования тела добавляется к любому значению, заданному в областях, или к значению по умолчанию.

<a id="entry-bfa6542cb851d4"></a>

### `DAMP_MODE_REPLACE`

Значение `1` · Перечисление `DampMode`

В этом режиме значение демпфирования тела заменяет любое значение, заданное в областях, или значение по умолчанию.

<a id="entry-f2be76b112d693"></a>

### `JOINT_TYPE_NONE`

Значение `0` · Перечисление `JointType`

К PhysicsBone3D не применяется ни одного сочленения.

<a id="entry-4637066ccfd2c2"></a>

### `JOINT_TYPE_PIN`

Значение `1` · Перечисление `JointType`

К PhysicsBone3D применено штифтовое соединение.

<a id="entry-9ffe7e45230b70"></a>

### `JOINT_TYPE_CONE`

Значение `2` · Перечисление `JointType`

К PhysicsBone3D применено коническое соединение.

<a id="entry-789c5344be7c0c"></a>

### `JOINT_TYPE_HINGE`

Значение `3` · Перечисление `JointType`

К PhysicsBone3D применено шарнирное соединение.

<a id="entry-a5e3a2b4595d5c"></a>

### `JOINT_TYPE_SLIDER`

Значение `4` · Перечисление `JointType`

К PhysicsBone3D применено скользящее соединение.

<a id="entry-dc0b1b7aaa33e5"></a>

### `JOINT_TYPE_6DOF`

Значение `5` · Перечисление `JointType`

К PhysicsBone3D применено соединение с 6 степенями свободы.

## Дополнительные методы в дампе Windows

<a id="entry-983c8b813dcb4b"></a>

### `set_joint_type(joint_type: enum::PhysicalBone3D.JointType) → void`

[physical_bone_3d.cpp, строка 1095](../source/scene/542a00adba6a06.html#f46)

Записывает значение свойства `joint_type`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-1ab81846fb5e74"></a>

### `get_joint_type() → enum::PhysicalBone3D.JointType`

[physical_bone_3d.cpp, строка 1132](../source/scene/542a00adba6a06.html#f47)

Возвращает значение свойства `joint_type`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-0b743cae6eada5"></a>

### `set_joint_offset(offset: Transform3D) → void`

[physical_bone_3d.cpp, строка 1136](../source/scene/542a00adba6a06.html#f48)

Записывает значение свойства `joint_offset`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-942b469dd99b79"></a>

### `get_joint_offset() → Transform3D`

[physical_bone_3d.cpp, строка 1142](../source/scene/542a00adba6a06.html#f49)

Возвращает значение свойства `joint_offset`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-2d0ae41e6a2e2c"></a>

### `set_joint_rotation(euler: Vector3) → void`

[physical_bone_3d.cpp, строка 1146](../source/scene/542a00adba6a06.html#f50)

Записывает значение свойства `joint_rotation`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-51653303de2700"></a>

### `get_joint_rotation() → Vector3`

[physical_bone_3d.cpp, строка 1152](../source/scene/542a00adba6a06.html#f51)

Возвращает значение свойства `joint_rotation`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-e3ca3c8b36719d"></a>

### `set_body_offset(offset: Transform3D) → void`

[physical_bone_3d.cpp, строка 1160](../source/scene/542a00adba6a06.html#f53)

Записывает значение свойства `body_offset`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-c90a7340230906"></a>

### `get_body_offset() → Transform3D`

[physical_bone_3d.cpp, строка 1156](../source/scene/542a00adba6a06.html#f52)

Возвращает значение свойства `body_offset`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-2f6fbe9b01b138"></a>

### `set_mass(mass: float) → void`

[physical_bone_3d.cpp, строка 1196](../source/scene/542a00adba6a06.html#f59)

Записывает значение свойства `mass`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-a096c8bea9190e"></a>

### `get_mass() → float`

[physical_bone_3d.cpp, строка 1202](../source/scene/542a00adba6a06.html#f60)

Возвращает значение свойства `mass`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-35d2ab0c300bde"></a>

### `set_friction(friction: float) → void`

[physical_bone_3d.cpp, строка 1206](../source/scene/542a00adba6a06.html#f61)

Записывает значение свойства `friction`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-a3fbc3b12f1d3f"></a>

### `get_friction() → float`

[physical_bone_3d.cpp, строка 1213](../source/scene/542a00adba6a06.html#f62)

Возвращает значение свойства `friction`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-e9a0792babbf0b"></a>

### `set_bounce(bounce: float) → void`

[physical_bone_3d.cpp, строка 1217](../source/scene/542a00adba6a06.html#f63)

Записывает значение свойства `bounce`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-3aacea56514fa1"></a>

### `get_bounce() → float`

[physical_bone_3d.cpp, строка 1224](../source/scene/542a00adba6a06.html#f64)

Возвращает значение свойства `bounce`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-c2a3e7237e64e9"></a>

### `set_gravity_scale(gravity_scale: float) → void`

[physical_bone_3d.cpp, строка 1228](../source/scene/542a00adba6a06.html#f65)

Записывает значение свойства `gravity_scale`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-a337a24746b545"></a>

### `get_gravity_scale() → float`

[physical_bone_3d.cpp, строка 1233](../source/scene/542a00adba6a06.html#f66)

Возвращает значение свойства `gravity_scale`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-8bbae5988d194c"></a>

### `set_linear_damp_mode(linear_damp_mode: enum::PhysicalBone3D.DampMode) → void`

[physical_bone_3d.cpp, строка 1237](../source/scene/542a00adba6a06.html#f67)

Записывает значение свойства `linear_damp_mode`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-328e58417c20ec"></a>

### `get_linear_damp_mode() → enum::PhysicalBone3D.DampMode`

[physical_bone_3d.cpp, строка 1242](../source/scene/542a00adba6a06.html#f68)

Возвращает значение свойства `linear_damp_mode`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-6b03ce4de91c81"></a>

### `set_angular_damp_mode(angular_damp_mode: enum::PhysicalBone3D.DampMode) → void`

[physical_bone_3d.cpp, строка 1246](../source/scene/542a00adba6a06.html#f69)

Записывает значение свойства `angular_damp_mode`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-560ba0458e4e05"></a>

### `get_angular_damp_mode() → enum::PhysicalBone3D.DampMode`

[physical_bone_3d.cpp, строка 1251](../source/scene/542a00adba6a06.html#f70)

Возвращает значение свойства `angular_damp_mode`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-ad2deea260c157"></a>

### `set_linear_damp(linear_damp: float) → void`

[physical_bone_3d.cpp, строка 1255](../source/scene/542a00adba6a06.html#f71)

Записывает значение свойства `linear_damp`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-1f1942c6adcecc"></a>

### `get_linear_damp() → float`

[physical_bone_3d.cpp, строка 1262](../source/scene/542a00adba6a06.html#f72)

Возвращает значение свойства `linear_damp`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-0da76c7fb48022"></a>

### `set_angular_damp(angular_damp: float) → void`

[physical_bone_3d.cpp, строка 1266](../source/scene/542a00adba6a06.html#f73)

Записывает значение свойства `angular_damp`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-98acccaaebd58b"></a>

### `get_angular_damp() → float`

[physical_bone_3d.cpp, строка 1273](../source/scene/542a00adba6a06.html#f74)

Возвращает значение свойства `angular_damp`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-61c6ae9efd32f4"></a>

### `set_linear_velocity(linear_velocity: Vector3) → void`

[physical_bone_3d.cpp, строка 61](../source/scene/542a00adba6a06.html#f5)

Записывает значение свойства `linear_velocity`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-6476b0b18ccc2b"></a>

### `get_linear_velocity() → Vector3`

[physical_bone_3d.cpp, строка 66](../source/scene/542a00adba6a06.html#f6)

Возвращает значение свойства `linear_velocity`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-eae83e3a6a11dc"></a>

### `set_angular_velocity(angular_velocity: Vector3) → void`

[physical_bone_3d.cpp, строка 70](../source/scene/542a00adba6a06.html#f7)

Записывает значение свойства `angular_velocity`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-47475ac1f3a650"></a>

### `get_angular_velocity() → Vector3`

[physical_bone_3d.cpp, строка 75](../source/scene/542a00adba6a06.html#f8)

Возвращает значение свойства `angular_velocity`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-2921ec5a4544f0"></a>

### `set_use_custom_integrator(enable: bool) → void`

[physical_bone_3d.cpp, строка 79](../source/scene/542a00adba6a06.html#f9)

Записывает значение свойства `custom_integrator`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-03cbf468fe542e"></a>

### `is_using_custom_integrator() → bool`

[physical_bone_3d.cpp, строка 88](../source/scene/542a00adba6a06.html#f10)

Возвращает значение свойства `custom_integrator`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-cf7911e5ce0e5c"></a>

### `set_can_sleep(able_to_sleep: bool) → void`

[physical_bone_3d.cpp, строка 1277](../source/scene/542a00adba6a06.html#f75)

Записывает значение свойства `can_sleep`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-fe0659fb357744"></a>

### `is_able_to_sleep() → bool`

[physical_bone_3d.cpp, строка 1282](../source/scene/542a00adba6a06.html#f76)

Возвращает значение свойства `can_sleep`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/3d/physics/physical_bone_3d.cpp](../source/scene/542a00adba6a06.html)
- [scene/3d/physics/physical_bone_3d.h](../source/scene/3990bddbe3b68a.html)
