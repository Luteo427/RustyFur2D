# PhysicalBone2D

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [RigidBody2D](type-RigidBody2D.md) → [PhysicsBody2D](type-PhysicsBody2D.md) → [CollisionObject2D](type-CollisionObject2D.md) → [Node2D](type-Node2D.md) → [CanvasItem](type-CanvasItem.md) → [Node](type-Node.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/PhysicalBone2D.xml)

Узел, производный от [RigidBody2D](type-RigidBody2D.md), используемый для того, чтобы заставить [Bone2D](type-Bone2D.md) в [Skeleton2D](type-Skeleton2D.md) реагировать на физику.

Узел [PhysicalBone2D](type-PhysicalBone2D.md) — это узел на основе [RigidBody2D](type-RigidBody2D.md), который можно использовать для того, чтобы [Bone2D](type-Bone2D.md) в [Skeleton2D](type-Skeleton2D.md) реагировали на физику.
**Примечание:** Чтобы [Bone2D](type-Bone2D.md) визуально следовали за узлом [PhysicalBone2D](type-PhysicalBone2D.md), используйте модификацию [SkeletonModification2DPhysicalBones](type-SkeletonModification2DPhysicalBones.md) в родительском [Skeleton2D](type-Skeleton2D.md).
**Примечание:** Узел [PhysicalBone2D](type-PhysicalBone2D.md) не создает автоматически узел [Joint2D](type-Joint2D.md) для сохранения узлов [PhysicalBone2D](type-PhysicalBone2D.md) вместе. Их необходимо создавать вручную. В большинстве случаев следует использовать узел [PinJoint2D](type-PinJoint2D.md). Узел [PhysicalBone2D](type-PhysicalBone2D.md) автоматически настроит узел [Joint2D](type-Joint2D.md) после его добавления в качестве дочернего узла.

core · Создание экземпляра через ClassDB доступно

## Методы

<a id="entry-f19d35b1303ef1"></a>

### `get_joint() → Joint2D`

