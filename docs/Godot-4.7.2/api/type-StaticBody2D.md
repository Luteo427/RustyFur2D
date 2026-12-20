# StaticBody2D

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [PhysicsBody2D](type-PhysicsBody2D.md) → [CollisionObject2D](type-CollisionObject2D.md) → [Node2D](type-Node2D.md) → [CanvasItem](type-CanvasItem.md) → [Node](type-Node.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/StaticBody2D.xml)

Физическое тело 2D, которое не может быть перемещено внешними силами. При перемещении вручную оно не влияет на другие тела на своем пути.

Статическое 2D физическое тело. Его нельзя перемещать внешними силами или контактами, но можно перемещать вручную другими способами, такими как код, [AnimationMixer](type-AnimationMixer.md) (с `AnimationMixer.callback_mode_process` установленным на `AnimationMixer.ANIMATION_CALLBACK_MODE_PROCESS_PHYSICS`) и [RemoteTransform2D](type-RemoteTransform2D.md).
При перемещении [StaticBody2D](type-StaticBody2D.md) оно телепортируется в новое положение, не влияя на другие физические тела на своем пути. Если это нежелательно, используйте вместо этого [AnimatableBody2D](type-AnimatableBody2D.md).
[StaticBody2D](type-StaticBody2D.md) полезно для полностью статических объектов, таких как полы и стены, а также для движущихся поверхностей, таких как конвейерные ленты и круговые вращающиеся платформы (с использованием `constant_linear_velocity` и `constant_angular_velocity`).

core · Создание экземпляра через ClassDB доступно

## Руководства

- [Physics introduction](../manual/tutorials/physics/physics_introduction.html)
- [Troubleshooting physics issues](../manual/tutorials/physics/troubleshooting_physics_issues.html)

## Свойства

<a id="entry-d4bd6690338d2c"></a>

### `constant_angular_velocity`

Тип `float` · Запись `set_constant_angular_velocity` · Чтение `get_constant_angular_velocity` · По умолчанию `0.0`

Постоянная угловая скорость тела. Это не вращает тело, но действует на соприкасающиеся тела, как если бы оно вращалось.

<a id="entry-363999e0ae9f1b"></a>

### `constant_linear_velocity`

Тип `Vector2` · Запись `set_constant_linear_velocity` · Чтение `get_constant_linear_velocity` · По умолчанию `Vector2(0, 0)`

Постоянная линейная скорость тела. Она не двигает само тело, но воздействует на соприкасающиеся тела, как если бы оно двигалось.

<a id="entry-b7d807fec069ae"></a>

### `physics_material_override`

Тип `PhysicsMaterial` · Запись `set_physics_material_override` · Чтение `get_physics_material_override`

Переопределение физического материала для тела.
Если материал назначен этому свойству, он будет использоваться вместо любого другого физического материала, например унаследованного.

## Дополнительные методы в дампе Windows

<a id="entry-6b48f53fc9cf70"></a>

### `set_constant_linear_velocity(vel: Vector2) → void`

[static_body_2d.cpp, строка 51](../source/scene/723803e788c991.html#f0)

Записывает значение свойства `constant_linear_velocity`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-33cbdd87edd3e1"></a>

### `set_constant_angular_velocity(vel: float) → void`

[static_body_2d.cpp, строка 57](../source/scene/723803e788c991.html#f1)

Записывает значение свойства `constant_angular_velocity`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-e3d51fb1c0671c"></a>

### `get_constant_linear_velocity() → Vector2`

[static_body_2d.cpp, строка 63](../source/scene/723803e788c991.html#f2)

Возвращает значение свойства `constant_linear_velocity`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-db0d98af0705db"></a>

### `get_constant_angular_velocity() → float`

[static_body_2d.cpp, строка 67](../source/scene/723803e788c991.html#f3)

Возвращает значение свойства `constant_angular_velocity`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-48e3c3d7b5b4c5"></a>

### `set_physics_material_override(physics_material_override: PhysicsMaterial) → void`

[static_body_2d.cpp, строка 71](../source/scene/723803e788c991.html#f4)

Записывает значение свойства `physics_material_override`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-1e273cbf47055f"></a>

### `get_physics_material_override() → PhysicsMaterial`

[static_body_2d.cpp, строка 84](../source/scene/723803e788c991.html#f5)

Возвращает значение свойства `physics_material_override`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/2d/physics/static_body_2d.cpp](../source/scene/723803e788c991.html)
