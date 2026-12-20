# Joint3D

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Node3D](type-Node3D.md) → [Node](type-Node.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/Joint3D.xml)

Абстрактный базовый класс для всех трехмерных физических суставов.

Абстрактный базовый класс для всех суставов в 3D-физике. 3D-суставы связывают вместе два физических тела (`node_a` и `node_b`) и применяют ограничение. Если определено только одно тело, оно прикрепляется к фиксированному [StaticBody3D](type-StaticBody3D.md) без форм столкновений.

core · Создание экземпляра через ClassDB отключено

## Руководства

- [3D Truck Town Demo](https://godotengine.org/asset-library/asset/2752)

## Методы

<a id="entry-4824f8ab28bb94"></a>

### `get_rid() → RID`

[joint_3d.h, строка 79](../source/scene/59a987e79ec6e2.html#f1)

Модификаторы `const`

Возвращает внутренний [RID](type-RID.md) сочленения из [PhysicsServer3D](type-PhysicsServer3D.md).

## Свойства

<a id="entry-3707a0e6f84c36"></a>

### `exclude_nodes_from_collision`

Тип `bool` · Запись `set_exclude_nodes_from_collision` · Чтение `get_exclude_nodes_from_collision` · По умолчанию `true`

Если `true`, два связанных вместе тела не сталкиваются друг с другом.

<a id="entry-4d7be8337d9cac"></a>

### `node_a`

Тип `NodePath` · Запись `set_node_a` · Чтение `get_node_a` · По умолчанию `NodePath("")`

Путь к первому узлу (A), прикрепленному к сочленению. Узел должен наследовать [PhysicsBody3D](type-PhysicsBody3D.md).
Если оставить пустым и задать `node_b`, тело будет прикреплено к фиксированному [StaticBody3D](type-StaticBody3D.md) без форм столкновений.

<a id="entry-374dd9d3e298f1"></a>

### `node_b`

Тип `NodePath` · Запись `set_node_b` · Чтение `get_node_b` · По умолчанию `NodePath("")`

Путь ко второму узлу (B), прикрепленному к сочленению. Узел должен наследовать [PhysicsBody3D](type-PhysicsBody3D.md).
Если оставить пустым и задать `node_a`, тело будет прикреплено к фиксированному [StaticBody3D](type-StaticBody3D.md) без форм столкновений.

<a id="entry-727fbb0c9c1b98"></a>

### `solver_priority`

Тип `int` · Запись `set_solver_priority` · Чтение `get_solver_priority` · По умолчанию `1`

Приоритет, используемый для определения того, какой решатель будет выполнен первым для нескольких соединений. Чем ниже значение, тем выше приоритет.
**Примечание:** Поддерживается только при использовании GodotPhysics3D. Это свойство игнорируется при использовании Jolt Physics.

## Дополнительные методы в дампе Windows

<a id="entry-7752de94bf8b88"></a>

### `set_node_a(node: NodePath) → void`

[joint_3d.cpp, строка 127](../source/scene/70b9f8042a78d7.html#f3)

Записывает значение свойства `node_a`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-6165a7f6bb33fa"></a>

### `get_node_a() → NodePath`

[joint_3d.cpp, строка 140](../source/scene/70b9f8042a78d7.html#f4)

Возвращает значение свойства `node_a`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-11e451dcd17ed5"></a>

### `set_node_b(node: NodePath) → void`

[joint_3d.cpp, строка 144](../source/scene/70b9f8042a78d7.html#f5)

Записывает значение свойства `node_b`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-6f9bb8d1c017e4"></a>

### `get_node_b() → NodePath`

[joint_3d.cpp, строка 157](../source/scene/70b9f8042a78d7.html#f6)

Возвращает значение свойства `node_b`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-2c212f5e42607a"></a>

### `set_solver_priority(priority: int) → void`

[joint_3d.cpp, строка 161](../source/scene/70b9f8042a78d7.html#f7)

Записывает значение свойства `solver_priority`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-572057f1981aef"></a>

### `get_solver_priority() → int`

[joint_3d.cpp, строка 168](../source/scene/70b9f8042a78d7.html#f8)

Возвращает значение свойства `solver_priority`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-4ca9c05195ff48"></a>

### `set_exclude_nodes_from_collision(enable: bool) → void`

[joint_3d.cpp, строка 190](../source/scene/70b9f8042a78d7.html#f10)

Записывает значение свойства `exclude_nodes_from_collision`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-e1173bf4ca74bd"></a>

### `get_exclude_nodes_from_collision() → bool`

[joint_3d.cpp, строка 202](../source/scene/70b9f8042a78d7.html#f11)

Возвращает значение свойства `exclude_nodes_from_collision`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/3d/physics/joints/joint_3d.cpp](../source/scene/70b9f8042a78d7.html)
- [scene/3d/physics/joints/joint_3d.h](../source/scene/59a987e79ec6e2.html)
