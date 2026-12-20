# Joint2D

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Node2D](type-Node2D.md) → [CanvasItem](type-CanvasItem.md) → [Node](type-Node.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/Joint2D.xml)

Абстрактный базовый класс для всех 2D физических суставов.

Абстрактный базовый класс для всех суставов в 2D-физике. 2D-суставы связывают вместе два физических тела (`node_a` и `node_b`) и применяют ограничение.

core · Создание экземпляра через ClassDB отключено

## Методы

<a id="entry-4824f8ab28bb94"></a>

### `get_rid() → RID`

[joint_2d.h, строка 78](../source/scene/c4ad946e063039.html#f1)

Модификаторы `const`

Возвращает внутренний [RID](type-RID.md) сочленения из [PhysicsServer2D](type-PhysicsServer2D.md).

## Свойства

<a id="entry-bf3ddc69057ab7"></a>

### `bias`

Тип `float` · Запись `set_bias` · Чтение `get_bias` · По умолчанию `0.0`

Когда `node_a` и `node_b` движутся в разных направлениях, `bias` управляет тем, как быстро сочленение тянет их обратно в исходное положение. Чем ниже `bias`, тем больше два тела могут тянуть сочленение.
При установке `0` используется значение по умолчанию из `ProjectSettings.physics/2d/solver/default_constraint_bias`.

<a id="entry-2c3e78ba8cf180"></a>

### `disable_collision`

Тип `bool` · Запись `set_exclude_nodes_from_collision` · Чтение `get_exclude_nodes_from_collision` · По умолчанию `true`

Если `true`, два связанных вместе тела не сталкиваются друг с другом.

<a id="entry-4d7be8337d9cac"></a>

### `node_a`

Тип `NodePath` · Запись `set_node_a` · Чтение `get_node_a` · По умолчанию `NodePath("")`

Путь к первому телу (A), прикрепленному к суставу. Узел должен наследовать [PhysicsBody2D](type-PhysicsBody2D.md).

<a id="entry-374dd9d3e298f1"></a>

### `node_b`

Тип `NodePath` · Запись `set_node_b` · Чтение `get_node_b` · По умолчанию `NodePath("")`

Путь ко второму телу (B), прикрепленному к суставу. Узел должен наследовать [PhysicsBody2D](type-PhysicsBody2D.md).

## Дополнительные методы в дампе Windows

<a id="entry-7752de94bf8b88"></a>

### `set_node_a(node: NodePath) → void`

[joint_2d.cpp, строка 132](../source/scene/d95a8937dad90e.html#f3)

Записывает значение свойства `node_a`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-6165a7f6bb33fa"></a>

### `get_node_a() → NodePath`

[joint_2d.cpp, строка 151](../source/scene/d95a8937dad90e.html#f4)

Возвращает значение свойства `node_a`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-11e451dcd17ed5"></a>

### `set_node_b(node: NodePath) → void`

[joint_2d.cpp, строка 155](../source/scene/d95a8937dad90e.html#f5)

Записывает значение свойства `node_b`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-6f9bb8d1c017e4"></a>

### `get_node_b() → NodePath`

[joint_2d.cpp, строка 172](../source/scene/d95a8937dad90e.html#f6)

Возвращает значение свойства `node_b`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-e8a03222aaedbb"></a>

### `set_bias(bias: float) → void`

[joint_2d.cpp, строка 194](../source/scene/d95a8937dad90e.html#f8)

Записывает значение свойства `bias`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-1efdbfa16428f4"></a>

### `get_bias() → float`

[joint_2d.cpp, строка 201](../source/scene/d95a8937dad90e.html#f9)

Возвращает значение свойства `bias`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-4ca9c05195ff48"></a>

### `set_exclude_nodes_from_collision(enable: bool) → void`

[joint_2d.cpp, строка 205](../source/scene/d95a8937dad90e.html#f10)

Записывает значение свойства `disable_collision`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-e1173bf4ca74bd"></a>

### `get_exclude_nodes_from_collision() → bool`

[joint_2d.cpp, строка 217](../source/scene/d95a8937dad90e.html#f11)

Возвращает значение свойства `disable_collision`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/2d/physics/joints/joint_2d.cpp](../source/scene/d95a8937dad90e.html)
- [scene/2d/physics/joints/joint_2d.h](../source/scene/c4ad946e063039.html)
