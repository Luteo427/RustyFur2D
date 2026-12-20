# StaticBody3D

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [PhysicsBody3D](type-PhysicsBody3D.md) → [CollisionObject3D](type-CollisionObject3D.md) → [Node3D](type-Node3D.md) → [Node](type-Node.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/StaticBody3D.xml)

Физическое тело 3D, которое не может быть перемещено внешними силами. При перемещении вручную оно не влияет на другие тела на своем пути.

Статическое трехмерное физическое тело. Его нельзя перемещать внешними силами или контактами, но можно перемещать вручную другими способами, такими как код, [AnimationMixer](type-AnimationMixer.md) (с `AnimationMixer.callback_mode_process` установленным на `AnimationMixer.ANIMATION_CALLBACK_MODE_PROCESS_PHYSICS`) и [RemoteTransform3D](type-RemoteTransform3D.md).
При перемещении [StaticBody3D](type-StaticBody3D.md) оно телепортируется в новое положение, не влияя на другие физические тела на своем пути. Если это нежелательно, используйте вместо этого [AnimatableBody3D](type-AnimatableBody3D.md).
[StaticBody3D](type-StaticBody3D.md) полезно для полностью статических объектов, таких как полы и стены, а также для движущихся поверхностей, таких как конвейерные ленты и круговые вращающиеся платформы (с использованием `constant_linear_velocity` и `constant_angular_velocity`).

core · Создание экземпляра через ClassDB доступно

## Руководства

- [Physics introduction](../manual/tutorials/physics/physics_introduction.html)
- [Troubleshooting physics issues](../manual/tutorials/physics/troubleshooting_physics_issues.html)
- [3D Physics Tests Demo](https://godotengine.org/asset-library/asset/2747)
- [Third Person Shooter (TPS) Demo](https://godotengine.org/asset-library/asset/2710)
- [3D Voxel Demo](https://godotengine.org/asset-library/asset/2755)

## Свойства

<a id="entry-d4bd6690338d2c"></a>

### `constant_angular_velocity`

Тип `Vector3` · Запись `set_constant_angular_velocity` · Чтение `get_constant_angular_velocity` · По умолчанию `Vector3(0, 0, 0)`

Постоянная угловая скорость тела. Это не вращает тело, но действует на соприкасающиеся тела, как если бы оно вращалось.

<a id="entry-363999e0ae9f1b"></a>

### `constant_linear_velocity`

Тип `Vector3` · Запись `set_constant_linear_velocity` · Чтение `get_constant_linear_velocity` · По умолчанию `Vector3(0, 0, 0)`

Постоянная линейная скорость тела. Она не двигает само тело, но воздействует на соприкасающиеся тела, как если бы оно двигалось.

<a id="entry-b7d807fec069ae"></a>

### `physics_material_override`

Тип `PhysicsMaterial` · Запись `set_physics_material_override` · Чтение `get_physics_material_override`

Переопределение физического материала для тела.
Если материал назначен этому свойству, он будет использоваться вместо любого другого физического материала, например унаследованного.

## Дополнительные методы в дампе Windows

<a id="entry-c94cd8805e9e1e"></a>

### `set_constant_linear_velocity(vel: Vector3) → void`

[static_body_3d.cpp, строка 73](../source/scene/f67247d1e84001.html#f2)

Записывает значение свойства `constant_linear_velocity`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-0327466ee7f2a7"></a>

### `set_constant_angular_velocity(vel: Vector3) → void`

[static_body_3d.cpp, строка 79](../source/scene/f67247d1e84001.html#f3)

Записывает значение свойства `constant_angular_velocity`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-a7c6fa96fe4792"></a>

### `get_constant_linear_velocity() → Vector3`

[static_body_3d.cpp, строка 85](../source/scene/f67247d1e84001.html#f4)

Возвращает значение свойства `constant_linear_velocity`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-7ceec1b68fcca7"></a>

### `get_constant_angular_velocity() → Vector3`

[static_body_3d.cpp, строка 89](../source/scene/f67247d1e84001.html#f5)

Возвращает значение свойства `constant_angular_velocity`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-48e3c3d7b5b4c5"></a>

### `set_physics_material_override(physics_material_override: PhysicsMaterial) → void`

[static_body_3d.cpp, строка 56](../source/scene/f67247d1e84001.html#f0)

Записывает значение свойства `physics_material_override`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-1e273cbf47055f"></a>

### `get_physics_material_override() → PhysicsMaterial`

[static_body_3d.cpp, строка 69](../source/scene/f67247d1e84001.html#f1)

Возвращает значение свойства `physics_material_override`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/3d/physics/static_body_3d.cpp](../source/scene/f67247d1e84001.html)
