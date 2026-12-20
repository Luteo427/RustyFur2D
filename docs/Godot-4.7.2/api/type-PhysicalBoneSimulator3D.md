# PhysicalBoneSimulator3D

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [SkeletonModifier3D](type-SkeletonModifier3D.md) → [Node3D](type-Node3D.md) → [Node](type-Node.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/PhysicalBoneSimulator3D.xml)

Узел, который может быть родительским для [PhysicalBone3D](type-PhysicalBone3D.md) и может применять результаты моделирования к [Skeleton3D](type-Skeleton3D.md).

Узел, который может быть родительским для [PhysicalBone3D](type-PhysicalBone3D.md) и может применять результаты моделирования к [Skeleton3D](type-Skeleton3D.md).

core · Создание экземпляра через ClassDB доступно

## Методы

<a id="entry-65761353f7aa64"></a>

### `is_simulating_physics() → bool`

[physical_bone_simulator_3d.cpp, строка 109](../source/scene/ed21b7b86a0c08.html#f6)

Модификаторы `const`

Возвращает логическое значение, указывающее, запущен ли [PhysicalBoneSimulator3D](type-PhysicalBoneSimulator3D.md) и выполняет ли он моделирование.

<a id="entry-09aafebec18e92"></a>

### `physical_bones_add_collision_exception(exception: RID) → void`

[physical_bone_simulator_3d.cpp, строка 350](../source/scene/ed21b7b86a0c08.html#f24)

Добавляет исключение столкновения к физической кости.
Работает так же, как узел [RigidBody3D](type-RigidBody3D.md).

<a id="entry-8a5881fb1cc025"></a>

### `physical_bones_remove_collision_exception(exception: RID) → void`

[physical_bone_simulator_3d.cpp, строка 354](../source/scene/ed21b7b86a0c08.html#f25)

Удаляет исключение столкновения с физической костью.
Работает так же, как узел [RigidBody3D](type-RigidBody3D.md).

<a id="entry-25c2baef1a74d2"></a>

### `physical_bones_start_simulation(bones: StringName[] = []) → void`

Сообщает узлам [PhysicalBone3D](type-PhysicalBone3D.md) в скелете начать симуляцию и реагировать на физический мир.
При желании можно передать список имен костей, что позволит моделировать только переданные кости.

<a id="entry-ad582c3b0efff2"></a>

### `physical_bones_stop_simulation() → void`

[physical_bone_simulator_3d.cpp, строка 237](../source/scene/ed21b7b86a0c08.html#f19)

Сообщает узлам [PhysicalBone3D](type-PhysicalBone3D.md) в скелете о необходимости прекратить симуляцию.

## Реализация в исходниках

- [scene/3d/physics/physical_bone_simulator_3d.cpp](../source/scene/ed21b7b86a0c08.html)