[physical_bone_2d.cpp, строка 186](../source/scene/624cc704de6f80.html#f8)

Модификаторы `const`

Возвращает первый дочерний узел [Joint2D](type-Joint2D.md), если он существует. Это в основном вспомогательная функция, упрощающая получение [Joint2D](type-Joint2D.md), который [PhysicalBone2D](type-PhysicalBone2D.md) автоматически настраивает.

<a id="entry-65761353f7aa64"></a>

### `is_simulating_physics() → bool`

[physical_bone_2d.cpp, строка 216](../source/scene/624cc704de6f80.html#f13)

Модификаторы `const`

Возвращает логическое значение, указывающее, запущен ли [PhysicalBone2D](type-PhysicalBone2D.md) и выполняет ли он симуляцию с использованием физического движка Godot 2D. Когда `true`, узел PhysicalBone2D использует физику.

## Свойства

<a id="entry-f97425eb1b459f"></a>

### `auto_configure_joint`

Тип `bool` · Запись `set_auto_configure_joint` · Чтение `get_auto_configure_joint` · По умолчанию `true`

Если `true`, [PhysicalBone2D](type-PhysicalBone2D.md) автоматически настроит первый дочерний узел [Joint2D](type-Joint2D.md). Автоматическая настройка ограничивается настройкой свойств узла и позиционированием [Joint2D](type-Joint2D.md).

<a id="entry-f7b43ab04dadf5"></a>

### `bone2d_index`

Тип `int` · Запись `set_bone2d_index` · Чтение `get_bone2d_index` · По умолчанию `-1`

Индекс [Bone2D](type-Bone2D.md), который должен моделировать [PhysicalBone2D](type-PhysicalBone2D.md).

<a id="entry-5cf05bb80b4903"></a>

### `bone2d_nodepath`

Тип `NodePath` · Запись `set_bone2d_nodepath` · Чтение `get_bone2d_nodepath` · По умолчанию `NodePath("")`

[NodePath](type-NodePath.md) к [Bone2D](type-Bone2D.md), который должен имитировать [PhysicalBone2D](type-PhysicalBone2D.md).

<a id="entry-818aeded25a7ef"></a>

### `follow_bone_when_simulating`

Тип `bool` · Запись `set_follow_bone_when_simulating` · Чтение `get_follow_bone_when_simulating` · По умолчанию `false`

Если `true`, [PhysicalBone2D](type-PhysicalBone2D.md) сохранит преобразование кости, к которой он привязан, при моделировании физики.

<a id="entry-decd9d5ddcf30d"></a>

### `simulate_physics`

Тип `bool` · Запись `set_simulate_physics` · Чтение `get_simulate_physics` · По умолчанию `false`

Если `true`, [PhysicalBone2D](type-PhysicalBone2D.md) начнет симуляцию с использованием физики. Если `false`, [PhysicalBone2D](type-PhysicalBone2D.md) будет следовать преобразованию узла [Bone2D](type-Bone2D.md).
**Примечание:** Чтобы [Bone2D](type-Bone2D.md) визуально следовали за [PhysicalBone2D](type-PhysicalBone2D.md), используйте модификацию [SkeletonModification2DPhysicalBones](type-SkeletonModification2DPhysicalBones.md) на узле [Skeleton2D](type-Skeleton2D.md) с узлами [Bone2D](type-Bone2D.md).

## Дополнительные методы в дампе Windows

<a id="entry-4d0b7cd5c86ba9"></a>

### `get_auto_configure_joint() → bool`

[physical_bone_2d.cpp, строка 190](../source/scene/624cc704de6f80.html#f9)

Возвращает значение свойства `auto_configure_joint`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-5a6745a8fed460"></a>

### `set_auto_configure_joint(auto_configure_joint: bool) → void`

[physical_bone_2d.cpp, строка 194](../source/scene/624cc704de6f80.html#f10)

Записывает значение свойства `auto_configure_joint`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-3fdd205dc7e30a"></a>

### `set_simulate_physics(simulate_physics: bool) → void`

[physical_bone_2d.cpp, строка 199](../source/scene/624cc704de6f80.html#f11)

Записывает значение свойства `simulate_physics`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-e518df817b8ea9"></a>

### `get_simulate_physics() → bool`

[physical_bone_2d.cpp, строка 212](../source/scene/624cc704de6f80.html#f12)

Возвращает значение свойства `simulate_physics`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-79a5b2823ba853"></a>

### `set_bone2d_nodepath(nodepath: NodePath) → void`

[physical_bone_2d.cpp, строка 220](../source/scene/624cc704de6f80.html#f14)

Записывает значение свойства `bone2d_nodepath`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-2a32e5955cab5a"></a>

### `get_bone2d_nodepath() → NodePath`

[physical_bone_2d.cpp, строка 225](../source/scene/624cc704de6f80.html#f15)

Возвращает значение свойства `bone2d_nodepath`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-6b0699e9eaab43"></a>

### `set_bone2d_index(bone_index: int) → void`

[physical_bone_2d.cpp, строка 229](../source/scene/624cc704de6f80.html#f16)

Записывает значение свойства `bone2d_index`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-4d2adab0cf2c94"></a>

### `get_bone2d_index() → int`

[physical_bone_2d.cpp, строка 250](../source/scene/624cc704de6f80.html#f17)

Возвращает значение свойства `bone2d_index`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-eb49098465bcbd"></a>

### `set_follow_bone_when_simulating(follow_bone: bool) → void`

[physical_bone_2d.cpp, строка 254](../source/scene/624cc704de6f80.html#f18)

Записывает значение свойства `follow_bone_when_simulating`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-47497e27c767a4"></a>

### `get_follow_bone_when_simulating() → bool`

[physical_bone_2d.cpp, строка 263](../source/scene/624cc704de6f80.html#f19)

Возвращает значение свойства `follow_bone_when_simulating`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/2d/physics/physical_bone_2d.cpp](../source/scene/624cc704de6f80.html)
