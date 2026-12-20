# PinJoint2D

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Joint2D](type-Joint2D.md) → [Node2D](type-Node2D.md) → [CanvasItem](type-CanvasItem.md) → [Node](type-Node.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/PinJoint2D.xml)

Физический шарнир, который соединяет два двухмерных физических тела в одной точке, позволяя им свободно вращаться.

Физический сустав, который соединяет два 2D физических тела в одной точке, позволяя им свободно вращаться. Например, [RigidBody2D](type-RigidBody2D.md) можно присоединить к [StaticBody2D](type-StaticBody2D.md), чтобы создать маятник или качели.

core · Создание экземпляра через ClassDB доступно

## Свойства

<a id="entry-33d750f2a13e96"></a>

### `angular_limit_enabled`

Тип `bool` · Запись `set_angular_limit_enabled` · Чтение `is_angular_limit_enabled` · По умолчанию `false`

Если `true`, применяются максимальное и минимальное вращение штифта, определяемое `angular_limit_lower` и `angular_limit_upper`.

<a id="entry-40c50381dbc4f6"></a>

### `angular_limit_lower`

Тип `float` · Запись `set_angular_limit_lower` · Чтение `get_angular_limit_lower` · По умолчанию `0.0`

Минимальное вращение. Активно только если `angular_limit_enabled` равен `true`.

<a id="entry-e710591d98ea0b"></a>

### `angular_limit_upper`

Тип `float` · Запись `set_angular_limit_upper` · Чтение `get_angular_limit_upper` · По умолчанию `0.0`

Максимальное вращение. Активно только если `angular_limit_enabled` равен `true`.

<a id="entry-ed28e31d11417c"></a>

### `motor_enabled`

Тип `bool` · Запись `set_motor_enabled` · Чтение `is_motor_enabled` · По умолчанию `false`

При активации двигатель поворачивает штифт.

<a id="entry-8d7c683fbf42c6"></a>

### `motor_target_velocity`

Тип `float` · Запись `set_motor_target_velocity` · Чтение `get_motor_target_velocity` · По умолчанию `0.0`

Целевая скорость двигателя. В радианах в секунду.

<a id="entry-b28ed3184bfa09"></a>

### `softness`

Тип `float` · Запись `set_softness` · Чтение `get_softness` · По умолчанию `0.0`

Чем выше это значение, тем сильнее может быть гибка связь с закрепленным партнером.

## Дополнительные методы в дампе Windows

<a id="entry-40399355586ce8"></a>

### `set_softness(softness: float) → void`

[pin_joint_2d.cpp, строка 65](../source/scene/8202771154cf8d.html#f2)

Записывает значение свойства `softness`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-3172099fb854c4"></a>

### `get_softness() → float`

[pin_joint_2d.cpp, строка 76](../source/scene/8202771154cf8d.html#f3)

Возвращает значение свойства `softness`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-66d79932cba077"></a>

### `set_angular_limit_lower(angular_limit_lower: float) → void`

[pin_joint_2d.cpp, строка 80](../source/scene/8202771154cf8d.html#f4)

Записывает значение свойства `angular_limit_lower`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-33f965bf8a5c66"></a>

### `get_angular_limit_lower() → float`

[pin_joint_2d.cpp, строка 91](../source/scene/8202771154cf8d.html#f5)

Возвращает значение свойства `angular_limit_lower`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-f36262e68a192f"></a>

### `set_angular_limit_upper(angular_limit_upper: float) → void`

[pin_joint_2d.cpp, строка 95](../source/scene/8202771154cf8d.html#f6)

Записывает значение свойства `angular_limit_upper`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-43e7b8137c10a7"></a>

### `get_angular_limit_upper() → float`

[pin_joint_2d.cpp, строка 106](../source/scene/8202771154cf8d.html#f7)

Возвращает значение свойства `angular_limit_upper`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-e59f6682e0c750"></a>

### `set_motor_target_velocity(motor_target_velocity: float) → void`

[pin_joint_2d.cpp, строка 110](../source/scene/8202771154cf8d.html#f8)

Записывает значение свойства `motor_target_velocity`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-da83db41819938"></a>

### `get_motor_target_velocity() → float`

[pin_joint_2d.cpp, строка 121](../source/scene/8202771154cf8d.html#f9)

Возвращает значение свойства `motor_target_velocity`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-459314fcdde2ff"></a>

### `set_motor_enabled(enabled: bool) → void`

[pin_joint_2d.cpp, строка 125](../source/scene/8202771154cf8d.html#f10)

Записывает значение свойства `motor_enabled`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-ad7f06a2d6d6a0"></a>

### `is_motor_enabled() → bool`

[pin_joint_2d.cpp, строка 136](../source/scene/8202771154cf8d.html#f11)

Возвращает значение свойства `motor_enabled`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-721dd9fb65b14c"></a>

### `set_angular_limit_enabled(enabled: bool) → void`

[pin_joint_2d.cpp, строка 140](../source/scene/8202771154cf8d.html#f12)

Записывает значение свойства `angular_limit_enabled`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-bc735366922e25"></a>

### `is_angular_limit_enabled() → bool`

[pin_joint_2d.cpp, строка 151](../source/scene/8202771154cf8d.html#f13)

Возвращает значение свойства `angular_limit_enabled`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/2d/physics/joints/pin_joint_2d.cpp](../source/scene/8202771154cf8d.html)
